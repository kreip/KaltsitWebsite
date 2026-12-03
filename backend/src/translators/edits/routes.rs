//! HTTP routes of line editing, under `/api/translators`. Members only;
//! one's own proposals and comments only, except what the lead may do.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Serialize;
use ts_rs::TS;
use utoipa::ToSchema;

use super::db::{self, PlaceLine};
use super::dto::{
    AgreementInput, CommentInput, EditPlace, EditRows, EditsQuery, KeyPlaces, LineHistory,
    ProposalInput, ProposalRewrite, ProposalVersion, ResolveInput, SpreadDone, SpreadInput,
};
use super::status;
use crate::app::error::ApiError;
use crate::app::extractors::auth::MaybeAuthUser;
use crate::app::state::AppState;
use crate::translators::routes::{require_member, require_reader};

/// The id of what was created.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EditCreated {
    #[ts(type = "number")]
    pub id: i64,
}

/// The line at a place, or 404; 400 when it has nothing to translate.
async fn editable_place(state: &AppState, place: &EditPlace) -> Result<PlaceLine, ApiError> {
    let line = db::place_line(&state.db, place)
        .await?
        .ok_or(ApiError::NotFound)?;
    if !status::editable(&line.text_key) {
        return Err(ApiError::BadRequest(
            "this line has nothing to translate".into(),
        ));
    }
    Ok(line)
}

/// The text as stored, or 400; also 400 when it is the game's Russian unchanged.
fn proposal_text(text: &str, ru_game: Option<&str>) -> Result<String, ApiError> {
    let text = status::clean_text(text).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "the text is empty or longer than {} characters",
            status::MAX_TEXT
        ))
    })?;
    if ru_game.and_then(status::clean_text).as_deref() == Some(text.as_str()) {
        return Err(ApiError::BadRequest(
            "the text is the game's Russian: keep it as in the game instead".into(),
        ));
    }
    Ok(text)
}

/// Write the caller's proposal for the place, or rewrite the one they have
/// there (a new version). One proposal = one place (пункт 27): the places with
/// the same English get it with `/translators/proposals/spread`. Members only.
#[utoipa::path(
    post,
    path = "/translators/proposals",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = ProposalInput,
    responses(
        (status = 200, description = "The proposal's id.", body = EditCreated),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 409, response = crate::app::openapi::responses::Conflict),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn create_proposal(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<ProposalInput>,
) -> Result<Json<EditCreated>, ApiError> {
    let me = require_member(&state, &auth).await?;
    if !matches!(
        input.source.as_str(),
        "own" | "sova" | "artem" | "ai" | "old"
    ) {
        return Err(ApiError::BadRequest(
            "source: own, sova, artem, ai or old".into(),
        ));
    }
    let line = editable_place(&state, &input.place).await?;
    let text = proposal_text(&input.text, line.ru_game.as_deref())?;
    let id = db::upsert_proposal(
        &state.db,
        &line.edit_key,
        &input.place,
        &text,
        &input.source,
        false,
        None,
        me.id,
    )
    .await?;
    Ok(Json(EditCreated { id }))
}

/// «Тот же английский ещё в N местах — заменить и там?»: the caller's proposal at
/// a place written at the ticked places showing the same English (each its own
/// proposal), all of them one edit in the Edits list (a batch `same`). Members only.
#[utoipa::path(
    post,
    path = "/translators/proposals/spread",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = SpreadInput,
    responses(
        (status = 200, description = "How many places got the proposal.", body = SpreadDone),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn spread_proposal(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<SpreadInput>,
) -> Result<Json<SpreadDone>, ApiError> {
    let me = require_member(&state, &auth).await?;
    if input.keys.len() > 2000 {
        return Err(ApiError::BadRequest("at most 2000 places at once".into()));
    }
    let line = editable_place(&state, &input.place).await?;
    let (id, text, source) = db::my_live_proposal(&state.db, &line.edit_key, me.id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let mut ids = vec![id];
    let mut skipped = 0;
    for key in input.keys.iter().filter(|k| **k != line.edit_key) {
        let Some(there) = db::line_by_key(&state.db, key).await? else {
            skipped += 1;
            continue;
        };
        let same_game = there
            .ru_game
            .as_deref()
            .and_then(status::clean_text)
            .as_deref()
            == Some(text.as_str());
        if there.text_key != line.text_key || !status::editable(&there.text_key) || same_game {
            skipped += 1;
            continue;
        }
        let place = db::place_of_key(&state.db, key).await?;
        ids.push(
            db::upsert_proposal(&state.db, key, &place, &text, &source, false, None, me.id).await?,
        );
    }
    if ids.len() > 1 {
        let batch = db::new_batch(&state.db, "same", &line.text_key, &text, me.id).await?;
        db::set_batch(&state.db, batch, &ids).await?;
    }
    Ok(Json(SpreadDone {
        created: i32::try_from(ids.len() - 1).unwrap_or(i32::MAX),
        skipped,
    }))
}

/// Rewrite one's own proposal (a new version). Members only.
#[utoipa::path(
    put,
    path = "/translators/proposals/{id}",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i64, Path, description = "The proposal.")),
    request_body = ProposalRewrite,
    responses(
        (status = 204, description = "Rewritten."),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 409, response = crate::app::openapi::responses::Conflict),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn rewrite_proposal(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ProposalRewrite>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    let (key, author, old, source, _) = db::proposal_owner(&state.db, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if author != me.id {
        return Err(ApiError::Forbidden);
    }
    let ru_game = db::key_ru_game(&state.db, &key).await?;
    let text = proposal_text(&input.text, ru_game.as_deref())?;
    if text == old {
        return Ok(StatusCode::NO_CONTENT);
    }
    db::rewrite_proposal(&state.db, id, &text, &source, me.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Delete one's own proposal (kept in the database, gone from the site),
/// with the votes for it. Members only.
#[utoipa::path(
    delete,
    path = "/translators/proposals/{id}",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i64, Path, description = "The proposal.")),
    responses(
        (status = 204, description = "Deleted."),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn delete_proposal(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    let (_, author, _, _, _) = db::proposal_owner(&state.db, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if author != me.id {
        return Err(ApiError::Forbidden);
    }
    db::delete_proposal(&state.db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Every text a proposal has had, newest first. Members only.
#[utoipa::path(
    get,
    path = "/translators/proposals/{id}/versions",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i64, Path, description = "The proposal.")),
    responses(
        (status = 200, description = "The versions, the current one first.", body = Vec<ProposalVersion>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn proposal_versions(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Vec<ProposalVersion>>, ApiError> {
    require_member(&state, &auth).await?;
    db::proposal_owner(&state.db, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(db::versions(&state.db, id).await?))
}

/// The history of the translation of the line at a place, newest first: the
/// pack's changes of the game's Russian, every text of every proposal and
/// the lead's decisions, each with the text one step back. Members only.
#[utoipa::path(
    get,
    path = "/translators/history",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(EditPlace),
    responses(
        (status = 200, description = "The steps, newest first.", body = LineHistory),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn line_history(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Query(place): Query<EditPlace>,
) -> Result<Json<LineHistory>, ApiError> {
    require_member(&state, &auth).await?;
    let line = db::place_line(&state.db, &place)
        .await?
        .ok_or(ApiError::NotFound)?;
    let events = db::history(
        &state.db,
        &line.edit_key,
        &line.text_key,
        &place,
        line.ru_game.as_deref(),
    )
    .await?;
    Ok(Json(LineHistory {
        edit_key: line.edit_key,
        ru_game: line.ru_game,
        events,
    }))
}

/// Agree with a variant of the line's entry, or take it back: the game's
/// Russian ("keep as in the game"), a proposal (not one's own), or Sova's or
/// the AI's text at this place. Members only.
#[utoipa::path(
    put,
    path = "/translators/agreements",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = AgreementInput,
    responses(
        (status = 204, description = "Recorded."),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn set_agreement(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<AgreementInput>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    let line = editable_place(&state, &input.place).await?;
    let variant = input.variant.clone().unwrap_or_else(|| {
        if input.proposal_id.is_some() {
            "proposal".into()
        } else {
            "game".into()
        }
    });
    let (proposal, place, text) = match variant.as_str() {
        "proposal" => {
            let id = input
                .proposal_id
                .ok_or_else(|| ApiError::BadRequest("a proposal vote needs its id".into()))?;
            let (key, author, _, _, _) = db::proposal_owner(&state.db, id)
                .await?
                .ok_or(ApiError::NotFound)?;
            if key != line.edit_key {
                return Err(ApiError::BadRequest(
                    "the proposal is for another line".into(),
                ));
            }
            if author == me.id {
                return Err(ApiError::BadRequest(
                    "one does not agree with one's own proposal".into(),
                ));
            }
            (Some(id), None, None)
        }
        "game" => {
            if line.ru_game.is_none() {
                return Err(ApiError::BadRequest(
                    "the game shows no Russian for this line".into(),
                ));
            }
            (None, None, None)
        }
        "sova" | "artem" | "ai" | "old" => {
            let text = line.variant(&variant).cloned();
            if text.is_none() {
                return Err(ApiError::BadRequest("this line has no such variant".into()));
            }
            (None, Some(&input.place), text)
        }
        _ => {
            return Err(ApiError::BadRequest(
                "variant: game, sova, ai or proposal".into(),
            ));
        }
    };
    db::set_agreement(
        &state.db,
        &db::Vote {
            key: &line.edit_key,
            variant: &variant,
            proposal,
            place,
            text: text.as_deref(),
        },
        me.id,
        input.agree,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A remark (a question or a problem) or a translator's note on the line's
/// entry, a note possibly about one variant. Members only.
#[utoipa::path(
    post,
    path = "/translators/comments",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = CommentInput,
    responses(
        (status = 200, description = "The comment's id.", body = EditCreated),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn create_comment(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<CommentInput>,
) -> Result<Json<EditCreated>, ApiError> {
    let me = require_member(&state, &auth).await?;
    let line = db::place_line(&state.db, &input.place)
        .await?
        .ok_or(ApiError::NotFound)?;
    let text = status::clean_comment(&input.text).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "the comment is empty or longer than {} characters",
            status::MAX_COMMENT
        ))
    })?;
    let quote = input
        .quote
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| q.chars().take(status::MAX_QUOTE).collect::<String>());
    let kind = input.kind.as_deref().unwrap_or("remark");
    if !matches!(kind, "remark" | "note") {
        return Err(ApiError::BadRequest("kind: remark or note".into()));
    }
    // A note may be about one variant; its text is kept as it is now.
    let variant_text = match (input.variant.as_deref(), input.proposal_id) {
        (None, _) => None,
        (Some("game"), _) => line.ru_game.clone(),
        (Some(v @ ("sova" | "artem" | "ai" | "old")), _) => line.variant(v).cloned(),
        (Some("proposal"), Some(id)) => {
            let (key, _, text, _, _) = db::proposal_owner(&state.db, id)
                .await?
                .ok_or(ApiError::NotFound)?;
            if key != line.edit_key {
                return Err(ApiError::BadRequest(
                    "the proposal is for another line".into(),
                ));
            }
            Some(text)
        }
        _ => {
            return Err(ApiError::BadRequest(
                "variant: game, sova, ai or proposal with its id".into(),
            ));
        }
    };
    if input.variant.is_some() && (kind != "note" || variant_text.is_none()) {
        return Err(ApiError::BadRequest(
            "only a note is about a variant, and the line must have it".into(),
        ));
    }
    let id = db::add_comment(
        &state.db,
        &line.edit_key,
        &input.place,
        &db::NewComment {
            text: &text,
            quote: quote.as_deref(),
            kind,
            variant: input.variant.as_deref(),
            proposal_id: input
                .proposal_id
                .filter(|_| input.variant.as_deref() == Some("proposal")),
            variant_text: variant_text.as_deref(),
        },
        me.id,
    )
    .await?;
    Ok(Json(EditCreated { id }))
}

/// Delete one's own comment. Members only.
#[utoipa::path(
    delete,
    path = "/translators/comments/{id}",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i64, Path, description = "The comment.")),
    responses(
        (status = 204, description = "Deleted."),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn delete_comment(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    let (author, _) = db::comment_author(&state.db, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if author != me.id {
        return Err(ApiError::Forbidden);
    }
    db::delete_comment(&state.db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Mark a remark resolved or open again: its author or the lead. A
/// translator's note is never resolved (400).
#[utoipa::path(
    put,
    path = "/translators/comments/{id}/resolved",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i64, Path, description = "The comment.")),
    request_body = ResolveInput,
    responses(
        (status = 204, description = "Recorded."),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn resolve_comment(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ResolveInput>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    let (author, kind) = db::comment_author(&state.db, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if kind == "note" {
        return Err(ApiError::BadRequest(
            "a translator's note is never resolved".into(),
        ));
    }
    if author != me.id && !me.leads() {
        return Err(ApiError::Forbidden);
    }
    db::resolve_comment(&state.db, id, input.resolved.then_some(me.id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Every story line holding the same dictionary entry as the line at a
/// place: an edit there changes them all. Members only.
#[utoipa::path(
    get,
    path = "/translators/places",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(EditPlace),
    responses(
        (status = 200, description = "The entry's places, up to 500.", body = KeyPlaces),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn places(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Query(place): Query<EditPlace>,
) -> Result<Json<KeyPlaces>, ApiError> {
    require_member(&state, &auth).await?;
    let line = db::place_line(&state.db, &place)
        .await?
        .ok_or(ApiError::NotFound)?;
    // The places of the same English; `edit_key` names this one among them.
    let total = db::place_counts(&state.db, std::slice::from_ref(&line.text_key))
        .await?
        .get(&line.text_key)
        .copied()
        .unwrap_or(0);
    let places = db::places(&state.db, &line.text_key, 500).await?;
    Ok(Json(KeyPlaces {
        edit_key: line.edit_key,
        total,
        places,
    }))
}

/// "My edits": the caller's proposals, newest first; everyone's for the lead
/// with `all`. Members only.
#[utoipa::path(
    get,
    path = "/translators/edits",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(EditsQuery),
    responses(
        (status = 200, description = "The proposals with what the game shows now and where.", body = EditRows),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn edits(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Query(query): Query<EditsQuery>,
) -> Result<Json<EditRows>, ApiError> {
    let me = require_member(&state, &auth).await?;
    if query.all && !me.leads() {
        return Err(ApiError::Forbidden);
    }
    let rows = db::edit_rows(&state.db, (!query.all).then_some(me.id)).await?;
    Ok(Json(EditRows {
        all: query.all,
        rows,
    }))
}

/// Who each story sprite is, by who talks right after it comes on stage
/// (rebuilt by the import), for the Service rows. Any signed-in reader.
#[utoipa::path(
    get,
    path = "/translators/characters",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "The named sprites.", body = Vec<super::dto::CharName>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn characters(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Vec<super::dto::CharName>>, ApiError> {
    require_reader(&state, &auth).await?;
    Ok(Json(db::char_names(&state.db).await?))
}

/// The story library's chapter and story names with the Russian the game
/// shows (ArknightsRU dictionaries), for the pickers. Any signed-in reader.
#[utoipa::path(
    get,
    path = "/translators/names",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "English name -> Russian, where the dictionaries have one.", body = Vec<super::dto::NameRu>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn names(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Vec<super::dto::NameRu>>, ApiError> {
    require_reader(&state, &auth).await?;
    Ok(Json(db::names_ru(&state.db).await?))
}

/// The stories only the CN client has, in the library's order: the Story
/// tab's group «Только в китайской версии». Any signed-in reader.
#[utoipa::path(
    get,
    path = "/translators/cn-only",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Every story the EN client has not got yet, by event and order.", body = Vec<super::dto::CnOnlyStory>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn cn_only_stories(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Vec<super::dto::CnOnlyStory>>, ApiError> {
    require_reader(&state, &auth).await?;
    Ok(Json(
        sqlx::query_as(
            "SELECT story_id, group_id, group_cn, group_ru, name_cn, name_ru, avg_tag, code, sort
             FROM translators.cn_only_stories ORDER BY group_id, sort, story_id",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

/// The stories the textmap has and the site's library lacks, by group: the
/// Story tab's groups after the library's. Any signed-in reader.
#[utoipa::path(
    get,
    path = "/translators/tm-only",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Every story the textmap has that the library lacks, by group and order.", body = Vec<super::dto::TmOnlyStory>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn tm_only_stories(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Vec<super::dto::TmOnlyStory>>, ApiError> {
    require_reader(&state, &auth).await?;
    Ok(Json(
        sqlx::query_as(
            "SELECT story_id, path, group_id, group_en, group_ru, name, sort
             FROM translators.tm_only_stories ORDER BY group_id, sort",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Mark a story read by the caller ("I have read this scene"), or not. Members only.
#[utoipa::path(
    put,
    path = "/translators/stories/{story_id}/read",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("story_id" = String, Path, description = "The story id.")),
    request_body = super::dto::ReadInput,
    responses(
        (status = 204, description = "Recorded."),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn set_story_read(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(story_id): Path<String>,
    Json(input): Json<super::dto::ReadInput>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    db::set_read(&state.db, &story_id, me.id, input.read).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Every story's progress: lines that can be edited, approved, waiting for a
/// decision, outdated. Any signed-in reader.
#[utoipa::path(
    get,
    path = "/translators/progress",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "One row per story with lines.", body = Vec<super::dto::StoryProgress>),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn story_progress(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<Vec<super::dto::StoryProgress>>, ApiError> {
    require_reader(&state, &auth).await?;
    Ok(Json(db::progress(&state.db).await?))
}

/// Apply one approval or withdrawal for the lead. `Ok(false)` when the line
/// has nothing to approve for that variant.
async fn apply_approval(
    state: &AppState,
    me: &crate::translators::routes::Member,
    input: &super::dto::ApprovalInput,
) -> Result<bool, ApiError> {
    let line = editable_place(state, &input.place).await?;
    // A proposal for one place is approved for that place only.
    if input.variant == "proposal" {
        let id = input
            .proposal_id
            .ok_or_else(|| ApiError::BadRequest("a proposal approval needs its id".into()))?;
        let (key, _, text, _, context) = db::proposal_owner(&state.db, id)
            .await?
            .ok_or(ApiError::NotFound)?;
        if key != line.edit_key {
            return Err(ApiError::BadRequest(
                "the proposal is for another line".into(),
            ));
        }
        if context {
            db::approve_context(&state.db, &key, id, &input.place, me.id, input.approve).await?;
            return Ok(true);
        }
        if input.approve {
            db::approve_key(
                &state.db,
                &key,
                "proposal",
                Some(id),
                &text,
                &input.place,
                me.id,
            )
            .await?;
        } else {
            db::withdraw_key(&state.db, &key, &input.place, me.id).await?;
        }
        return Ok(true);
    }
    if !input.approve {
        db::withdraw_key(&state.db, &line.edit_key, &input.place, me.id).await?;
        return Ok(true);
    }
    let text = match input.variant.as_str() {
        "game" => line.ru_game.clone(),
        v @ ("sova" | "artem" | "ai" | "old") => line.variant(v).cloned(),
        _ => {
            return Err(ApiError::BadRequest(
                "variant: game, sova, ai or proposal".into(),
            ));
        }
    };
    let Some(text) = text else {
        return Ok(false);
    };
    db::approve_key(
        &state.db,
        &line.edit_key,
        &input.variant,
        None,
        &text,
        &input.place,
        me.id,
    )
    .await?;
    Ok(true)
}

/// Approve a variant of the line's entry, or withdraw the approval: the lead
/// only. The game's Russian approved means "checked, as in the game" (never
/// exported); a proposal for one place is approved for that place only.
#[utoipa::path(
    put,
    path = "/translators/approvals",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = super::dto::ApprovalInput,
    responses(
        (status = 204, description = "Recorded."),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn set_approval(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<super::dto::ApprovalInput>,
) -> Result<StatusCode, ApiError> {
    let me = require_member(&state, &auth).await?;
    if !me.leads() {
        return Err(ApiError::Forbidden);
    }
    if !apply_approval(&state, &me, &input).await? {
        return Err(ApiError::BadRequest("this line has no such variant".into()));
    }
    // An approved line counts as checked for the glossary: its numbers follow.
    super::super::glossary::recount_later(state.db.clone());
    Ok(StatusCode::NO_CONTENT)
}

/// Approve many lines at once (a scene's recommended variants, or the game's
/// Russian for a whole scene): the lead only. Lines with nothing to approve
/// are skipped and counted.
#[utoipa::path(
    post,
    path = "/translators/approvals/batch",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = super::dto::ApprovalBatch,
    responses(
        (status = 200, description = "How many were approved and skipped.", body = super::dto::ApprovalBatchResult),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn approve_batch(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<super::dto::ApprovalBatch>,
) -> Result<Json<super::dto::ApprovalBatchResult>, ApiError> {
    let me = require_member(&state, &auth).await?;
    if !me.leads() {
        return Err(ApiError::Forbidden);
    }
    if input.items.len() > 5_000 {
        return Err(ApiError::BadRequest("at most 5000 lines at once".into()));
    }
    let (mut approved, mut skipped) = (0, 0);
    for item in &input.items {
        match apply_approval(&state, &me, item).await {
            Ok(true) => approved += 1,
            Ok(false) | Err(ApiError::BadRequest(_) | ApiError::NotFound) => skipped += 1,
            Err(e) => return Err(e),
        }
    }
    super::super::glossary::recount_later(state.db.clone());
    Ok(Json(super::dto::ApprovalBatchResult { approved, skipped }))
}

/// The entries a translator may approve as in the game at once: in the
/// stories (or a game section's texts that stand in the story), a line with a
/// letter, the game's Russian, at least one variant (a translator's or the
/// machine's) and every variant at every place of the entry equal to the game's
/// text (typography aside, `status::same_text`); not approved, no live
/// proposal. One per entry, at its first story line; approved with
/// `/translators/approvals/batch` (variant `game`). Translators and admins.
#[utoipa::path(
    post,
    path = "/translators/approvals/matching",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = super::dto::MatchingInput,
    responses(
        (status = 200, description = "The entries, in story order.", body = super::dto::MatchingLines),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn matching_lines(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<super::dto::MatchingInput>,
) -> Result<Json<super::dto::MatchingLines>, ApiError> {
    type Row = (
        String,
        i32,
        i16,
        i32,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let me = require_member(&state, &auth).await?;
    if !me.leads() {
        return Err(ApiError::Forbidden);
    }
    if input.story_ids.len() > 2_000 {
        return Err(ApiError::BadRequest("at most 2000 stories".into()));
    }
    // The story lines looked at (a section's: those whose English stands in the section), each
    // a place of its own: not approved there, no live proposal there.
    let rows: Vec<Row> = sqlx::query_as(
        "WITH section_keys AS (
             SELECT DISTINCT edit_key FROM translators.text_places
             WHERE server = $1 AND section = $3)
         SELECT s.story_id, s.line, s.part, s.ord, s.edit_key, s.en, s.ru_game, s.sova, s.ai
         FROM translators.story_lines s
         WHERE s.server = $1 AND s.lettered
           AND (s.story_id = ANY($2) OR s.edit_key IN (SELECT edit_key FROM section_keys))
           AND NOT EXISTS (SELECT 1 FROM translators.approvals a
                           WHERE a.edit_key = s.place_key AND a.outdated_at IS NULL)
           AND NOT EXISTS (SELECT 1 FROM translators.proposals p
                           WHERE p.edit_key = s.place_key AND p.deleted_at IS NULL
                             AND p.rejected_at IS NULL AND p.outdated_at IS NULL)
         ORDER BY s.story_id, s.ord",
    )
    .bind(crate::translators::SERVER)
    .bind(&input.story_ids)
    .bind(input.section.as_deref().unwrap_or(""))
    .persistent(false)
    .fetch_all(&state.db)
    .await?;
    let mut lines: Vec<super::dto::MatchingLine> = Vec::new();
    for first in &rows {
        let (_, _, _, _, _, _, ru, sova, ai) = first;
        let Some(ru) = ru else { continue };
        let variants: Vec<&String> = [sova, ai].into_iter().flatten().collect();
        if variants.is_empty() || !variants.iter().all(|v| status::same_text(v, ru)) {
            continue;
        }
        lines.push(super::dto::MatchingLine {
            place: EditPlace {
                story_id: first.0.clone(),
                line: first.1,
                part: first.2,
                edit_key: None,
            },
            ord: first.3,
            en: first.5.clone(),
            ru: first.6.clone().unwrap_or_default(),
        });
    }
    lines.sort_by(|a, b| {
        (a.place.story_id.as_str(), a.ord).cmp(&(b.place.story_id.as_str(), b.ord))
    });
    Ok(Json(super::dto::MatchingLines { lines }))
}

/// The places «Утвердить старый пак…» offers in some stories (one, or a
/// chapter's) or a game section: the textmap has them with no translation and
/// the old pack had one; not approved there yet (each place on its own). Each with
/// its errors: the page unticks those and the ones with proposals. A
/// translator or an admin; approved through `POST /translators/approvals/batch`
/// with the variant `old`.
#[utoipa::path(
    post,
    path = "/translators/approvals/old-pack",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = super::dto::MatchingInput,
    responses(
        (status = 200, description = "The entries, one per entry, in story order (then the section's).", body = super::dto::OldPackLines),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn old_pack_lines(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<super::dto::MatchingInput>,
) -> Result<Json<super::dto::OldPackLines>, ApiError> {
    use crate::translators::glossary::{self, matcher::Finder};
    use crate::translators::texts::{dto::TextAt, problems};
    let me = require_member(&state, &auth).await?;
    if !me.leads() {
        return Err(ApiError::Forbidden);
    }
    if input.story_ids.len() > 2_000 {
        return Err(ApiError::BadRequest("at most 2000 stories".into()));
    }
    // Each place on its own (one approval = one place).
    const NOT_APPROVED: &str = "NOT EXISTS (SELECT 1 FROM translators.approvals a
                                WHERE a.edit_key = {k} AND a.outdated_at IS NULL)";
    const PROPOSED: &str = "EXISTS (SELECT 1 FROM translators.proposals p
                            WHERE p.edit_key = {k} AND p.deleted_at IS NULL
                              AND p.rejected_at IS NULL AND p.outdated_at IS NULL)";
    let story: Vec<(String, i32, i16, i32, String, String, bool)> = if input.story_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(&format!(
            "SELECT s.story_id, s.line, s.part, s.ord, s.en, s.ru_old, {proposed}
             FROM translators.story_lines s
             WHERE s.server = $1 AND s.story_id = ANY($2) AND s.lettered AND s.tm_key IS NOT NULL
               AND s.ru_game IS NULL AND s.ru_old IS NOT NULL AND {not_approved}
             ORDER BY s.story_id, s.ord",
            proposed = PROPOSED.replace("{k}", "s.place_key"),
            not_approved = NOT_APPROVED.replace("{k}", "s.place_key"),
        ))
        .bind(crate::translators::SERVER)
        .bind(&input.story_ids)
        .persistent(false)
        .fetch_all(&state.db)
        .await?
    };
    #[allow(clippy::type_complexity)]
    let texts: Vec<(String, String, String, String, bool, String, String, String, String, i16, String)> =
        match input.section.as_deref() {
            None | Some("") => Vec::new(),
            Some(section) => {
                sqlx::query_as(&format!(
                    "SELECT p.place_key, '', t.en, t.ru_old, {proposed},
                            p.section, p.object_id, p.object_en, p.field, p.idx, p.note
                     FROM translators.text_places p
                     JOIN translators.texts t ON t.server = p.server AND t.edit_key = p.edit_key
                     WHERE p.server = $1 AND p.section = $2 AND p.tm_key IS NOT NULL AND p.ru IS NULL
                       AND t.lettered AND t.ru_old IS NOT NULL AND {not_approved}
                     ORDER BY p.object_en, p.object_id, p.ord",
                    proposed = PROPOSED.replace("{k}", "p.place_key"),
                    not_approved = NOT_APPROVED.replace("{k}", "p.place_key"),
                ))
                .bind(crate::translators::SERVER)
                .bind(section)
                .persistent(false)
                .fetch_all(&state.db)
                .await?
            }
        };
    let stored = glossary::load(&state.db).await?;
    let lines = tokio::task::spawn_blocking(move || {
        let terms: Vec<_> = stored.iter().map(glossary::StoredTerm::as_term).collect();
        let finder = (!terms.is_empty()).then(|| Finder::new(&terms));
        let errors = |en: &str, ru: &str| -> Vec<String> {
            problems::problems(en, ru, finder.as_ref().map(|f| (f, terms.as_slice())))
                .into_iter()
                .filter(|p| !problems::NOT_ERRORS.contains(p))
                .map(str::to_owned)
                .collect()
        };
        let mut out: Vec<super::dto::OldPackLine> = story
            .into_iter()
            .map(
                |(story_id, line, part, ord, en, ru, has_proposals)| super::dto::OldPackLine {
                    problems: errors(&en, &ru),
                    place: EditPlace {
                        story_id,
                        line,
                        part,
                        edit_key: None,
                    },
                    ord,
                    at: None,
                    en,
                    ru,
                    has_proposals,
                },
            )
            .collect();
        out.extend(texts.into_iter().map(
            |(key, _, en, ru, has_proposals, section, object_id, object_en, field, idx, note)| {
                super::dto::OldPackLine {
                    problems: errors(&en, &ru),
                    place: EditPlace::text(&key),
                    ord: 0,
                    at: Some(TextAt {
                        section,
                        story_id: None,
                        line: None,
                        part: None,
                        ord: None,
                        object_id: Some(object_id),
                        object_en: Some(object_en),
                        field: Some(field),
                        idx: Some(idx),
                        note,
                    }),
                    en,
                    ru,
                    has_proposals,
                }
            },
        ));
        out
    })
    .await
    .map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
    Ok(Json(super::dto::OldPackLines { lines }))
}

/// The longest reason of a rejection, in characters.
const MAX_REASON: usize = 1_000;

/// Decide proposals by id, from the Edits list (a translator or an admin):
/// `approve` (for its entry, or a one-place proposal for its place),
/// `reject` (its approval withdrawn first; the reason goes to its author),
/// `withdraw` its approval, or `reopen` a rejected one. Ids with nothing to do
/// (gone, outdated, decided already) are skipped and counted.
#[utoipa::path(
    post,
    path = "/translators/proposals/decisions",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = super::dto::ProposalDecisions,
    responses(
        (status = 200, description = "How many were decided and skipped.", body = super::dto::ApprovalBatchResult),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn decide_proposals(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<super::dto::ProposalDecisions>,
) -> Result<Json<super::dto::ApprovalBatchResult>, ApiError> {
    let me = require_member(&state, &auth).await?;
    if !me.leads() {
        return Err(ApiError::Forbidden);
    }
    if input.ids.len() > 5_000 {
        return Err(ApiError::BadRequest(
            "at most 5000 proposals at once".into(),
        ));
    }
    let decision = input.decision.as_str();
    if !matches!(decision, "approve" | "reject" | "withdraw" | "reopen") {
        return Err(ApiError::BadRequest(
            "decision: approve, reject, withdraw or reopen".into(),
        ));
    }
    let reason = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty());
    if reason.is_some_and(|r| r.chars().count() > MAX_REASON) {
        return Err(ApiError::BadRequest(format!(
            "the reason is longer than {MAX_REASON} characters"
        )));
    }
    let (mut done, mut skipped) = (0, 0);
    for &id in &input.ids {
        let Some(p) = db::decision_target(&state.db, id).await? else {
            skipped += 1;
            continue;
        };
        let place = EditPlace {
            story_id: p.story_id.clone(),
            line: p.line,
            part: p.part,
            edit_key: None,
        };
        let withdraw = async |p: &db::DecisionTarget| -> Result<(), ApiError> {
            if p.context {
                db::approve_context(&state.db, &p.edit_key, id, &place, me.id, false).await?;
            } else {
                db::withdraw_key(&state.db, &p.edit_key, &place, me.id).await?;
            }
            Ok(())
        };
        let acted = match decision {
            "approve" if !p.outdated && !p.approved => {
                if p.rejected {
                    db::set_rejected(&state.db, id, &p.edit_key, &place, false, None, me.id)
                        .await?;
                }
                if p.context {
                    db::approve_context(&state.db, &p.edit_key, id, &place, me.id, true).await?;
                } else {
                    db::approve_key(
                        &state.db,
                        &p.edit_key,
                        "proposal",
                        Some(id),
                        &p.text,
                        &place,
                        me.id,
                    )
                    .await?;
                }
                true
            }
            "reject" if !p.rejected => {
                if p.approved {
                    withdraw(&p).await?;
                }
                db::set_rejected(&state.db, id, &p.edit_key, &place, true, reason, me.id).await?;
                true
            }
            "withdraw" if p.approved => {
                withdraw(&p).await?;
                true
            }
            "reopen" if p.rejected => {
                db::set_rejected(&state.db, id, &p.edit_key, &place, false, None, me.id).await?;
                true
            }
            _ => false,
        };
        if acted {
            done += 1;
        } else {
            skipped += 1;
        }
    }
    super::super::glossary::recount_later(state.db.clone());
    Ok(Json(super::dto::ApprovalBatchResult {
        approved: done,
        skipped,
    }))
}
