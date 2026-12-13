//! The section's own migrations and queries (schema `translators`).

use sqlx::PgPool;
use uuid::Uuid;

use super::dto::TranslatorLine;

/// Ordered migrations, tracked in `translators._migrations`, apart from the
/// upstream ledger.
const MIGRATIONS: &[(&str, &str)] = &[
    ("t001_init", include_str!("migrations/t001_init.sql")),
    (
        "t002_glossary",
        include_str!("migrations/t002_glossary.sql"),
    ),
    ("t003_edits", include_str!("migrations/t003_edits.sql")),
    ("t004_context", include_str!("migrations/t004_context.sql")),
    ("t005_names", include_str!("migrations/t005_names.sql")),
    (
        "t006_votes_reads",
        include_str!("migrations/t006_votes_reads.sql"),
    ),
    ("t007_approve", include_str!("migrations/t007_approve.sql")),
    (
        "t008_roles_releases",
        include_str!("migrations/t008_roles_releases.sql"),
    ),
    ("t009_history", include_str!("migrations/t009_history.sql")),
    (
        "t010_settings",
        include_str!("migrations/t010_settings.sql"),
    ),
    ("t011_texts", include_str!("migrations/t011_texts.sql")),
    (
        "t012_place_notes",
        include_str!("migrations/t012_place_notes.sql"),
    ),
    (
        "t013_long_keys",
        include_str!("migrations/t013_long_keys.sql"),
    ),
    (
        "t014_place_names",
        include_str!("migrations/t014_place_names.sql"),
    ),
    (
        "t015_glossary_suggestions",
        include_str!("migrations/t015_glossary_suggestions.sql"),
    ),
    ("t016_tags", include_str!("migrations/t016_tags.sql")),
    (
        "t017_only_here",
        include_str!("migrations/t017_only_here.sql"),
    ),
    (
        "t018_three_roles",
        include_str!("migrations/t018_three_roles.sql"),
    ),
    (
        "t019_problems",
        include_str!("migrations/t019_problems.sql"),
    ),
    (
        "t020_glossary_changes",
        include_str!("migrations/t020_glossary_changes.sql"),
    ),
    (
        "t021_skill_levels",
        include_str!("migrations/t021_skill_levels.sql"),
    ),
    ("t022_batches", include_str!("migrations/t022_batches.sql")),
    (
        "t023_lettered",
        include_str!("migrations/t023_lettered.sql"),
    ),
    (
        "t024_cn_places",
        include_str!("migrations/t024_cn_places.sql"),
    ),
    ("t025_genders", include_str!("migrations/t025_genders.sql")),
    ("t026_cn_only", include_str!("migrations/t026_cn_only.sql")),
    ("t027_tracker", include_str!("migrations/t027_tracker.sql")),
    ("t028_textmap", include_str!("migrations/t028_textmap.sql")),
    (
        "t029_old_pack",
        include_str!("migrations/t029_old_pack.sql"),
    ),
    (
        "t030_by_place",
        include_str!("migrations/t030_by_place.sql"),
    ),
    ("t031_levels", include_str!("migrations/t031_levels.sql")),
    (
        "t032_story_titles",
        include_str!("migrations/t032_story_titles.sql"),
    ),
    (
        "t033_glossary_sheets",
        include_str!("migrations/t033_glossary_sheets.sql"),
    ),
    (
        "t034_common_words",
        include_str!("migrations/t034_common_words.sql"),
    ),
];

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(
        "CREATE SCHEMA IF NOT EXISTS translators;
         CREATE TABLE IF NOT EXISTS translators._migrations (
             name TEXT PRIMARY KEY,
             applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
         );",
    )
    .execute(pool)
    .await?;
    let applied: std::collections::HashSet<String> =
        sqlx::query_scalar("SELECT name FROM translators._migrations")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect();
    for (name, sql) in MIGRATIONS {
        if applied.contains(*name) {
            continue;
        }
        let mut tx = pool.begin().await?;
        sqlx::raw_sql(sql).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO translators._migrations (name) VALUES ($1)")
            .bind(name)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        tracing::info!(migration = name, "applied translators migration");
    }
    Ok(())
}

/// The member's role (`user`, `translator` or `admin`, as a one-item list)
/// and game nickname, or `None` for a non-member.
pub async fn member_role(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<(Vec<String>, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT m.roles, NULLIF(u.nickname, '') FROM translators.members m
         JOIN users u ON u.id = m.user_id WHERE m.user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// The rule that marks a line's recommended variant: `A` or `B` (`B` when the lead never chose).
pub async fn recommend_rule(pool: &PgPool) -> Result<String, sqlx::Error> {
    let value: Option<String> =
        sqlx::query_scalar("SELECT value FROM translators.settings WHERE key = 'recommend_rule'")
            .fetch_optional(pool)
            .await?;
    Ok(value.filter(|v| v == "A").unwrap_or_else(|| "B".to_owned()))
}

/// Set the rule for the whole team (the caller checked it is the lead and the value is `A` or `B`).
pub async fn set_recommend_rule(pool: &PgPool, rule: &str, by: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO translators.settings (key, value, updated_by) VALUES ('recommend_rule', $1, $2)
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_by = EXCLUDED.updated_by,
             updated_at = NOW()",
    )
    .bind(rule)
    .bind(by)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn add_member(pool: &PgPool, user_id: Uuid, note: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO translators.members (user_id, note) VALUES ($1, $2) ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(note)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct Row {
    line: i32,
    part: i16,
    kind: String,
    speaker_en: String,
    speaker_ru: Option<String>,
    en: String,
    ru_game: Option<String>,
    ru_game_source: Option<String>,
    ru_game_match: Option<String>,
    plugin_role: Option<String>,
    ru_dict: Option<String>,
    speaker_cn: Option<String>,
    cn: Option<String>,
    speaker_gender: Option<String>,
    sova: Option<String>,
    artem: Option<String>,
    ai: Option<String>,
    edit_key: String,
    place_key: Option<String>,
    cn_only: bool,
    ru_old: Option<String>,
    tm_key: Option<String>,
}

/// One story's lines in file order. Sova's and the AI's texts only when
/// `hints` (the caller is a signed-in translator); otherwise they never leave
/// the database.
pub async fn story_lines(
    pool: &PgPool,
    server: &str,
    story_id: &str,
    hints: bool,
) -> Result<Vec<TranslatorLine>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT line, part, kind, speaker_en, speaker_ru, en, ru_game, ru_game_source, ru_game_match,
                plugin_role, ru_dict, speaker_cn, cn, speaker_gender, edit_key, place_key, cn_only, ru_old, tm_key,
                CASE WHEN $3 THEN sova END AS sova,
                CASE WHEN $3 THEN artem END AS artem,
                CASE WHEN $3 THEN ai END AS ai
         FROM translators.story_lines
         WHERE server = $1 AND story_id = $2
         ORDER BY ord",
    )
    .bind(server)
    .bind(story_id)
    .bind(hints)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Row::into_line).collect())
}

/// The first story line holding each English (in story order), with its story:
/// a text the search found is shown and edited there.
pub async fn first_story_lines(
    pool: &PgPool,
    server: &str,
    keys: &[String],
) -> Result<Vec<(String, TranslatorLine)>, sqlx::Error> {
    let rows: Vec<(String, Row)> = sqlx::query_as::<_, StoryRow>(
        "SELECT DISTINCT ON (edit_key) story_id, line, part, kind, speaker_en, speaker_ru, en, ru_game,
                ru_game_source, ru_game_match, plugin_role, ru_dict, speaker_cn, cn, speaker_gender, edit_key, place_key, cn_only, ru_old, tm_key, sova, artem, ai
         FROM translators.story_lines
         WHERE server = $1 AND edit_key = ANY($2)
         ORDER BY edit_key, story_id, ord",
    )
    .bind(server)
    .bind(keys)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| (r.story_id, r.row))
    .collect();
    Ok(rows
        .into_iter()
        .map(|(id, r)| (id, r.into_line()))
        .collect())
}

#[derive(sqlx::FromRow)]
struct StoryRow {
    story_id: String,
    #[sqlx(flatten)]
    row: Row,
}

impl Row {
    fn into_line(self) -> TranslatorLine {
        let r = self;
        TranslatorLine {
            line: u32::try_from(r.line).unwrap_or(0),
            part: r.part,
            kind: r.kind,
            speaker_en: r.speaker_en,
            speaker_ru: r.speaker_ru,
            en: r.en,
            ru_game: r.ru_game,
            ru_old: r.ru_old,
            tm_key: r.tm_key,
            ru_game_before: None,
            ru_game_changed_at: None,
            ru_game_source: r.ru_game_source,
            ru_game_match: r.ru_game_match,
            plugin_role: r.plugin_role,
            ru_dict: r.ru_dict,
            speaker_cn: r.speaker_cn,
            cn: r.cn.clone(),
            speaker_gender: r.speaker_gender,
            owner: None,
            sova: r.sova,
            artem: r.artem,
            ai: r.ai,
            terms: Vec::new(),
            // A line of a story only the CN client has is its own entry: editable when its Chinese has a word.
            editable: if r.cn_only {
                r.cn.as_deref()
                    .is_some_and(|c| c.chars().any(char::is_alphabetic))
            } else {
                super::edits::status::editable(&r.edit_key)
            },
            context_allowed: false,
            edit_key: r.place_key.unwrap_or_else(|| r.edit_key.clone()),
            text_key: r.edit_key,
            places: 1,
            shared: 0,
            status: String::new(),
            variant_glossary: Vec::new(),
            level_texts: 0,
            cn_only: r.cn_only,
        }
    }
}

/// When the server's lines were last imported, if ever.
pub async fn last_import(
    pool: &PgPool,
    server: &str,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, sqlx::Error> {
    sqlx::query_scalar("SELECT MAX(finished_at) FROM translators.imports WHERE server = $1")
        .bind(server)
        .fetch_one(pool)
        .await
}

/// The last finished import's time and summary.
pub async fn last_import_summary(
    pool: &PgPool,
    server: &str,
) -> Result<Option<(chrono::DateTime<chrono::Utc>, serde_json::Value)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT finished_at, summary FROM translators.imports WHERE server = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(server)
    .fetch_optional(pool)
    .await
}
