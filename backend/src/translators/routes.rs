//! HTTP routes of the translators' section, under `/api/translators`.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use uuid::Uuid;

use super::dto::{
    Glossary, GlossaryFix, GlossaryFixInput, GlossaryFixLine, GlossaryLine, GlossaryLines,
    GlossaryLinesQuery, GlossaryTerm, LinePick, LineTerm, MissingTerm, RecommendRuleInput,
    TranslatorStoryLines, TranslatorsMe, VariantGlossary, WordGlossaryTerm, WordReplace,
    WordReplaceInput,
};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use super::dto::ImportStatus;
use super::import::{self, Sources};
use super::{SERVER, db, dev_login_enabled, edits, export, glossary};
use crate::app::error::ApiError;
use crate::app::extractors::auth::{AuthUser, MaybeAuthUser};
use crate::app::services::auth::LoginResponse;
use crate::app::services::story::cached_index;
use crate::app::state::AppState;
use crate::core::auth::jwt::create_token;
use crate::core::hypergryph::constants::Server;
use crate::database::queries::users::{create_user, find_raw_by_uid};

/// The uid of the development account. Real Arknights uids are digits only.
pub const DEV_UID: &str = "dev-translator";

/// A section member making a request.
pub struct Member {
    pub id: Uuid,
    /// One of `user`, `translator`, `admin` (a one-item list).
    pub roles: Vec<String>,
    pub nickname: Option<String>,
}

impl Member {
    fn has(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role || r == "admin")
    }

    /// A translator (or an admin): approves and rejects, sees everyone's
    /// edits, resolves any remark.
    pub fn leads(&self) -> bool {
        self.has("translator")
    }

    /// Exports the approved entries for the game: a translator or an admin.
    pub fn exports_for_game(&self) -> bool {
        self.has("translator")
    }

    /// Marks what went out in a pack version: an admin.
    pub fn releases(&self) -> bool {
        self.has("admin")
    }

    /// The admin panel: requests, members, statistics.
    pub fn administers(&self) -> bool {
        self.has("admin")
    }
}

pub async fn member_of(state: &AppState, auth: &MaybeAuthUser) -> Result<Option<Member>, ApiError> {
    let Some(user) = &auth.0 else {
        return Ok(None);
    };
    let Ok(id) = user.user_id.parse::<Uuid>() else {
        return Ok(None);
    };
    Ok(db::member_role(&state.db, id)
        .await?
        .map(|(roles, nickname)| Member {
            id,
            roles,
            nickname,
        }))
}

/// Whether the caller is a signed-in translator, and whether the development sign-in is on.
#[utoipa::path(
    get,
    path = "/translators/me",
    tag = "translators",
    security(("bearer_auth" = []), ()),
    responses(
        (status = 200, description = "The caller's standing in the section.", body = TranslatorsMe),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn me(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<TranslatorsMe>, ApiError> {
    let member = member_of(&state, &auth).await?;
    let recommend_rule = match member {
        Some(_) => db::recommend_rule(&state.db).await?,
        None => "B".to_owned(),
    };
    let signed_in = auth.0.is_some();
    // A signed-in user outside the team: whether their request waits.
    let access_requested = match (
        &member,
        auth.0.as_ref().and_then(|u| u.user_id.parse::<Uuid>().ok()),
    ) {
        (None, Some(id)) => super::admin::request_open(&state.db, id).await?,
        _ => false,
    };
    Ok(Json(TranslatorsMe {
        member: member.is_some(),
        user_id: member.as_ref().map(|m| m.id.to_string()),
        nickname: member.as_ref().and_then(|m| m.nickname.clone()),
        roles: member.map(|m| m.roles).unwrap_or_default(),
        dev_login: dev_login_enabled(),
        recommend_rule,
        signed_in,
        access_requested,
    }))
}

/// Choose the rule that marks a line's recommended variant, for the whole
/// team: `B` (only when the game's text has a mark) or `A` (the best variant
/// of every line). The lead only.
#[utoipa::path(
    put,
    path = "/translators/settings/recommend-rule",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = RecommendRuleInput,
    responses(
        (status = 204, description = "The rule is set."),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn set_recommend_rule(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<RecommendRuleInput>,
) -> Result<StatusCode, ApiError> {
    let member = require_member(&state, &auth).await?;
    if !member.leads() {
        return Err(ApiError::Forbidden);
    }
    if input.rule != "A" && input.rule != "B" {
        return Err(ApiError::BadRequest("the rule is A or B".to_owned()));
    }
    db::set_recommend_rule(&state.db, &input.rule, member.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A signed-in reader of the section: `Some` for a member, `None` for a
/// signed-in user outside the team, who reads the game's texts only (the
/// English, the game's Russian, the Chinese: [`for_guest`]); 401 when signed out.
pub async fn require_reader(
    state: &AppState,
    auth: &MaybeAuthUser,
) -> Result<Option<Member>, ApiError> {
    if auth.0.is_none() {
        return Err(ApiError::Unauthorized);
    }
    member_of(state, auth).await
}

/// What a reader outside the team never gets of a line: the translators' and
/// the machine's variants, the terms of Sova's sheet, the game's earlier text
/// and the glossary marks of anything but the game's text. (The edits,
/// comments and history are left out by the caller.)
pub fn for_guest(lines: &mut [super::dto::TranslatorLine]) {
    for l in lines {
        l.sova = None;
        l.artem = None;
        l.ai = None;
        // The old pack is a variant now, not the game's text.
        l.ru_old = None;
        l.ru_game_before = None;
        l.ru_game_changed_at = None;
        l.terms.retain(|t| !t.from_sova);
        l.variant_glossary.retain(|v| v.variant == "game");
    }
}

/// The caller as a section member, or 403 (401 when signed out). The
/// section's data is for members only.
pub async fn require_member(state: &AppState, auth: &MaybeAuthUser) -> Result<Member, ApiError> {
    if auth.0.is_none() {
        return Err(ApiError::Unauthorized);
    }
    member_of(state, auth).await?.ok_or(ApiError::Forbidden)
}

/// One story's lines: English, the Russian the game shows now, Chinese,
/// Sova's and the AI's texts, and the glossary terms in each line. Members
/// get everything; a signed-in user outside the team the game's texts only.
#[utoipa::path(
    get,
    path = "/translators/stories/{story_id}/lines",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("story_id" = String, Path, description = "The story id, as in `/story/{id}`.")),
    responses(
        (status = 200, description = "The story's lines in file order; empty when nothing was imported.", body = TranslatorStoryLines),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 429, response = crate::app::openapi::responses::RateLimited),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn story_lines(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(story_id): Path<String>,
) -> Result<Json<TranslatorStoryLines>, ApiError> {
    let member = require_reader(&state, &auth).await?;
    let mut lines = db::story_lines(&state.db, SERVER, &story_id, true).await?;
    let (edits, outdated) = edits::attach(&state.db, &story_id, &mut lines).await?;
    let places: Vec<edits::dto::EditPlace> = lines
        .iter()
        .map(|l| edits::dto::EditPlace {
            story_id: story_id.clone(),
            line: i32::try_from(l.line).unwrap_or(0),
            part: l.part,
            edit_key: None,
        })
        .collect();
    mark_glossary(&state, &mut lines, &places, &edits).await?;
    let imported_at = db::last_import(&state.db, SERVER)
        .await?
        .map(|t| t.timestamp());
    if member.is_none() {
        for_guest(&mut lines);
        return Ok(Json(TranslatorStoryLines {
            story_id,
            imported_at,
            hints: false,
            lines,
            edits: Vec::new(),
            outdated: Vec::new(),
            sova_notes: Vec::new(),
            reads: Vec::new(),
        }));
    }
    let sova_notes = edits::db::sova_notes(&state.db, &story_id).await?;
    let reads = edits::db::story_reads(&state.db, &story_id).await?;
    Ok(Json(TranslatorStoryLines {
        story_id,
        imported_at,
        hints: true,
        lines,
        edits,
        outdated,
        sova_notes,
        reads,
    }))
}

/// The glossary's terms in each line's English, whether the game's Russian
/// holds their form, and which variants (the game's, Sova's, the AI's, the
/// approved text, the proposals that show at the line's place) lack one.
pub async fn mark_glossary(
    state: &AppState,
    lines: &mut [super::dto::TranslatorLine],
    places: &[edits::dto::EditPlace],
    edits: &[edits::dto::KeyEdits],
) -> Result<(), ApiError> {
    let stored = glossary::load(&state.db).await?;
    let terms: Vec<_> = stored.iter().map(glossary::StoredTerm::as_term).collect();
    let by_key: std::collections::HashMap<&str, &edits::dto::KeyEdits> =
        edits.iter().map(|e| (e.edit_key.as_str(), e)).collect();
    // What each line was approved with and when (the entry, or a one-place proposal here), if it was.
    let approved: Vec<Option<(String, i64)>> = lines
        .iter()
        .zip(places)
        .map(|(line, here)| {
            let e = by_key.get(line.edit_key.as_str())?;
            e.approval
                .as_ref()
                .map(|a| (a.text.clone(), a.at))
                .or_else(|| {
                    e.proposals
                        .iter()
                        .find(|p| {
                            p.context
                                && p.place.story_id == here.story_id
                                && (p.place.line, p.place.part) == (here.line, here.part)
                        })
                        .and_then(|p| p.approved_at.map(|at| (p.text.clone(), at)))
                })
        })
        .collect();
    // Per line: the checked terms (not Sova's sheet, not verified by an approval) by the English they matched.
    let mut checked: Vec<Vec<(String, Vec<usize>)>> = vec![Vec::new(); lines.len()];
    if !stored.is_empty() {
        let finder = glossary::matcher::Finder::new(&terms);
        for ((line, groups), approved) in lines.iter_mut().zip(checked.iter_mut()).zip(&approved) {
            let approved_at = approved.as_ref().map(|a| a.1);
            // The Russian the line stands with: the approved text, else the game's.
            let text = approved
                .as_ref()
                .map(|a| a.0.clone())
                .or_else(|| line.ru_game.clone());
            let mut seen = std::collections::HashSet::new();
            for found in finder.find(&line.en) {
                let matched = line.en[found.start..found.end].to_owned();
                for t in found.terms {
                    if !seen.insert(t) {
                        continue;
                    }
                    let term = &terms[t];
                    let verified = !term.from_sova && glossary::verified(term, approved_at);
                    if !term.from_sova && !verified {
                        match groups.iter_mut().find(|g| g.0 == matched) {
                            Some(g) => g.1.push(t),
                            None => groups.push((matched.clone(), vec![t])),
                        }
                    }
                    let checked = !term.from_sova && !verified && text.is_some();
                    line.terms.push(LineTerm {
                        term_id: stored[t].id,
                        matched: matched.clone(),
                        sheet: term.sheet.clone(),
                        ru: term.ru.clone(),
                        ru_plural: term.ru_plural.clone(),
                        qualifier: term.qualifier.clone(),
                        note: term.note.clone(),
                        from_sova: term.from_sova,
                        found: checked.then(|| {
                            glossary::matcher::term_found(text.as_deref().unwrap_or(""), term)
                        }),
                        verified,
                        changed_after_approval: !term.from_sova
                            && approved_at.is_some()
                            && !verified,
                    });
                }
            }
        }
    }
    // Every variant of every line against the line's glossary terms.
    for ((line, groups), here) in lines.iter_mut().zip(&checked).zip(places) {
        if groups.is_empty() {
            continue;
        }
        let mut variants: Vec<(String, String)> = Vec::new();
        for (name, text) in [
            ("game", &line.ru_game),
            ("sova", &line.sova),
            ("artem", &line.artem),
            ("ai", &line.ai),
        ] {
            if let Some(t) = text {
                variants.push((name.to_owned(), t.clone()));
            }
        }
        // The old pack, a variant only where the game shows nothing.
        if let (None, Some(t)) = (&line.ru_game, &line.ru_old) {
            variants.push(("old".to_owned(), t.clone()));
        }
        if let Some(e) = by_key.get(line.edit_key.as_str()) {
            if let Some(a) = &e.approval {
                variants.push(("approved".to_owned(), a.text.clone()));
            }
            for p in &e.proposals {
                if !p.context
                    || (p.place.story_id == here.story_id
                        && (p.place.line, p.place.part) == (here.line, here.part))
                {
                    variants.push((format!("proposal:{}", p.id), p.text.clone()));
                }
            }
        }
        for (variant, text) in variants {
            let missing: Vec<MissingTerm> = groups
                .iter()
                .filter(|(_, ts)| {
                    !ts.iter()
                        .any(|&t| glossary::matcher::term_found(&text, &terms[t]))
                })
                .map(|(en, ts)| MissingTerm {
                    en: en.clone(),
                    ru: terms[ts[0]].ru.clone(),
                })
                .collect();
            if !missing.is_empty() {
                line.variant_glossary
                    .push(VariantGlossary { variant, missing });
            }
        }
    }
    Ok(())
}

/// The whole team glossary as last downloaded. Members only.
#[utoipa::path(
    get,
    path = "/translators/glossary",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Every stored term, with the copy's date and the last download error.", body = Glossary),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn glossary(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Glossary>, ApiError> {
    require_member(&state, &auth).await?;
    glossary_body(&state).await.map(Json)
}

async fn glossary_body(state: &AppState) -> Result<Glossary, ApiError> {
    let glossary::Meta {
        fetched_at,
        attempted_at,
        last_error,
        sheets_found,
        sheets_missing,
    } = glossary::meta(&state.db).await?.unwrap_or_default();
    let terms = glossary::load(&state.db)
        .await?
        .into_iter()
        .map(|t| GlossaryTerm {
            id: t.id,
            sheet: t.sheet,
            row: t.row_no,
            en: t.en,
            key: t.key,
            qualifier: t.qualifier,
            ru: t.ru,
            ru_plural: t.ru_plural,
            note: t.note,
            synonyms: t.synonyms,
            comment: t.comment,
            cn: t.cn,
            case_sensitive: t.case_sensitive,
            from_sova: t.from_sova,
            story_lines: t.story_lines,
            game_variants: t.game_variants.0,
            checked_lines: t.checked_lines,
            found_lines: t.found_lines,
            cn_game: t.cn_game,
        })
        .collect();
    Ok(Glossary {
        sheet_url: glossary::SHEET_URL.to_owned(),
        fetched_at: fetched_at.map(|t| t.timestamp()),
        attempted_at: attempted_at.map(|t| t.timestamp()),
        last_error,
        refreshing: glossary::refreshing(),
        sheets_found,
        sheets_missing,
        terms,
    })
}

/// The story lines holding one glossary term, with whether the Russian
/// holds its form. Members only.
#[utoipa::path(
    get,
    path = "/translators/glossary/{id}/lines",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "The term."), GlossaryLinesQuery),
    responses(
        (status = 200, description = "Up to 200 lines in story order, and how many there are.", body = GlossaryLines),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn glossary_lines(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i32>,
    Query(query): Query<GlossaryLinesQuery>,
) -> Result<Json<GlossaryLines>, ApiError> {
    const SHOWN: usize = 200;
    require_member(&state, &auth).await?;
    let stored = glossary::load(&state.db).await?;
    let at = stored
        .iter()
        .position(|t| t.id == id)
        .ok_or(ApiError::NotFound)?;
    let terms: Vec<_> = stored.iter().map(glossary::StoredTerm::as_term).collect();
    let term = &terms[at];
    let mut total = 0;
    let mut lines = Vec::new();
    for row in term_lines(&state.db, &terms, at).await? {
        let verified = !term.from_sova && glossary::verified(term, row.approved_at);
        let found = (!term.from_sova)
            .then_some(row.text())
            .flatten()
            .map(|ru| verified || glossary::matcher::term_found(ru, term));
        if query.missing && found != Some(false) {
            continue;
        }
        total += 1;
        if lines.len() < SHOWN {
            lines.push(GlossaryLine {
                story_id: row.story_id,
                ord: row.ord,
                en: row.en,
                ru_game: row.ru_game,
                found,
                verified,
            });
        }
    }
    Ok(Json(GlossaryLines { total, lines }))
}

/// One story line of a term, with the text it stands with and its approval.
struct TermLine {
    story_id: String,
    line: i32,
    part: i16,
    ord: i32,
    edit_key: String,
    en: String,
    ru_game: Option<String>,
    approved: Option<String>,
    approved_at: Option<i64>,
}

impl TermLine {
    /// The approved text, else the game's.
    fn text(&self) -> Option<&str> {
        self.approved.as_deref().or(self.ru_game.as_deref())
    }
}

/// The story lines whose English holds the term `at` of `terms`, in story
/// order. Candidates by a plain substring, then the glossary's own matching
/// (word edges, case, longer terms first) decides.
async fn term_lines(
    pool: &sqlx::PgPool,
    terms: &[glossary::parse::Term],
    at: usize,
) -> Result<Vec<TermLine>, ApiError> {
    type Row = (
        String,
        i32,
        i16,
        i32,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<chrono::DateTime<chrono::Utc>>,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT l.story_id, l.line, l.part, l.ord, COALESCE(l.place_key, l.edit_key), l.en, l.ru_game,
                COALESCE(a.text, p.text), COALESCE(a.approved_at, p.approved_at)
         FROM translators.story_lines l
         LEFT JOIN translators.approvals a ON a.edit_key = COALESCE(l.place_key, l.edit_key) AND a.outdated_at IS NULL
         LEFT JOIN translators.proposals p ON p.context AND p.story_id = l.story_id AND p.line = l.line
              AND p.part = l.part AND p.approved_at IS NOT NULL AND p.deleted_at IS NULL AND p.rejected_at IS NULL
         WHERE l.server = $1 AND strpos(lower(l.en), lower($2)) > 0 ORDER BY l.story_id, l.ord",
    )
    .bind(SERVER)
    .bind(&terms[at].key)
    .fetch_all(pool)
    .await?;
    let finder = glossary::matcher::Finder::new(terms);
    Ok(rows
        .into_iter()
        .filter(|r| finder.find(&r.5).iter().any(|f| f.terms.contains(&at)))
        .map(
            |(story_id, line, part, ord, edit_key, en, ru_game, approved, approved_at)| TermLine {
                story_id,
                line,
                part,
                ord,
                edit_key,
                en,
                ru_game,
                approved,
                approved_at: approved_at.map(|t| t.timestamp()),
            },
        )
        .collect())
}

/// Put the glossary's form into every line of a term that writes it another
/// way (one of the "As in the game" variants), in the same case, as the
/// caller's proposals — one per line (one proposal = one place). Without
/// `apply` only lists them; a line whose case is not sure is left to a
/// person. Members only.
#[utoipa::path(
    post,
    path = "/translators/glossary/{id}/fix",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "The term.")),
    request_body = GlossaryFixInput,
    responses(
        (status = 200, description = "The lines, each with the text it would get, and how many proposals were written.", body = GlossaryFix),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn fix_glossary_variant(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i32>,
    Json(input): Json<GlossaryFixInput>,
) -> Result<Json<GlossaryFix>, ApiError> {
    let me = require_member(&state, &auth).await?;
    let stored = glossary::load(&state.db).await?;
    let at = stored
        .iter()
        .position(|t| t.id == id)
        .ok_or(ApiError::NotFound)?;
    let terms: Vec<_> = stored.iter().map(glossary::StoredTerm::as_term).collect();
    let term = &terms[at];
    let rows = term_lines(&state.db, &terms, at).await?;
    let fixes = glossary::fix::with_known(glossary::fix::known_words(&terms), || {
        glossary::fix::plan(
            term,
            &input.stem,
            &rows
                .iter()
                .map(|r| (r.text(), glossary::verified(term, r.approved_at)))
                .collect::<Vec<_>>(),
        )
    });
    let mut lines = Vec::new();
    let mut unsure = 0;
    // One proposal per place (each line is a place of its own).
    let mut per_key: std::collections::HashMap<&str, (&TermLine, String)> =
        std::collections::HashMap::new();
    for (row, fix) in rows.iter().zip(&fixes) {
        let Some(fix) = fix else { continue };
        let Some(text) = row.text() else { continue };
        let picked = input.picked.as_ref().is_none_or(|p| {
            p.iter()
                .any(|l| l.story_id == row.story_id && l.ord == row.ord)
        });
        // A "check by hand" line: the text written for it in the dialog.
        let written = LinePick::written(input.picked.as_deref(), &row.story_id, row.ord)
            .filter(|w| fix.is_none() && *w != text);
        if fix.is_none() {
            unsure += 1;
        }
        if let Some(result) = fix.clone().or_else(|| written.map(str::to_owned))
            && picked
        {
            per_key
                .entry(row.edit_key.as_str())
                .or_insert((row, result));
        }
        lines.push(GlossaryFixLine {
            story_id: row.story_id.clone(),
            ord: row.ord,
            en: row.en.clone(),
            text: text.to_owned(),
            result: fix.clone(),
            approved: row.approved_at.is_some(),
            places: 1,
        });
    }
    let mut created = 0;
    let mut ids: Vec<i64> = Vec::new();
    if input.apply {
        for (key, (row, result)) in per_key {
            let Some(text) = edits::status::clean_text(&result) else {
                continue;
            };
            let place = edits::dto::EditPlace {
                story_id: row.story_id.clone(),
                line: row.line,
                part: row.part,
                edit_key: None,
            };
            ids.push(
                edits::db::upsert_proposal(
                    &state.db, key, &place, &text, "own", false, None, me.id,
                )
                .await?,
            );
            created += 1;
        }
    }
    // One edit in the Edits list: approved or rejected whole.
    if !ids.is_empty() {
        let from = input.from.as_deref().unwrap_or(&input.stem);
        let batch = edits::db::new_batch(&state.db, "glossary", from, &term.ru, me.id).await?;
        edits::db::set_batch(&state.db, batch, &ids).await?;
    }
    Ok(Json(GlossaryFix {
        lines,
        created,
        unsure,
    }))
}

/// Texts "Replace the word in other lines" lists at most.
const WORD_REPLACE_LIMIT: usize = 500;

/// After a proposal changed one word (`Бибек` → `Байбик`): every other text
/// whose Russian (the approved one, else the game's) holds the old word in
/// one of its case forms, each with the new word in the same case — only
/// that word replaced; a word whose case cannot be carried over is "check by
/// hand". With `apply`, the caller's proposals for the ticked lines, one per
/// entry. Also names the glossary terms whose Russian is the old word.
/// Members only.
#[utoipa::path(
    post,
    path = "/translators/replace-word",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = WordReplaceInput,
    responses(
        (status = 200, description = "The texts, each with what it would get, and how many proposals were written.", body = WordReplace),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn replace_word(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<WordReplaceInput>,
) -> Result<Json<WordReplace>, ApiError> {
    type Row = (
        i64,
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        i32,
        bool,
    );
    let me = require_member(&state, &auth).await?;
    let from = input.from.trim();
    let to = input.to.trim();
    let one_word = |w: &str| w.chars().count() >= 3 && w.chars().all(char::is_alphabetic);
    if !one_word(from) || !one_word(to) || from.to_lowercase() == to.to_lowercase() {
        return Err(ApiError::BadRequest("one word to another".into()));
    }
    // The proposal may have the words in any case: their nominatives are looked for.
    let (from, to) = glossary::fix::nominative_pair(from, to);
    let (from, to) = (from.as_str(), to.as_str());
    let folded = from.to_lowercase().replace('ё', "е");
    // What every form of the word starts with: its stem by the case rules, else the stem rule's.
    let prefix = glossary::matcher::paradigm(&folded)
        .map(|p| p.stem)
        .filter(|s| s.chars().count() >= 3)
        .unwrap_or_else(|| glossary::matcher::stem(&folded));
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT t.id, t.edit_key, md5(t.edit_key), t.en, t.ru, a.text, t.places, 'story' = ANY(t.sections)
         FROM translators.texts t
         LEFT JOIN LATERAL (SELECT x.text FROM translators.approvals x
                            WHERE x.text_key = t.edit_key AND x.by_place AND x.outdated_at IS NULL
                            ORDER BY x.approved_at DESC LIMIT 1) a ON TRUE
         WHERE t.server = $1 AND t.fold LIKE '%' || $2 || '%'
         ORDER BY ('story' = ANY(t.sections)) DESC, t.id",
    )
    .bind(SERVER)
    .bind(&prefix)
    .persistent(false)
    .fetch_all(&state.db)
    .await?;
    let stored = glossary::load(&state.db).await?;
    let terms: Vec<_> = stored.iter().map(glossary::StoredTerm::as_term).collect();
    let (found, more) = glossary::fix::with_known(glossary::fix::known_words(&terms), || {
        let mut found: Vec<(&Row, String, Option<String>)> = Vec::new();
        let mut more = false;
        for row in &rows {
            if input.skip.as_deref() == Some(row.1.as_str()) {
                continue;
            }
            let Some(text) = row.5.as_deref().or(row.4.as_deref()) else {
                continue;
            };
            let Some(result) = glossary::fix::replace_word(text, from, to) else {
                continue;
            };
            if result.as_deref() == Some(text) {
                continue;
            }
            if found.len() == WORD_REPLACE_LIMIT {
                more = true;
                break;
            }
            found.push((row, text.to_owned(), result));
        }
        (found, more)
    });
    // A text of the story is shown (and its proposal made) at its first story line.
    let story_keys: Vec<String> = found
        .iter()
        .filter(|(r, _, _)| r.7)
        .map(|(r, _, _)| r.1.clone())
        .collect();
    let firsts: Vec<(String, String, i32, i16, i32)> = sqlx::query_as(
        "SELECT DISTINCT ON (edit_key) edit_key, story_id, line, part, ord
         FROM translators.story_lines WHERE server = $1 AND edit_key = ANY($2)
         ORDER BY edit_key, story_id, ord",
    )
    .bind(SERVER)
    .bind(&story_keys)
    .fetch_all(&state.db)
    .await?;
    let first: std::collections::HashMap<&str, (&str, i32, i16, i32)> = firsts
        .iter()
        .map(|(k, s, l, p, o)| (k.as_str(), (s.as_str(), *l, *p, *o)))
        .collect();
    let mut lines = Vec::new();
    let mut unsure = 0;
    let mut created = 0;
    let mut ids: Vec<i64> = Vec::new();
    let mut chosen: Vec<(String, String, String)> = Vec::new();
    for (row, text, result) in &found {
        let (id, key, _, en, _, approved, places, _) = row;
        let at = first.get(key.as_str());
        let (story_id, ord) = at.map_or(
            (edits::dto::TEXT_PLACE, i32::try_from(*id).unwrap_or(0)),
            |&(s, _, _, o)| (s, o),
        );
        if result.is_none() {
            unsure += 1;
        }
        lines.push(GlossaryFixLine {
            story_id: story_id.to_owned(),
            ord,
            en: en.clone(),
            text: text.clone(),
            result: result.clone(),
            approved: approved.is_some(),
            places: (*places).max(1),
        });
        let picked = input
            .picked
            .as_ref()
            .is_none_or(|p| p.iter().any(|l| l.story_id == story_id && l.ord == ord));
        // A "check by hand" line: the text written for it in the dialog.
        let written = LinePick::written(input.picked.as_deref(), story_id, ord)
            .filter(|w| result.is_none() && *w != text.as_str())
            .map(str::to_owned);
        let (true, true, Some(result)) = (input.apply, picked, result.clone().or(written)) else {
            continue;
        };
        chosen.push((key.clone(), text.clone(), result));
    }
    // A proposal at every place of each chosen English (one proposal = one place): the line's
    // result where the place shows the line's text, else the word replaced in the place's own.
    if !chosen.is_empty() {
        let englishes: Vec<String> = chosen.iter().map(|c| c.0.clone()).collect();
        let places = edits::db::places_of_texts(&state.db, &englishes).await?;
        let by_en: std::collections::HashMap<&str, (&String, &String)> = chosen
            .iter()
            .map(|(k, t, r)| (k.as_str(), (t, r)))
            .collect();
        let writes: Vec<(&edits::db::TextPlace, String)> =
            glossary::fix::with_known(glossary::fix::known_words(&terms), || {
                places
                    .iter()
                    .filter_map(|p| {
                        let (text, result) = by_en.get(p.english.as_str())?;
                        let here = p.ru.as_deref()?;
                        let new = if here == text.as_str() {
                            (*result).clone()
                        } else {
                            glossary::fix::replace_word(here, from, to)??
                        };
                        let clean = edits::status::clean_text(&new)?;
                        (clean != here).then_some((p, clean))
                    })
                    .collect()
            });
        for (p, clean) in writes {
            ids.push(
                edits::db::upsert_proposal(
                    &state.db, &p.key, &p.place, &clean, "own", false, None, me.id,
                )
                .await?,
            );
            created += 1;
        }
    }
    // One edit in the Edits list: approved or rejected whole.
    if !ids.is_empty() {
        let batch = edits::db::new_batch(&state.db, "word", from, to, me.id).await?;
        edits::db::set_batch(&state.db, batch, &ids).await?;
    }
    // The glossary's terms whose Russian is the old word, unless they already say the new one.
    let to_folded = to.to_lowercase().replace('ё', "е");
    let glossary_terms: Vec<WordGlossaryTerm> = terms
        .iter()
        .filter(|t| {
            let words = glossary::fix::form_folded(&t.ru);
            words.iter().any(|w| glossary::fix::is_word_of(w, &folded))
                && !words
                    .iter()
                    .any(|w| glossary::fix::is_word_of(w, &to_folded))
        })
        .map(|t| WordGlossaryTerm {
            en: t.key.clone(),
            ru: t.ru.clone(),
        })
        .collect();
    Ok(Json(WordReplace {
        lines,
        created,
        unsure,
        more,
        glossary: glossary_terms,
    }))
}

/// Download the glossary again from the team's sheet, in the background.
/// Members only. On failure the stored copy stays and `lastError` says why.
#[utoipa::path(
    post,
    path = "/translators/glossary/refresh",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "The stored glossary, with `refreshing` set while the download runs.", body = Glossary),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn refresh_glossary(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Glossary>, ApiError> {
    require_member(&state, &auth).await?;
    if !glossary::refreshing() {
        let pool = state.db.clone();
        let http = state.http_client.clone();
        tokio::spawn(async move {
            if glossary::refresh(&pool, &http).await.is_ok() {
                let _ = super::texts::problems::refresh(&pool, SERVER).await;
            }
        });
        // Let the task mark itself as running before answering.
        tokio::task::yield_now().await;
    }
    let mut body = glossary_body(&state).await?;
    body.refreshing = true;
    Ok(Json(body))
}

/// Start rebuilding the section's lines from the EN scripts, the ArknightsRU
/// dictionaries and arktr, in the background (it outlasts the request
/// timeout). Internal service key only; re-runnable. Poll `GET` for the result.
#[utoipa::path(
    post,
    path = "/translators/import",
    tag = "translators",
    security(("service_key" = [])),
    responses(
        (status = 200, description = "The import's state right after the request: running, with the previous result.", body = ImportStatus),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn run_import(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<ImportStatus>, ApiError> {
    if auth.user_id != "service" {
        return Err(ApiError::Forbidden);
    }
    start_import(&state)?;
    import_status_body(&state).await.map(Json)
}

/// Start the import in the background unless one runs; the sources must be configured.
pub fn start_import(state: &AppState) -> Result<(), ApiError> {
    let sources = Sources::from_env().map_err(ApiError::BadRequest)?;
    if !IMPORT_RUNNING.swap(true, Ordering::SeqCst) {
        *lock_error() = None;
        *lock_phase() = Some(("starting".to_owned(), chrono::Utc::now().timestamp()));
        let state2 = state.clone();
        tokio::spawn(async move {
            let result = import_now(&state2, sources).await;
            if let Err(e) = &result {
                // The cause too: an internal error's own text says nothing.
                tracing::error!(error = %e, cause = ?e, "translators import failed");
                *lock_error() = Some(e.to_string());
            }
            *lock_phase() = None;
            IMPORT_RUNNING.store(false, Ordering::SeqCst);
        });
    }
    Ok(())
}

/// Whether an import is running, the last error, and the last finished import's summary.
#[utoipa::path(
    get,
    path = "/translators/import",
    tag = "translators",
    security(("service_key" = [])),
    responses(
        (status = 200, description = "The import's state.", body = ImportStatus),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn import_status(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<ImportStatus>, ApiError> {
    if auth.user_id != "service" {
        return Err(ApiError::Forbidden);
    }
    import_status_body(&state).await.map(Json)
}

pub async fn import_status_body(state: &AppState) -> Result<ImportStatus, ApiError> {
    let last = db::last_import_summary(&state.db, SERVER).await?;
    let phase = lock_phase().clone();
    Ok(ImportStatus {
        running: IMPORT_RUNNING.load(Ordering::SeqCst),
        phase: phase.as_ref().map(|p| p.0.clone()),
        started_at: phase.map(|p| p.1),
        error: lock_error().clone(),
        last_finished_at: last.as_ref().map(|(t, _)| t.timestamp()),
        last: last.map(|(_, s)| s),
    })
}

static IMPORT_RUNNING: AtomicBool = AtomicBool::new(false);

/// An import runs now.
pub fn import_running() -> bool {
    IMPORT_RUNNING.load(Ordering::SeqCst)
}
static IMPORT_ERROR: Mutex<Option<String>> = Mutex::new(None);
/// The running import's step and when it started (unix seconds).
static IMPORT_PHASE: Mutex<Option<(String, i64)>> = Mutex::new(None);

fn lock_error() -> std::sync::MutexGuard<'static, Option<String>> {
    IMPORT_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_phase() -> std::sync::MutexGuard<'static, Option<(String, i64)>> {
    IMPORT_PHASE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Name the running import's step (`reading`, `storing`, `glossary`, `problems`).
fn phase(name: &str) {
    if let Some(p) = lock_phase().as_mut() {
        p.0 = name.to_owned();
    }
}

async fn import_now(state: &AppState, sources: Sources) -> Result<(), ApiError> {
    let started_at = chrono::Utc::now();
    let index = cached_index(state, Server::EN).await?;
    let server_data = state
        .try_server_data(Server::EN)
        .ok_or(ApiError::ServiceUnavailable)?;
    let assets_dir = std::path::PathBuf::from(&server_data.assets_dir);
    let mut stories: Vec<_> = index
        .lookup
        .iter()
        .map(|(id, r)| (id.clone(), r.clone()))
        .collect();
    stories.sort_by(|a, b| a.0.cmp(&b.0));
    let gd = server_data.game_data.load_full();
    let mut game = import::GameNames {
        operators: gd
            .operators
            .iter()
            .map(|(id, op)| (id.clone(), op.name.clone()))
            .collect(),
        library: Vec::new(),
    };
    for g in &index.index.groups {
        game.library.push(g.name.clone());
        if let Some(z) = &g.zone {
            game.library
                .extend(z.name_first.iter().chain(&z.chapter_name).cloned());
        }
        for st in &g.stories {
            game.library.push(st.name.clone());
            game.library.extend(st.avg_tag.clone());
        }
    }
    // Kolooo's textmap, when one was uploaded: the game's Russian by key.
    let textmap = match super::textmap::current() {
        Some(path) => {
            phase("textmap");
            Some(
                tokio::task::spawn_blocking(move || super::textmap::load(&path))
                    .await
                    .map_err(|e| ApiError::Internal(e.into()))??,
            )
        }
        None => None,
    };
    phase("reading");
    let built = tokio::task::spawn_blocking(move || {
        import::build(&sources, &assets_dir, &stories, &game, textmap)
    })
    .await
    .map_err(|e| ApiError::Internal(e.into()))??;
    let summary = &built.summary;
    phase("storing");
    import::store(&state.db, SERVER, started_at, &built).await?;
    // The edits made before пункт 27 go to their places (once; a later run finds none).
    phase("moving");
    let moved = edits::moving::run(&state.db).await?;
    if moved.at > 0 && (moved.proposals + moved.approvals + moved.unmoved) > 0 {
        tracing::info!(?moved, "translators: old edits moved to their places");
    }
    edits::db::mark_outdated(&state.db).await?;
    // The glossary rides along: a failed download keeps the stored copy, and
    // the counts are redone over the new lines either way.
    phase("glossary");
    if glossary::refresh(&state.db, &state.http_client)
        .await
        .is_err()
    {
        glossary::recount(&state.db)
            .await
            .map_err(ApiError::Internal)?;
    }
    // What is wrong with each text, for the search's status filter.
    phase("problems");
    super::texts::problems::refresh(&state.db, SERVER).await?;
    tracing::info!(
        lines = summary.lines,
        with_ru = summary.with_ru_game,
        "translators import done"
    );
    Ok(())
}

/// Development only: sign in as a local translator account without a game
/// account. Answers 404 unless `TRANSLATORS_DEV_LOGIN=1` is set for the
/// backend process.
#[utoipa::path(
    post,
    path = "/translators/dev-login",
    tag = "translators",
    responses(
        (status = 200, description = "A site token for the development translator.", body = LoginResponse),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn dev_login(State(state): State<AppState>) -> Result<Json<LoginResponse>, ApiError> {
    if !dev_login_enabled() {
        return Err(ApiError::NotFound);
    }
    let server = Server::EN;
    let server_id = server.index() as i16;
    let user = match find_raw_by_uid(&state.db, DEV_UID, server_id).await? {
        Some(u) => u,
        None => create_user(&state.db, DEV_UID, server_id).await?,
    };
    db::add_member(&state.db, user.id, "development sign-in").await?;
    let token = create_token(
        &state.config.jwt_secret,
        &user.id.to_string(),
        DEV_UID,
        server.as_str(),
        &user.role,
        7,
    )
    .map_err(|e| ApiError::Internal(e.into()))?;
    tracing::warn!("translators development sign-in used");
    Ok(Json(LoginResponse {
        token,
        uid: DEV_UID.to_owned(),
        server: server.as_str().to_owned(),
    }))
}

/// Export the textmap: the uploaded file as it is with the translations of the
/// decided places put in — `approved` (for the game; translators and admins) or
/// `review` (every proposal not approved, marked REVIEW; any member) — and report.txt. Members only.
#[utoipa::path(
    get,
    path = "/translators/export",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(export::ExportQuery),
    responses(
        (status = 200, description = "The export's files and its report.", body = export::ExportResult),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn export(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Query(query): Query<export::ExportQuery>,
) -> Result<Json<export::ExportResult>, ApiError> {
    let me = require_member(&state, &auth).await?;
    let mut result = run_export(&state, &me, &query).await?;
    match query.only.as_deref() {
        // The list: names and sizes, no contents (a corrected 12_story is ~85 MB);
        // the archive of exactly this export is packed meanwhile.
        Some("") => {
            let files: Vec<(String, Vec<u8>)> = result
                .files
                .iter_mut()
                .map(|f| (f.name.clone(), std::mem::take(&mut f.content).into_bytes()))
                .collect();
            result.report.archive_token = Some(archives::prepare(
                me.id,
                result.report.archive.clone(),
                result.report.at,
                files,
            ));
        }
        Some(name) => result.files.retain(|f| f.name == name),
        None => {}
    }
    Ok(Json(result))
}

/// Build an export for a member allowed to make it.
async fn run_export(
    state: &AppState,
    me: &Member,
    query: &export::ExportQuery,
) -> Result<export::ExportResult, ApiError> {
    let review = match query.mode.as_str() {
        "review" => true,
        "approved" => false,
        _ => return Err(ApiError::BadRequest("mode: approved or review".into())),
    };
    if !review && !me.exports_for_game() {
        return Err(ApiError::Forbidden);
    }
    let Some(path) = crate::translators::textmap::current() else {
        return Err(ApiError::BadRequest(
            "no textmap: upload one on the Admin tab first".into(),
        ));
    };
    let uploaded: Option<(String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT name, uploaded_at FROM translators.textmap_files ORDER BY id DESC LIMIT 1",
    )
    .fetch_optional(&state.db)
    .await?;
    let source = match uploaded {
        Some((name, at)) => format!("{name}, загружен {}", at.format("%Y-%m-%d %H:%M UTC")),
        None => crate::translators::textmap::CURRENT.to_owned(),
    };
    let decided = export::decisions(&state.db, review).await?;
    // Each story's name for the report: the library's (Russian where the pack names it), or the textmap's own story's.
    let index = cached_index(state, Server::EN).await?;
    let ids: Vec<String> = decided
        .iter()
        .filter_map(|d| d.story_id.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut stories: std::collections::HashMap<String, String> = ids
        .iter()
        .filter_map(|id| index.lookup.get(id).map(|r| (id.clone(), r.name.clone())))
        .collect();
    let own: Vec<(String, String)> = sqlx::query_as(
        "SELECT story_id, name FROM translators.tm_only_stories WHERE story_id = ANY($1)",
    )
    .bind(&ids)
    .fetch_all(&state.db)
    .await?;
    stories.extend(own);
    let english: Vec<String> = stories.values().cloned().collect();
    let ru: std::collections::HashMap<String, String> =
        sqlx::query_as("SELECT en, ru FROM translators.names_ru WHERE en = ANY($1)")
            .bind(&english)
            .fetch_all(&state.db)
            .await?
            .into_iter()
            .collect();
    for name in stories.values_mut() {
        if let Some(r) = ru.get(name.as_str()) {
            *name = r.clone();
        }
    }
    let mut places: std::collections::HashMap<String, String> = decided
        .iter()
        .map(|d| (d.key.clone(), export::place_words(d, &stories)))
        .collect();
    // A skill's other levels with the template's English: written with it.
    let decided = export::with_twins(&state.db, decided, &mut places).await?;
    let by = match me.nickname.clone() {
        Some(n) => n,
        None => {
            sqlx::query_scalar::<_, String>("SELECT uid FROM users WHERE id = $1")
                .bind(me.id)
                .fetch_one(&state.db)
                .await?
        }
    };
    let at = chrono::Utc::now().timestamp();
    tokio::task::spawn_blocking(move || {
        let source = export::Source {
            path: &path,
            name: &source,
        };
        export::build(&decided, &places, &source, review, &by, at)
    })
    .await
    .map_err(|e| ApiError::Internal(e.into()))?
    .map_err(ApiError::Internal)
}

/// The whole export as one ZIP: the textmap with our translations and report.txt.
/// Same rights as the export.
#[utoipa::path(
    get,
    path = "/translators/export/archive",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(export::ExportQuery),
    responses(
        (status = 200, description = "The archive.", content_type = "application/zip", body = Vec<u8>),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn export_archive(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Query(query): Query<export::ExportQuery>,
) -> Result<axum::response::Response, ApiError> {
    let me = require_member(&state, &auth).await?;
    if let Some(token) = query.token.as_deref() {
        let (name, bytes) = archives::take(me.id, token)
            .await
            .ok_or(ApiError::NotFound)?;
        return Ok(zip_response(&name, bytes));
    }
    let result = run_export(&state, &me, &query).await?;
    let name = result.report.archive.clone();
    let at = result.report.at;
    let files: Vec<(String, Vec<u8>)> = result
        .files
        .into_iter()
        .map(|f| (f.name, f.content.into_bytes()))
        .collect();
    let bytes = tokio::task::spawn_blocking(move || export::zip::zip(&files, at))
        .await
        .map_err(|e| ApiError::Internal(e.into()))?
        .map_err(|e| ApiError::Internal(e.into()))?;
    Ok(zip_response(&name, bytes))
}

fn zip_response(name: &str, bytes: Vec<u8>) -> axum::response::Response {
    use axum::http::header;
    use axum::response::IntoResponse;
    (
        [
            (header::CONTENT_TYPE, "application/zip".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
        ],
        bytes,
    )
        .into_response()
}

/// Archives packed in the background for a prepared export, kept a while in
/// memory (a few, 30 minutes): packing the textmap takes longer
/// than the site's server waits on a silent request.
mod archives {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, PoisonError};
    use std::time::{Duration, Instant};

    use tokio::sync::watch;
    use uuid::Uuid;

    type Packed = Option<Result<Vec<u8>, String>>;

    struct Entry {
        user: Uuid,
        name: String,
        at: Instant,
        rx: watch::Receiver<Packed>,
    }

    const KEEP: Duration = Duration::from_secs(30 * 60);
    const MAX: usize = 4;
    static ARCHIVES: LazyLock<Mutex<HashMap<String, Entry>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));

    /// Start packing; returns the token to download it with.
    pub fn prepare(user: Uuid, name: String, at: i64, files: Vec<(String, Vec<u8>)>) -> String {
        let token = Uuid::new_v4().simple().to_string();
        let (tx, rx) = watch::channel(None);
        tokio::task::spawn_blocking(move || {
            let packed = super::export::zip::zip(&files, at).map_err(|e| e.to_string());
            let _ = tx.send(Some(packed));
        });
        let mut map = ARCHIVES.lock().unwrap_or_else(PoisonError::into_inner);
        map.retain(|_, e| e.at.elapsed() < KEEP);
        while map.len() >= MAX {
            let Some(oldest) = map.iter().min_by_key(|(_, e)| e.at).map(|(k, _)| k.clone()) else {
                break;
            };
            map.remove(&oldest);
        }
        map.insert(
            token.clone(),
            Entry {
                user,
                name,
                at: Instant::now(),
                rx,
            },
        );
        token
    }

    /// The archive of a token of this user, once packed.
    pub async fn take(user: Uuid, token: &str) -> Option<(String, Vec<u8>)> {
        let (name, mut rx) = {
            let map = ARCHIVES.lock().unwrap_or_else(PoisonError::into_inner);
            let e = map
                .get(token)
                .filter(|e| e.user == user && e.at.elapsed() < KEEP)?;
            (e.name.clone(), e.rx.clone())
        };
        let packed = rx.wait_for(Option::is_some).await.ok()?.clone()?;
        packed.ok().map(|b| (name, b))
    }
}

/// Mark what went out in a pack version: every approved entry for the game
/// not yet out with the same text. The pack's maintainer only.
#[utoipa::path(
    post,
    path = "/translators/releases",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = export::ReleaseInput,
    responses(
        (status = 200, description = "The release with what it marked.", body = export::Release),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn mark_release(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<export::ReleaseInput>,
) -> Result<Json<export::Release>, ApiError> {
    let me = require_member(&state, &auth).await?;
    if !me.releases() {
        return Err(ApiError::Forbidden);
    }
    let version = input.version.trim();
    if version.is_empty() || version.chars().count() > 40 {
        return Err(ApiError::BadRequest("version: 1 to 40 characters".into()));
    }
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty());
    let id = export::mark_release(&state.db, version, note, me.id).await?;
    export::releases(&state.db)
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .map(Json)
        .ok_or(ApiError::NotFound)
}

/// Every pack version marked, newest first. Members only.
#[utoipa::path(
    get,
    path = "/translators/releases",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "The releases with their counts.", body = Vec<export::Release>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn list_releases(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Vec<export::Release>>, ApiError> {
    require_member(&state, &auth).await?;
    Ok(Json(export::releases(&state.db).await?))
}
