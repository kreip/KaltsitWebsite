//! The public translation tracker («Прогресс перевода», `/translators/progress`):
//! the story groups and the operators of the site's data, each with a status a
//! translator (or an admin) sets by hand — «нет перевода», «в работе», «в игре» —
//! and «Последние изменения», lines written by hand. Nothing here is worked out
//! from the section's edits: the statuses are the team's word.
//!
//! Anyone reads it, signed in or not; a translator or an admin changes it.

use std::collections::{HashMap, HashSet};

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::ToSchema;

use super::edits::dto::EditPerson;
use super::routes::{member_of, require_member};
use crate::app::error::ApiError;
use crate::app::extractors::auth::MaybeAuthUser;
use crate::app::services::operators::rarity_to_stars;
use crate::app::state::AppState;
use crate::core::gamedata::types::GameData;
use crate::core::gamedata::types::operator::OperatorProfession;
use crate::core::hypergryph::constants::Server;

/// The statuses a row may hold; «нет перевода» (`none`) is the absence of a row.
pub const STATUSES: &[&str] = &["none", "work", "game"];
/// An operator's columns, as in the team's sheet «Трекер личных дел».
pub const COLUMNS: &[&str] = &[
    "dossier", "moduleX", "moduleY", "moduleD", "moduleA", "record1", "record2",
];
/// The longest line of «Последние изменения», in characters.
const MAX_CHANGE: usize = 500;
/// How many lines of «Последние изменения» the page gets.
const CHANGES_SHOWN: i64 = 200;

const NAME: &str = "COALESCE(NULLIF(u.nickname, ''), u.uid)";

/// One status set by hand.
#[derive(Debug, Serialize, TS, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackerMark {
    /// `story` or `operator`.
    pub kind: String,
    /// The story group's id or the operator's char id.
    pub object_id: String,
    /// An operator's column (`dossier`, `moduleX`…); empty for a story group.
    pub column_id: String,
    /// `work` or `game`.
    pub status: String,
}

/// A playable operator of the site's data, with the columns it has.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackerOperator {
    pub id: String,
    pub name: String,
    /// The name as the game shows it in Russian (the pack's), when it has one.
    pub name_ru: Option<String>,
    pub rarity: u8,
    /// The game's class code (`WARRIOR`, `PIONEER`…).
    pub profession: String,
    /// The columns this operator has: always `dossier`; a module column when it
    /// has such a module; `record1` / `record2` for its operator records.
    pub columns: Vec<String>,
}

/// A story group's Russian name as the game shows it.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackerName {
    pub en: String,
    pub ru: String,
}

/// One line of «Последние изменения».
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackerChange {
    #[ts(type = "number")]
    pub id: i64,
    /// `YYYY-MM-DD`.
    pub day: String,
    pub text: String,
    pub author: Option<EditPerson>,
}

/// The whole tracker.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackerData {
    /// The caller may set statuses and write «Последние изменения».
    pub can_edit: bool,
    pub marks: Vec<TrackerMark>,
    pub operators: Vec<TrackerOperator>,
    /// The story groups' names in Russian, by their English name.
    pub names: Vec<TrackerName>,
    /// The latest first.
    pub changes: Vec<TrackerChange>,
}

/// The column of a module by its type mark in the game's data (`X`, `Y`,
/// `D` — Δ, `A` / `B` — α / β).
fn module_column(mark: &str) -> Option<&'static str> {
    match mark {
        "X" => Some("moduleX"),
        "Y" => Some("moduleY"),
        "D" => Some("moduleD"),
        "A" | "B" => Some("moduleA"),
        _ => None,
    }
}

/// The playable operators a player can own, by name, with their columns.
pub fn operators(gd: &GameData, ru: &HashMap<String, String>) -> Vec<TrackerOperator> {
    let mut out: Vec<TrackerOperator> = gd
        .operators
        .iter()
        .filter(|(_, op)| {
            !op.is_not_obtainable
                && !matches!(
                    op.profession,
                    OperatorProfession::Token
                        | OperatorProfession::Trap
                        | OperatorProfession::Unknown
                )
        })
        .map(|(id, op)| {
            let mut has: HashSet<&'static str> = HashSet::from(["dossier"]);
            for equip in gd.modules.char_equip.get(id).into_iter().flatten() {
                let mark = gd
                    .modules
                    .equip_dict
                    .get(equip)
                    .and_then(|m| m.type_name2.as_deref());
                if let Some(column) = mark.and_then(module_column) {
                    has.insert(column);
                }
            }
            let records = gd
                .handbook
                .handbook_dict
                .get(id)
                .map_or(0, |h| h.handbook_avg_list.len());
            if records >= 1 {
                has.insert("record1");
            }
            if records >= 2 {
                has.insert("record2");
            }
            TrackerOperator {
                id: id.clone(),
                name: op.name.clone(),
                name_ru: ru.get(id).cloned(),
                rarity: rarity_to_stars(&op.rarity),
                profession: op.profession.to_raw_str().to_owned(),
                columns: COLUMNS
                    .iter()
                    .filter(|c| has.contains(*c))
                    .map(|c| (*c).to_owned())
                    .collect(),
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.rarity
            .cmp(&a.rarity)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    out
}

/// The tracker: statuses, operators, the groups' Russian names and «Последние
/// изменения». Anyone, signed in or not.
#[utoipa::path(
    get,
    path = "/translators/tracker",
    tag = "translators",
    security(("bearer_auth" = []), ()),
    responses(
        (status = 200, description = "The translation tracker.", body = TrackerData),
        (status = 503, response = crate::app::openapi::responses::ServiceUnavailable),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn tracker(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<TrackerData>, ApiError> {
    let can_edit = member_of(&state, &auth).await?.is_some_and(|m| m.leads());
    let gd = state
        .try_server_data(Server::EN)
        .ok_or(ApiError::ServiceUnavailable)?
        .game_data
        .load_full();
    let marks: Vec<TrackerMark> = sqlx::query_as(
        "SELECT kind, object_id, column_id, status FROM translators.tracker_statuses
         ORDER BY kind, object_id, column_id",
    )
    .fetch_all(&state.db)
    .await?;
    // The operators' names as the pack writes them: the import's text at the record's name.
    let ru: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
        "SELECT DISTINCT ON (p.object_id) p.object_id, t.ru
         FROM translators.text_places p
         JOIN translators.texts t ON t.server = p.server AND t.edit_key = p.edit_key
         WHERE p.server = $1 AND p.section = 'operators' AND p.field = 'name'
           AND t.ru IS NOT NULL AND t.ru <> ''
         ORDER BY p.object_id, p.ord",
    )
    .bind(super::SERVER)
    .fetch_all(&state.db)
    .await?
    .into_iter()
    .collect();
    let group_names: Vec<String> = gd.story_reviews.values().map(|g| g.name.clone()).collect();
    // The team's names first: the sheet «Трекер сюжетов», then a glossary term written as the
    // group's name (an event named after a place or a person); else the old pack's name.
    let names: Vec<TrackerName> = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT g.en, COALESCE(
             (SELECT t.ru FROM translators.glossary_titles t WHERE t.en = g.en),
             (SELECT t.ru FROM translators.glossary_terms t
              WHERE lower(t.en) = lower(g.en) AND NOT t.from_sova ORDER BY t.sheet, t.row_no LIMIT 1),
             (SELECT r.ru FROM translators.names_ru r WHERE r.en = g.en))
         FROM (SELECT DISTINCT unnest($1::text[]) AS en) g
         WHERE g.en <> ''
         ORDER BY g.en",
    )
    .bind(&group_names)
    .fetch_all(&state.db)
    .await?
    .into_iter()
    .filter_map(|(en, ru): (String, Option<String>)| ru.map(|ru| TrackerName { en, ru }))
    .collect();
    let changes =
        sqlx::query_as::<_, (i64, String, String, Option<uuid::Uuid>, Option<String>)>(&format!(
            "SELECT c.id, to_char(c.day, 'YYYY-MM-DD'), c.text, u.id, {NAME}
             FROM translators.tracker_changes c LEFT JOIN users u ON u.id = c.created_by
             ORDER BY c.day DESC, c.id DESC LIMIT $1"
        ))
        .bind(CHANGES_SHOWN)
        .fetch_all(&state.db)
        .await?
        .into_iter()
        .map(|(id, day, text, user, name)| TrackerChange {
            id,
            day,
            text,
            author: user.map(|u| EditPerson {
                id: u.to_string(),
                name: name.unwrap_or_default(),
            }),
        })
        .collect();
    Ok(Json(TrackerData {
        can_edit,
        marks,
        operators: operators(&gd, &ru),
        names,
        changes,
    }))
}

/// A status to set.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TrackerStatusInput {
    /// `story` or `operator`.
    pub kind: String,
    pub object_id: String,
    /// An operator's column; empty (or absent) for a story group.
    #[serde(default)]
    pub column_id: String,
    /// `none`, `work` or `game`.
    pub status: String,
}

async fn require_editor(
    state: &AppState,
    auth: &MaybeAuthUser,
) -> Result<super::routes::Member, ApiError> {
    let me = require_member(state, auth).await?;
    if !me.leads() {
        return Err(ApiError::Forbidden);
    }
    Ok(me)
}

/// Set one status (a translator or an admin). `none` clears it.
#[utoipa::path(
    put,
    path = "/translators/tracker/status",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = TrackerStatusInput,
    responses(
        (status = 204, description = "The status is set."),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn set_tracker_status(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<TrackerStatusInput>,
) -> Result<StatusCode, ApiError> {
    let me = require_editor(&state, &auth).await?;
    let column = input.column_id.trim();
    match input.kind.as_str() {
        "story" if column.is_empty() => {}
        "operator" if COLUMNS.contains(&column) => {}
        _ => {
            return Err(ApiError::BadRequest(
                "kind: story (no column) or operator with a column".into(),
            ));
        }
    }
    let object = input.object_id.trim();
    if object.is_empty() || object.len() > 200 {
        return Err(ApiError::BadRequest("objectId".into()));
    }
    if !STATUSES.contains(&input.status.as_str()) {
        return Err(ApiError::BadRequest("status: none, work or game".into()));
    }
    if input.status == "none" {
        sqlx::query(
            "DELETE FROM translators.tracker_statuses
             WHERE kind = $1 AND object_id = $2 AND column_id = $3",
        )
        .bind(&input.kind)
        .bind(object)
        .bind(column)
        .execute(&state.db)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO translators.tracker_statuses (kind, object_id, column_id, status, updated_by)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (kind, object_id, column_id) DO UPDATE
                 SET status = EXCLUDED.status, updated_by = EXCLUDED.updated_by, updated_at = NOW()",
        )
        .bind(&input.kind)
        .bind(object)
        .bind(column)
        .bind(&input.status)
        .bind(me.id)
        .execute(&state.db)
        .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// A line of «Последние изменения».
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TrackerChangeInput {
    /// `YYYY-MM-DD`.
    pub day: String,
    pub text: String,
}

/// Whether `day` is a date written `YYYY-MM-DD`.
fn is_day(day: &str) -> bool {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").is_ok() && day.len() == 10
}

/// Add a line to «Последние изменения» (a translator or an admin).
#[utoipa::path(
    post,
    path = "/translators/tracker/changes",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = TrackerChangeInput,
    responses(
        (status = 204, description = "The line is added."),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn add_tracker_change(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<TrackerChangeInput>,
) -> Result<StatusCode, ApiError> {
    let me = require_editor(&state, &auth).await?;
    let text = input.text.trim();
    if text.is_empty() || text.chars().count() > MAX_CHANGE {
        return Err(ApiError::BadRequest(format!(
            "the text: 1 to {MAX_CHANGE} characters"
        )));
    }
    if !is_day(input.day.trim()) {
        return Err(ApiError::BadRequest("day: YYYY-MM-DD".into()));
    }
    sqlx::query(
        "INSERT INTO translators.tracker_changes (day, text, created_by) VALUES ($1::date, $2, $3)",
    )
    .bind(input.day.trim())
    .bind(text)
    .bind(me.id)
    .execute(&state.db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Delete a line of «Последние изменения» (a translator or an admin).
#[utoipa::path(
    delete,
    path = "/translators/tracker/changes/{id}",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = i64, Path, description = "The line's id.")),
    responses(
        (status = 204, description = "The line is deleted."),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn delete_tracker_change(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    require_editor(&state, &auth).await?;
    let done = sqlx::query("DELETE FROM translators.tracker_changes WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_takes_its_column() {
        assert_eq!(module_column("X"), Some("moduleX"));
        assert_eq!(module_column("D"), Some("moduleD"));
        assert_eq!(module_column("A"), Some("moduleA"));
        assert_eq!(module_column("B"), Some("moduleA"));
        assert_eq!(module_column(""), None);
    }

    #[test]
    fn a_day_is_iso() {
        assert!(is_day("2026-12-02"));
        assert!(!is_day("2026-12-2"));
        assert!(!is_day("02.12.2026"));
        assert!(!is_day("2026-13-01"));
    }
}
