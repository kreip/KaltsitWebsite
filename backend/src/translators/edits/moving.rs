//! Moving the edits made before пункт 27 to their places. Then a proposal
//! «for all places» held for every place of its English, a proposal «only
//! here» for its line or game field, and an approval for the English. Now
//! each place has its own edits (`by_place`). Run after every import, it
//! touches only the old rows (`by_place = FALSE`), so a second run finds
//! nothing; what it cannot place stays old and is listed in
//! `translators.unmoved` (rebuilt each run) for the Admin tab.
//!
//! - A proposal for all places → one proposal per place, a batch `all` (one row
//!   in «Правки»); its versions, votes, comments and log go with each copy. A
//!   place where the author has a proposal already keeps that one.
//! - A proposal for one place → its own key.
//! - A deleted proposal → its own place only (no copies).
//! - An approval → one per place. «As in the game»: where the textmap has no
//!   translation it becomes an approval of the old pack; where the game's text
//!   is the approved one, of the game's text; where it differs, it stays an
//!   approval of the old text, outdated («посмотреть»). A place approved anew
//!   keeps its approval.
//! - Comments, votes for a variant, the log and «вышло в паке»: to their place,
//!   else to every place of the English.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

use super::status;
use crate::translators::SERVER;

/// The `settings` row with the last move's counts (JSON).
const SETTING: &str = "moved";

/// What one move did. Stored when it moved anything; shown on the Admin tab.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MoveSummary {
    /// When (unix seconds).
    #[ts(type = "number")]
    pub at: i64,
    /// Proposals «for all places» moved…
    #[ts(type = "number")]
    pub proposals: i64,
    /// …into this many proposals, one per place (the original counted).
    #[ts(type = "number")]
    pub proposal_places: i64,
    /// Places where the author had a proposal of their own already (kept).
    #[ts(type = "number")]
    pub proposal_taken: i64,
    /// Proposals «only here» moved to their place.
    #[ts(type = "number")]
    pub context: i64,
    /// Deleted proposals moved to their place (kept for the history).
    #[ts(type = "number")]
    pub deleted: i64,
    /// Approvals moved…
    #[ts(type = "number")]
    pub approvals: i64,
    /// …into this many, one per place.
    #[ts(type = "number")]
    pub approval_places: i64,
    /// Places approved anew already (their approval kept).
    #[ts(type = "number")]
    pub approval_taken: i64,
    /// «As in the game» where the game's text is the approved one.
    #[ts(type = "number")]
    pub game_same: i64,
    /// «As in the game» where the textmap has no translation: the old pack approved.
    #[ts(type = "number")]
    pub game_old: i64,
    /// «As in the game» where the game's text is another now: outdated, to look at.
    #[ts(type = "number")]
    pub game_outdated: i64,
    /// Comments and notes, as rows written.
    #[ts(type = "number")]
    pub comments: i64,
    /// Votes («согласен»), as rows written.
    #[ts(type = "number")]
    pub votes: i64,
    /// Log rows written.
    #[ts(type = "number")]
    pub log: i64,
    /// «Вышло в паке» rows written.
    #[ts(type = "number")]
    pub releases: i64,
    /// Rows keyed by their place already (a CN-only story's lines): only marked.
    #[ts(type = "number")]
    pub already: i64,
    /// Rows left unmoved (listed).
    #[ts(type = "number")]
    pub unmoved: i64,
    /// Rows of a text the old pack kept apart (`text:<md5>`, line breaks as spaces)
    /// moved to the game data's place of that text.
    #[ts(type = "number")]
    #[serde(default)]
    pub spaced: i64,
    /// Rows keyed by a place's own key (`at:…`) moved to the textmap's key it has now (a shared
    /// entry: a class, a base skill, a speaker's name); a copy the same as one there merged into it.
    #[ts(type = "number")]
    #[serde(default)]
    pub shared: i64,
}

impl MoveSummary {
    fn moved_any(&self) -> bool {
        self.proposals
            + self.context
            + self.deleted
            + self.approvals
            + self.comments
            + self.votes
            + self.log
            + self.releases
            + self.already
            + self.spaced
            + self.shared
            > 0
    }
}

/// One row the move left: what, its English, its text and why.
#[derive(Debug, Clone, Serialize, TS, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UnmovedEdit {
    #[ts(type = "number")]
    pub id: i64,
    /// `proposal`, `approval`, `comment`, `release`.
    pub kind: String,
    /// The proposal's or comment's id.
    #[ts(type = "number | null")]
    pub ref_id: Option<i64>,
    /// The English it was made for.
    pub en: String,
    pub text: Option<String>,
    /// `place_gone` (no place shows this English and its own line is gone),
    /// `taken` (the author has proposals at every place already),
    /// `decided` (every place is approved anew).
    pub reason: String,
}

/// The last move's counts and what it left.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MovedEdits {
    pub summary: Option<MoveSummary>,
    pub items: Vec<UnmovedEdit>,
}

/// A place: its key, its position (`@text`, 0, 0 for game data) and its Russian.
#[derive(Debug, Clone, sqlx::FromRow)]
struct Place {
    key: String,
    story_id: String,
    line: i32,
    part: i16,
    /// The game's Russian here (the textmap's, else the old dictionaries').
    ru: Option<String>,
    /// The old pack's Russian.
    ru_old: Option<String>,
    /// The textmap has this place.
    tm: bool,
}

const PLACES_OF: &str = "SELECT key, story_id, line, part, ru, ru_old, tm FROM (
         SELECT s.place_key AS key, s.story_id, s.line, s.part, s.ru_game AS ru, s.ru_old,
                s.tm_key IS NOT NULL AS tm, 0 AS o, s.ord::bigint AS ord
         FROM translators.story_lines s
         WHERE s.server = $1 AND s.edit_key = $2 AND s.place_key IS NOT NULL
         UNION ALL
         SELECT p.place_key, '@text', 0, 0::smallint,
                CASE WHEN p.tm_key IS NOT NULL THEN p.ru ELSE t.ru END, t.ru_old,
                p.tm_key IS NOT NULL, 1, p.ord::bigint
         FROM translators.text_places p
         JOIN translators.texts t ON t.server = p.server AND t.edit_key = p.edit_key
         WHERE p.server = $1 AND p.edit_key = $2 AND p.place_key IS NOT NULL
         UNION ALL
         SELECT 'text:' || md5(t.edit_key), '@text', 0, 0::smallint, t.ru, t.ru_old, FALSE, 2, 0
         FROM translators.texts t
         WHERE t.server = $1 AND t.edit_key = $2
           AND NOT EXISTS (SELECT 1 FROM translators.text_places p
                           WHERE p.server = t.server AND p.edit_key = t.edit_key)
           AND NOT EXISTS (SELECT 1 FROM translators.story_lines s
                           WHERE s.server = t.server AND s.edit_key = t.edit_key)
     ) x ORDER BY o, story_id, line, part, ord";

/// Every place of an English, the story's first.
async fn places_of(
    tx: &mut Transaction<'_, Postgres>,
    cache: &mut HashMap<String, Vec<Place>>,
    en: &str,
) -> Result<Vec<Place>, sqlx::Error> {
    if let Some(p) = cache.get(en) {
        return Ok(p.clone());
    }
    let found: Vec<Place> = sqlx::query_as(PLACES_OF)
        .bind(SERVER)
        .bind(en)
        .persistent(false)
        .fetch_all(&mut **tx)
        .await?;
    cache.insert(en.to_owned(), found.clone());
    Ok(found)
}

/// A story line by its position, whatever its English is now.
async fn story_place(
    tx: &mut Transaction<'_, Postgres>,
    story_id: &str,
    line: i32,
    part: i16,
) -> Result<Option<Place>, sqlx::Error> {
    if story_id == "@text" {
        return Ok(None);
    }
    sqlx::query_as(
        "SELECT s.place_key AS key, s.story_id, s.line, s.part, s.ru_game AS ru, s.ru_old,
                s.tm_key IS NOT NULL AS tm
         FROM translators.story_lines s
         WHERE s.server = $1 AND s.story_id = $2 AND s.line = $3 AND s.part = $4
           AND s.place_key IS NOT NULL
         LIMIT 1",
    )
    .bind(SERVER)
    .bind(story_id)
    .bind(line)
    .bind(part)
    .fetch_optional(&mut **tx)
    .await
}

/// A place by its key.
async fn place_by_key(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
) -> Result<Option<Place>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.place_key AS key, s.story_id, s.line, s.part, s.ru_game AS ru, s.ru_old,
                s.tm_key IS NOT NULL AS tm
         FROM translators.story_lines s WHERE s.server = $1 AND s.place_key = $2
         UNION ALL
         SELECT p.place_key, '@text', 0, 0::smallint, NULL, NULL, p.tm_key IS NOT NULL
         FROM translators.text_places p WHERE p.server = $1 AND p.place_key = $2
         UNION ALL
         SELECT $2, '@text', 0, 0::smallint, NULL, NULL, FALSE WHERE $2 LIKE 'text:%'
         LIMIT 1",
    )
    .bind(SERVER)
    .bind(key)
    .fetch_optional(&mut **tx)
    .await
}

/// The place a row was made at: its story line, else the first place of its English.
async fn own_place(
    tx: &mut Transaction<'_, Postgres>,
    cache: &mut HashMap<String, Vec<Place>>,
    en: &str,
    story_id: &str,
    line: i32,
    part: i16,
) -> Result<Option<Place>, sqlx::Error> {
    if let Some(p) = story_place(tx, story_id, line, part).await? {
        return Ok(Some(p));
    }
    Ok(places_of(tx, cache, en).await?.into_iter().next())
}

#[derive(sqlx::FromRow)]
struct OldProposal {
    id: i64,
    edit_key: String,
    text: String,
    author_id: Uuid,
    created_at: DateTime<Utc>,
    story_id: String,
    line: i32,
    part: i16,
    context: bool,
    deleted: bool,
    approved_by: Option<Uuid>,
    approved_at: Option<DateTime<Utc>>,
    game_section: Option<String>,
    game_object: Option<String>,
    game_field: Option<String>,
    game_idx: Option<i16>,
}

#[derive(sqlx::FromRow)]
struct OldApproval {
    edit_key: String,
    proposal_id: Option<i64>,
    text: String,
    approved_by: Uuid,
    approved_at: DateTime<Utc>,
    story_id: String,
    line: i32,
    part: i16,
    variant: String,
}

async fn unmoved(
    tx: &mut Transaction<'_, Postgres>,
    summary: &mut MoveSummary,
    kind: &str,
    ref_id: Option<i64>,
    en: &str,
    text: Option<&str>,
    reason: &str,
) -> Result<(), sqlx::Error> {
    summary.unmoved += 1;
    sqlx::query(
        "INSERT INTO translators.unmoved (kind, ref_id, edit_key, text, reason) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(kind)
    .bind(ref_id)
    .bind(en)
    .bind(text)
    .bind(reason)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Move every old row; the counts. One transaction: all or nothing.
/// The text with every run of spaces and breaks one space, trimmed.
fn spaced(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The longest word of a text (for a trigram search: `fold LIKE '%word%'`).
fn longest_word(s: &str) -> Option<String> {
    crate::translators::texts::fold(s)
        .split_whitespace()
        .max_by_key(|w| w.chars().count())
        .filter(|w| w.chars().count() >= 6)
        .map(|w| {
            w.replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        })
}

/// A text the old pack's dictionaries keyed apart, with no place when the edit was made
/// (`text:<md5>`), that the game data holds with line breaks where the dictionary has
/// spaces (an operator's file): its edits go to that text's place, when it is one place.
/// A proposal whose author has one there already, or an approval where one is, stays.
async fn spaced_texts(
    tx: &mut Transaction<'_, Postgres>,
    s: &mut MoveSummary,
) -> Result<(), sqlx::Error> {
    let keys: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT x.edit_key, x.text_key FROM (
             SELECT edit_key, text_key FROM translators.proposals
             UNION ALL SELECT edit_key, text_key FROM translators.approvals
             UNION ALL SELECT edit_key, text_key FROM translators.comments) x
         WHERE x.edit_key LIKE 'text:%' AND x.text_key IS NOT NULL
           AND NOT EXISTS (SELECT 1 FROM translators.text_places p
                           WHERE p.server = $1 AND p.edit_key = x.text_key)",
    )
    .bind(SERVER)
    .fetch_all(&mut **tx)
    .await?;
    for (old, en) in keys {
        let Some(word) = longest_word(&en) else {
            continue;
        };
        let found: Vec<(String, String)> = sqlx::query_as(
            "SELECT DISTINCT p.place_key, t.en FROM translators.texts t
             JOIN translators.text_places p ON p.server = t.server AND p.edit_key = t.edit_key
             WHERE t.server = $1 AND t.fold LIKE '%' || $2 || '%' AND t.edit_key <> $3
               AND p.place_key IS NOT NULL",
        )
        .bind(SERVER)
        .bind(&word)
        .bind(&en)
        .persistent(false)
        .fetch_all(&mut **tx)
        .await?;
        let want = spaced(&en);
        let places: Vec<&(String, String)> =
            found.iter().filter(|(_, e)| spaced(e) == want).collect();
        let [(new, new_en)] = places.as_slice() else {
            continue;
        };
        s.spaced += move_key(tx, &old, new, new_en).await?;
    }
    Ok(())
}

/// A place's edits from its old key to its new one: proposals (one whose author has one there
/// already stays — merged into it, deleted, when the text is the same), the approval (one
/// where one is stays — merged into it when the text is the same), comments, votes, the log
/// and «вышло в паке». How many proposals, approvals and comments moved.
async fn move_key(
    tx: &mut Transaction<'_, Postgres>,
    old: &str,
    new: &str,
    new_en: &str,
) -> Result<i64, sqlx::Error> {
    // A copy of the author's proposal there: one proposal, the copy kept deleted for the history.
    let merged = sqlx::query(
        "UPDATE translators.proposals x SET edit_key = $2, text_key = $3, deleted_at = NOW()
         WHERE x.edit_key = $1 AND x.deleted_at IS NULL AND NOT x.context
           AND EXISTS (SELECT 1 FROM translators.proposals y
                       WHERE md5(y.edit_key) = md5($2) AND y.author_id = x.author_id
                         AND y.deleted_at IS NULL AND NOT y.context AND y.text = x.text)",
    )
    .bind(old)
    .bind(new)
    .bind(new_en)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    // An approval the same as the one there: that one stands (the log moves below).
    let same = sqlx::query(
        "DELETE FROM translators.approvals x WHERE x.edit_key = $1
           AND EXISTS (SELECT 1 FROM translators.approvals y
                       WHERE md5(y.edit_key) = md5($2) AND y.text = x.text)",
    )
    .bind(old)
    .bind(new)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    let moved = sqlx::query(
        "UPDATE translators.proposals x SET edit_key = $2, text_key = $3
         WHERE x.edit_key = $1
           AND NOT (x.deleted_at IS NULL AND EXISTS (
               SELECT 1 FROM translators.proposals y
               WHERE md5(y.edit_key) = md5($2) AND y.author_id = x.author_id
                 AND y.deleted_at IS NULL AND NOT y.context))",
    )
    .bind(old)
    .bind(new)
    .bind(new_en)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    let approved = sqlx::query(
        "UPDATE translators.approvals SET edit_key = $2, text_key = $3
         WHERE edit_key = $1
           AND NOT EXISTS (SELECT 1 FROM translators.approvals WHERE md5(edit_key) = md5($2))",
    )
    .bind(old)
    .bind(new)
    .bind(new_en)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    let said = sqlx::query(
        "UPDATE translators.comments SET edit_key = $2, text_key = $3 WHERE edit_key = $1",
    )
    .bind(old)
    .bind(new)
    .bind(new_en)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    // Votes and the log follow their proposal (or the entry's own: «as in the game»).
    for table in ["agreements", "approval_log"] {
        sqlx::query(&format!(
            "UPDATE translators.{table} SET edit_key = $2 WHERE edit_key = $1
               AND (proposal_id IS NULL OR proposal_id IN
                    (SELECT id FROM translators.proposals WHERE edit_key = $2))"
        ))
        .bind(old)
        .bind(new)
        .execute(&mut **tx)
        .await?;
    }
    sqlx::query("UPDATE translators.release_items SET edit_key = $2 WHERE edit_key = $1")
        .bind(old)
        .bind(new)
        .execute(&mut **tx)
        .await?;
    Ok(i64::try_from(merged + same + moved + approved + said).unwrap_or(i64::MAX))
}

/// Edits keyed by a game data place's own key (`at:…`) when the place had no textmap key,
/// now that it has one (a shared entry: a class, a subclass, a base skill, a speaker's name —
/// one entry of the textmap for many places): they go to that key.
async fn shared_places(
    tx: &mut Transaction<'_, Postgres>,
    s: &mut MoveSummary,
) -> Result<(), sqlx::Error> {
    let keys: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT DISTINCT x.edit_key, p.place_key, p.edit_key FROM (
             SELECT edit_key FROM translators.proposals
             UNION SELECT edit_key FROM translators.approvals
             UNION SELECT edit_key FROM translators.comments) x
         JOIN translators.text_places p ON p.server = $1 AND p.tm_key IS NOT NULL
          AND x.edit_key = 'at:' || p.section || ':' || p.object_id || ':' || p.field || ':' || p.idx
                           || ':' || left(md5(p.edit_key), 12)
         WHERE x.edit_key LIKE 'at:%'
           AND NOT EXISTS (SELECT 1 FROM translators.text_places q
                           WHERE q.server = $1 AND q.place_key = x.edit_key)
         ORDER BY x.edit_key",
    )
    .bind(SERVER)
    .fetch_all(&mut **tx)
    .await?;
    for (old, new, new_en) in keys {
        s.shared += move_key(tx, &old, &new, &new_en).await?;
    }
    Ok(())
}

pub async fn run(pool: &PgPool) -> Result<MoveSummary, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let mut s = MoveSummary {
        at: Utc::now().timestamp(),
        ..MoveSummary::default()
    };
    let mut cache: HashMap<String, Vec<Place>> = HashMap::new();
    sqlx::query("DELETE FROM translators.unmoved")
        .execute(&mut *tx)
        .await?;

    // A key that names a place already (a CN-only story's `cn:` line): its rows
    // were made for that place only, they are only marked.
    let is_place = "(t.edit_key IN (SELECT place_key FROM translators.story_lines WHERE place_key IS NOT NULL)
                     OR t.edit_key IN (SELECT place_key FROM translators.text_places WHERE place_key IS NOT NULL))";
    for (table, also) in [
        (
            "proposals",
            ", context = FALSE, text_key = COALESCE(t.text_key, t.edit_key),
               approved_by = CASE WHEN t.context THEN NULL ELSE t.approved_by END,
               approved_at = CASE WHEN t.context THEN NULL ELSE t.approved_at END,
               game_section = NULL, game_object = NULL, game_object_en = NULL, game_field = NULL, game_idx = NULL",
        ),
        ("approvals", ", text_key = COALESCE(t.text_key, t.edit_key)"),
        ("comments", ", text_key = COALESCE(t.text_key, t.edit_key)"),
        ("agreements", ""),
        ("approval_log", ""),
        ("release_items", ""),
    ] {
        // A proposal for one place approved there keeps its approval.
        if table == "proposals" {
            sqlx::query(&format!(
                "INSERT INTO translators.approvals (edit_key, proposal_id, text, approved_by, approved_at,
                     story_id, line, part, variant, text_key, by_place)
                 SELECT t.edit_key, t.id, t.text, t.approved_by, t.approved_at, t.story_id, t.line, t.part,
                        'proposal', t.edit_key, TRUE
                 FROM translators.proposals t
                 WHERE NOT t.by_place AND t.context AND t.approved_at IS NOT NULL AND {is_place}
                 ON CONFLICT ((md5(edit_key))) DO NOTHING"
            ))
            .execute(&mut *tx)
            .await?;
        }
        s.already += sqlx::query(&format!(
            "UPDATE translators.{table} t SET by_place = TRUE{also} WHERE NOT t.by_place AND {is_place}"
        ))
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;
    }

    // Proposals: those for one place first (they keep their place over a copy).
    let old: Vec<OldProposal> = sqlx::query_as(
        "SELECT id, edit_key, text, author_id, created_at, story_id, line, part, context,
                deleted_at IS NOT NULL AS deleted, approved_by, approved_at,
                game_section, game_object, game_field, game_idx
         FROM translators.proposals WHERE NOT by_place
         ORDER BY context DESC, deleted_at IS NOT NULL, id",
    )
    .fetch_all(&mut *tx)
    .await?;
    // A proposal's places: (place key, the proposal there).
    let mut moved: HashMap<i64, Vec<(String, i64)>> = HashMap::new();
    for p in &old {
        let en = p.edit_key.as_str();
        let places: Vec<Place> = if p.context {
            match &p.game_section {
                Some(section) => sqlx::query_as(
                    "SELECT p.place_key AS key, '@text' AS story_id, 0 AS line, 0::smallint AS part,
                            CASE WHEN p.tm_key IS NOT NULL THEN p.ru ELSE t.ru END AS ru, t.ru_old,
                            p.tm_key IS NOT NULL AS tm
                     FROM translators.text_places p
                     JOIN translators.texts t ON t.server = p.server AND t.edit_key = p.edit_key
                     WHERE p.server = $1 AND p.edit_key = $2 AND p.section = $3
                       AND p.object_id = $4 AND p.field = $5 AND p.idx = $6
                       AND p.place_key IS NOT NULL
                     LIMIT 1",
                )
                .bind(SERVER)
                .bind(en)
                .bind(section)
                .bind(p.game_object.as_deref().unwrap_or(""))
                .bind(p.game_field.as_deref().unwrap_or(""))
                .bind(p.game_idx.unwrap_or(0))
                .fetch_all(&mut *tx)
                .await?,
                None => story_place(&mut tx, &p.story_id, p.line, p.part)
                    .await?
                    .into_iter()
                    .collect(),
            }
        } else if p.deleted {
            own_place(&mut tx, &mut cache, en, &p.story_id, p.line, p.part)
                .await?
                .into_iter()
                .collect()
        } else {
            let mut all = places_of(&mut tx, &mut cache, en).await?;
            if all.is_empty() {
                // Its English is gone everywhere (outdated): its own line, if there.
                all.extend(story_place(&mut tx, &p.story_id, p.line, p.part).await?);
            } else if let Some(i) = all
                .iter()
                .position(|x| x.story_id == p.story_id && x.line == p.line && x.part == p.part)
            {
                // The proposal itself stays where it was written.
                let own = all.remove(i);
                all.insert(0, own);
            }
            all
        };
        if places.is_empty() {
            unmoved(
                &mut tx,
                &mut s,
                "proposal",
                Some(p.id),
                en,
                Some(&p.text),
                "place_gone",
            )
            .await?;
            continue;
        }
        // A place where the author has a live proposal already keeps it.
        let places: Vec<Place> = if p.deleted {
            places
        } else {
            let keys: Vec<&str> = places.iter().map(|x| x.key.as_str()).collect();
            let taken: HashSet<String> = sqlx::query_scalar(
                "SELECT edit_key FROM translators.proposals
                 WHERE by_place AND deleted_at IS NULL AND author_id = $1 AND edit_key = ANY($2)",
            )
            .bind(p.author_id)
            .bind(&keys)
            .fetch_all(&mut *tx)
            .await?
            .into_iter()
            .collect();
            s.proposal_taken += i64::try_from(taken.len()).unwrap_or(0);
            places
                .into_iter()
                .filter(|x| !taken.contains(&x.key))
                .collect()
        };
        if places.is_empty() {
            unmoved(
                &mut tx,
                &mut s,
                "proposal",
                Some(p.id),
                en,
                Some(&p.text),
                "taken",
            )
            .await?;
            continue;
        }
        let batch: Option<i64> = if places.len() > 1 {
            Some(
                sqlx::query_scalar(
                    "INSERT INTO translators.proposal_batches (kind, word_from, word_to, author_id, created_at)
                     VALUES ('all', $1, $2, $3, $4) RETURNING id",
                )
                .bind(en)
                .bind(&p.text)
                .bind(p.author_id)
                .bind(p.created_at)
                .fetch_one(&mut *tx)
                .await?,
            )
        } else {
            None
        };
        let mut at: Vec<(String, i64)> = Vec::with_capacity(places.len());
        for (i, place) in places.iter().enumerate() {
            let id: i64 = if i == 0 {
                sqlx::query(
                    "UPDATE translators.proposals SET edit_key = $2, story_id = $3, line = $4, part = $5,
                         context = FALSE, game_section = NULL, game_object = NULL, game_object_en = NULL,
                         game_field = NULL, game_idx = NULL, approved_by = NULL, approved_at = NULL,
                         batch_id = COALESCE($6, batch_id), text_key = $7, by_place = TRUE
                     WHERE id = $1",
                )
                .bind(p.id)
                .bind(&place.key)
                .bind(&place.story_id)
                .bind(place.line)
                .bind(place.part)
                .bind(batch)
                .bind(en)
                .execute(&mut *tx)
                .await?;
                p.id
            } else {
                let id: i64 = sqlx::query_scalar(
                    "INSERT INTO translators.proposals (edit_key, text, source, author_id, created_at,
                         updated_at, deleted_at, story_id, line, part, context, rejected_by, rejected_at,
                         reject_reason, batch_id, text_key, by_place)
                     SELECT $2, text, source, author_id, created_at, updated_at, deleted_at, $3, $4, $5,
                            FALSE, rejected_by, rejected_at, reject_reason, $6, $7, TRUE
                     FROM translators.proposals WHERE id = $1
                     RETURNING id",
                )
                .bind(p.id)
                .bind(&place.key)
                .bind(&place.story_id)
                .bind(place.line)
                .bind(place.part)
                .bind(batch)
                .bind(en)
                .fetch_one(&mut *tx)
                .await?;
                sqlx::query(
                    "INSERT INTO translators.proposal_versions (proposal_id, text, source, author_id, created_at)
                     SELECT $2, text, source, author_id, created_at
                     FROM translators.proposal_versions WHERE proposal_id = $1 ORDER BY id",
                )
                .bind(p.id)
                .bind(id)
                .execute(&mut *tx)
                .await?;
                id
            };
            s.votes += sqlx::query(
                "INSERT INTO translators.agreements (edit_key, proposal_id, user_id, created_at, variant,
                     story_id, line, part, variant_text, by_place)
                 SELECT $2, $3, user_id, created_at, variant, $4, $5, $6, variant_text, TRUE
                 FROM translators.agreements WHERE proposal_id = $1 AND NOT by_place
                 ON CONFLICT DO NOTHING",
            )
            .bind(p.id)
            .bind(&place.key)
            .bind(id)
            .bind(&place.story_id)
            .bind(place.line)
            .bind(place.part)
            .execute(&mut *tx)
            .await?
            .rows_affected() as i64;
            s.comments += sqlx::query(
                "INSERT INTO translators.comments (edit_key, text, author_id, created_at, deleted_at,
                     resolved_by, resolved_at, story_id, line, part, quote, kind, variant, proposal_id,
                     variant_text, text_key, by_place)
                 SELECT $2, text, author_id, created_at, deleted_at, resolved_by, resolved_at, $4, $5, $6,
                        quote, kind, variant, $3, variant_text, edit_key, TRUE
                 FROM translators.comments WHERE proposal_id = $1 AND NOT by_place ORDER BY id",
            )
            .bind(p.id)
            .bind(&place.key)
            .bind(id)
            .bind(&place.story_id)
            .bind(place.line)
            .bind(place.part)
            .execute(&mut *tx)
            .await?
            .rows_affected() as i64;
            at.push((place.key.clone(), id));
        }
        for table in ["agreements", "comments"] {
            sqlx::query(&format!(
                "DELETE FROM translators.{table} WHERE proposal_id = $1 AND NOT by_place"
            ))
            .bind(p.id)
            .execute(&mut *tx)
            .await?;
        }
        if p.context {
            s.context += 1;
            // Approved for its place: now an approval of the place.
            if let (Some(by), Some(when)) = (p.approved_by, p.approved_at) {
                let place = &places[0];
                sqlx::query(
                    "INSERT INTO translators.approvals (edit_key, proposal_id, text, approved_by, approved_at,
                         story_id, line, part, variant, text_key, by_place)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'proposal', $9, TRUE)
                     ON CONFLICT ((md5(edit_key))) DO NOTHING",
                )
                .bind(&place.key)
                .bind(p.id)
                .bind(&p.text)
                .bind(by)
                .bind(when)
                .bind(&place.story_id)
                .bind(place.line)
                .bind(place.part)
                .bind(en)
                .execute(&mut *tx)
                .await?;
                s.approval_places += 1;
            }
        } else if p.deleted {
            s.deleted += 1;
        } else {
            s.proposals += 1;
            s.proposal_places += i64::try_from(at.len()).unwrap_or(0);
        }
        moved.insert(p.id, at);
    }

    // Approvals of an English: one per place.
    let approvals: Vec<OldApproval> = sqlx::query_as(
        "SELECT edit_key, proposal_id, text, approved_by, approved_at, story_id, line, part, variant
         FROM translators.approvals WHERE NOT by_place ORDER BY approved_at",
    )
    .fetch_all(&mut *tx)
    .await?;
    for a in &approvals {
        let en = a.edit_key.as_str();
        let mut places = places_of(&mut tx, &mut cache, en).await?;
        if places.is_empty() {
            places.extend(story_place(&mut tx, &a.story_id, a.line, a.part).await?);
        }
        if places.is_empty() {
            unmoved(
                &mut tx,
                &mut s,
                "approval",
                a.proposal_id,
                en,
                Some(&a.text),
                "place_gone",
            )
            .await?;
            continue;
        }
        let mut written = 0;
        for place in &places {
            let (variant, text, outdated) = match a.variant.as_str() {
                // The game shows nothing here now (the textmap has no translation): the old pack.
                "game" if place.ru.is_none() && (place.tm || place.ru_old.is_some()) => {
                    s.game_old += 1;
                    let old = place.ru_old.clone().unwrap_or_else(|| a.text.clone());
                    ("old", old, false)
                }
                "game" => match &place.ru {
                    Some(ru) if status::same_text(ru, &a.text) => {
                        s.game_same += 1;
                        ("game", ru.clone(), false)
                    }
                    _ => {
                        s.game_outdated += 1;
                        ("game", a.text.clone(), true)
                    }
                },
                v => (v, a.text.clone(), false),
            };
            let proposal = a.proposal_id.map(|id| {
                moved
                    .get(&id)
                    .and_then(|at| at.iter().find(|(k, _)| *k == place.key))
                    .map_or(id, |(_, there)| *there)
            });
            let done = sqlx::query(
                "INSERT INTO translators.approvals (edit_key, proposal_id, text, approved_by, approved_at,
                     story_id, line, part, outdated_at, variant, text_key, by_place)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CASE WHEN $9 THEN NOW() END, $10, $11, TRUE)
                 ON CONFLICT ((md5(edit_key))) DO NOTHING",
            )
            .bind(&place.key)
            .bind(proposal)
            .bind(&text)
            .bind(a.approved_by)
            .bind(a.approved_at)
            .bind(&place.story_id)
            .bind(place.line)
            .bind(place.part)
            .bind(outdated)
            .bind(variant)
            .bind(en)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if done == 0 {
                s.approval_taken += 1;
            }
            written += done;
        }
        if written == 0 {
            unmoved(
                &mut tx,
                &mut s,
                "approval",
                a.proposal_id,
                en,
                Some(&a.text),
                "decided",
            )
            .await?;
            continue;
        }
        s.approvals += 1;
        s.approval_places += written as i64;
        sqlx::query(
            "DELETE FROM translators.approvals WHERE NOT by_place AND md5(edit_key) = md5($1)",
        )
        .bind(en)
        .execute(&mut *tx)
        .await?;
    }

    // Comments without a proposal (or with one not moved): to their line, else
    // to the first place of the English.
    let comments: Vec<(i64, String, Option<String>, String, i32, i16)> = sqlx::query_as(
        "SELECT id, edit_key, text, story_id, line, part FROM translators.comments
         WHERE NOT by_place ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (id, en, text, story_id, line, part) in comments {
        match own_place(&mut tx, &mut cache, &en, &story_id, line, part).await? {
            Some(place) => {
                sqlx::query(
                    "UPDATE translators.comments SET edit_key = $2, story_id = $3, line = $4, part = $5,
                         text_key = $6, by_place = TRUE WHERE id = $1",
                )
                .bind(id)
                .bind(&place.key)
                .bind(&place.story_id)
                .bind(place.line)
                .bind(place.part)
                .bind(&en)
                .execute(&mut *tx)
                .await?;
                s.comments += 1;
            }
            None => {
                unmoved(
                    &mut tx,
                    &mut s,
                    "comment",
                    Some(id),
                    &en,
                    text.as_deref(),
                    "place_gone",
                )
                .await?;
            }
        }
    }

    // Votes for the game's text, Sova's, the machine's: to their line.
    #[allow(clippy::type_complexity)]
    let votes: Vec<(
        String,
        Uuid,
        String,
        Option<String>,
        Option<i32>,
        Option<i16>,
    )> = sqlx::query_as(
        "SELECT DISTINCT edit_key, user_id, variant, story_id, line, part
             FROM translators.agreements WHERE NOT by_place",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (en, user, variant, story_id, line, part) in votes {
        let place = own_place(
            &mut tx,
            &mut cache,
            &en,
            story_id.as_deref().unwrap_or("@text"),
            line.unwrap_or(0),
            part.unwrap_or(0),
        )
        .await?;
        let Some(place) = place else { continue };
        s.votes += sqlx::query(
            "INSERT INTO translators.agreements (edit_key, proposal_id, user_id, created_at, variant,
                 story_id, line, part, variant_text, by_place)
             SELECT $5, proposal_id, user_id, created_at, variant, $6, $7, $8, variant_text, TRUE
             FROM translators.agreements
             WHERE NOT by_place AND md5(edit_key) = md5($1) AND user_id = $2 AND variant = $3
               AND story_id IS NOT DISTINCT FROM $4
             ON CONFLICT DO NOTHING",
        )
        .bind(&en)
        .bind(user)
        .bind(&variant)
        .bind(&story_id)
        .bind(&place.key)
        .bind(&place.story_id)
        .bind(place.line)
        .bind(place.part)
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;
        sqlx::query(
            "DELETE FROM translators.agreements
             WHERE NOT by_place AND md5(edit_key) = md5($1) AND user_id = $2 AND variant = $3
               AND story_id IS NOT DISTINCT FROM $4",
        )
        .bind(&en)
        .bind(user)
        .bind(&variant)
        .bind(&story_id)
        .execute(&mut *tx)
        .await?;
    }

    // The log and «вышло в паке»: with their proposal, else to every place of
    #[allow(clippy::type_complexity)]
    // the English (an approval went to each), else to their line.
    let logs: Vec<(
        i64,
        String,
        Option<i64>,
        Option<String>,
        Option<i32>,
        Option<i16>,
    )> = sqlx::query_as(
        "SELECT id, edit_key, proposal_id, story_id, line, part
             FROM translators.approval_log WHERE NOT by_place ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (id, en, proposal, story_id, line, part) in logs {
        let targets: Vec<(String, Option<i64>, Place)> = match proposal.and_then(|p| moved.get(&p))
        {
            Some(at) => {
                let mut out = Vec::new();
                for (key, there) in at {
                    if let Some(place) = place_by_key(&mut tx, key).await? {
                        out.push((key.clone(), Some(*there), place));
                    }
                }
                out
            }
            None => {
                let mut all = places_of(&mut tx, &mut cache, &en).await?;
                if all.is_empty() {
                    all.extend(
                        story_place(
                            &mut tx,
                            story_id.as_deref().unwrap_or("@text"),
                            line.unwrap_or(0),
                            part.unwrap_or(0),
                        )
                        .await?,
                    );
                }
                all.into_iter()
                    .map(|p| (p.key.clone(), proposal, p))
                    .collect()
            }
        };
        if targets.is_empty() {
            continue;
        }
        for (key, there, place) in &targets {
            s.log += sqlx::query(
                "INSERT INTO translators.approval_log (edit_key, proposal_id, text, action, user_id,
                     created_at, variant, story_id, line, part, by_place)
                 SELECT $2, $3, text, action, user_id, created_at, variant, $4, $5, $6, TRUE
                 FROM translators.approval_log WHERE id = $1",
            )
            .bind(id)
            .bind(key)
            .bind(*there)
            .bind(&place.story_id)
            .bind(place.line)
            .bind(place.part)
            .execute(&mut *tx)
            .await?
            .rows_affected() as i64;
        }
        sqlx::query("DELETE FROM translators.approval_log WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }

    #[allow(clippy::type_complexity)]
    type ReleaseRow = (
        String,
        i64,
        String,
        String,
        String,
        Option<String>,
        Option<i32>,
        Option<i16>,
    );
    let releases: Vec<ReleaseRow> = sqlx::query_as(
        "SELECT ctid::text, release_id, edit_key, text, kind, story_id, line, part
         FROM translators.release_items WHERE NOT by_place",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (row, release, en, text, kind, story_id, line, part) in releases {
        let story_id = story_id.unwrap_or_else(|| "@text".to_owned());
        let (line, part) = (line.unwrap_or(0), part.unwrap_or(0));
        let places: Vec<Place> = if kind == "context" {
            story_place(&mut tx, &story_id, line, part)
                .await?
                .into_iter()
                .collect()
        } else {
            places_of(&mut tx, &mut cache, &en).await?
        };
        if places.is_empty() {
            unmoved(
                &mut tx,
                &mut s,
                "release",
                Some(release),
                &en,
                Some(&text),
                "place_gone",
            )
            .await?;
            continue;
        }
        for place in &places {
            sqlx::query(
                "INSERT INTO translators.release_items (release_id, edit_key, text, kind, by_place)
                 VALUES ($1, $2, $3, $4, TRUE)",
            )
            .bind(release)
            .bind(&place.key)
            .bind(&text)
            .bind(&kind)
            .execute(&mut *tx)
            .await?;
            s.releases += 1;
        }
        sqlx::query("DELETE FROM translators.release_items WHERE ctid = $1::tid AND NOT by_place")
            .bind(&row)
            .execute(&mut *tx)
            .await?;
    }

    spaced_texts(&mut tx, &mut s).await?;
    shared_places(&mut tx, &mut s).await?;

    if s.moved_any() || s.unmoved > 0 {
        let json = serde_json::to_string(&s).unwrap_or_default();
        sqlx::query(
            "INSERT INTO translators.settings (key, value) VALUES ($1, $2)
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()",
        )
        .bind(SETTING)
        .bind(json)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(s)
}

/// The last move's counts (none before the first) and the rows it left.
pub async fn moved(pool: &PgPool) -> Result<MovedEdits, sqlx::Error> {
    let summary: Option<String> =
        sqlx::query_scalar("SELECT value FROM translators.settings WHERE key = $1")
            .bind(SETTING)
            .fetch_optional(pool)
            .await?;
    let items: Vec<UnmovedEdit> = sqlx::query_as(
        "SELECT id, kind, ref_id, edit_key AS en, text, reason FROM translators.unmoved ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    Ok(MovedEdits {
        summary: summary.and_then(|j| serde_json::from_str(&j).ok()),
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dictionarys_spaces_are_the_game_datas_breaks() {
        assert_eq!(
            spaced("uninfected.  [Cell-Originium"),
            spaced("uninfected.\n\n[Cell-Originium")
        );
        assert_eq!(
            longest_word("a [Code Name] Bobbing").as_deref(),
            Some("bobbing")
        );
        assert_eq!(longest_word("50% off_now!").as_deref(), Some("off\\_now!"));
        assert_eq!(longest_word("tiny"), None);
    }
}
