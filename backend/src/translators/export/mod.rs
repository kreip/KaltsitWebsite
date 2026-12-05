//! The export to the game: Kolooo's textmap, the file uploaded on the Admin
//! tab, as it is — the order of the entries, every field, the spacing — with
//! only the `translation` of the decided places replaced: the approved text
//! (`approved`, for the game) or the most agreed proposal not approved
//! (`review`, for checking; REVIEW in the names). An export with nothing to
//! change is the uploaded file byte for byte. Beside it in the archive,
//! `report.txt`: each changed entry (key, place, before → after, who), the
//! places decided that the textmap does not have (not exported).
//!
//! An «as in the game» approval writes nothing (the file holds it); a place
//! whose text the file holds already is counted, not written.

pub mod json;
pub mod zip;

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use ts_rs::TS;
use utoipa::{IntoParams, ToSchema};

use super::SERVER;
use json::Outcome;

/// What to export.
#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct ExportQuery {
    /// `approved` (for the game) or `review` (proposals, for checking).
    pub mode: String,
    /// Empty: the report and the file list without contents; a file name: that file only.
    /// Left out: everything.
    #[serde(default)]
    pub only: Option<String>,
    /// The archive: the one prepared with the report (`archiveToken`); left
    /// out, it is built anew.
    #[serde(default)]
    pub token: Option<String>,
}

/// One file of an export.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportFile {
    pub name: String,
    /// Size in bytes (UTF-8).
    #[ts(type = "number")]
    pub size: i64,
    pub content: String,
}

impl ExportFile {
    fn new(name: String, content: String) -> Self {
        Self {
            size: i64::try_from(content.len()).unwrap_or(i64::MAX),
            name,
            content,
        }
    }
}

/// One entry changed in the textmap.
#[derive(Debug, Clone, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportChange {
    /// The entry's key.
    pub key: String,
    /// The place in words: `Сюжет › история › реплика 12`, `Оперативник › Amiya › skill.description`.
    pub place: String,
    /// The translation before (empty when there was none).
    pub before: String,
    pub after: String,
    /// Who approved it (`approved`) or proposed it (`review`).
    pub by: String,
}

/// A place decided that the export could not write, and why.
#[derive(Debug, Clone, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportMissing {
    pub key: String,
    pub place: String,
    pub text: String,
    pub by: String,
    /// `notInTextmap` (the place has no entry: a choice, a sticker, a story the textmap
    /// lacks…) or `noField` (the entry has no `translation`).
    pub reason: String,
}

/// What an export wrote and what to know before putting it in the game.
#[derive(Debug, Clone, Default, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportReport {
    pub mode: String,
    /// Unix seconds.
    #[ts(type = "number")]
    pub at: i64,
    pub by: String,
    /// The textmap the export starts from: its name when uploaded, and its sha256.
    pub source: String,
    pub source_sha256: String,
    /// The JSON written: its name in the archive, size in bytes, sha256 (equal to
    /// the source's when nothing changed).
    pub file: String,
    #[ts(type = "number")]
    pub size: i64,
    pub sha256: String,
    /// Entries of the file.
    pub entries: i32,
    /// Entries whose translation changed.
    pub written: i32,
    /// Places decided whose text the file holds already.
    pub same: i32,
    /// Each changed entry, in the file's order.
    pub changes: Vec<ExportChange>,
    /// Places decided and not written.
    pub missing: Vec<ExportMissing>,
    /// `review` mode: places with more than one proposal (the most agreed is exported).
    pub with_alternatives: i32,
    /// How long the build took, in milliseconds.
    #[ts(type = "number")]
    pub millis: i64,
    /// The archive's name.
    pub archive: String,
    /// The list (`only` empty): the archive of exactly this export is being
    /// packed; download it with this token (for 30 minutes).
    pub archive_token: Option<String>,
}

/// The export's files and its report.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportResult {
    pub files: Vec<ExportFile>,
    pub report: ExportReport,
}

/// One decision at one place (one proposal = one place): the approved text
/// there (`approved` mode; «as in the game» too, never written), or the most
/// agreed proposal not approved there (`review`).
#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct Decision {
    /// The place's key (the textmap's, for a place it has).
    pub key: String,
    /// The English the place shows.
    pub english: String,
    pub text: String,
    /// `game` for an approval «as in the game»; `proposal` in review.
    pub variant: String,
    pub by: String,
    pub alternatives: i64,
    /// The place has a textmap entry, and the game's Russian there now.
    pub tm: bool,
    pub ru_here: Option<String>,
    /// A story line's place.
    pub story_id: Option<String>,
    pub ord: Option<i32>,
    /// A game data place.
    pub section: Option<String>,
    pub object_id: Option<String>,
    pub object_en: Option<String>,
    pub field: Option<String>,
    pub idx: Option<i16>,
    pub note: Option<String>,
}

impl Decision {
    /// Nothing to write: an approval «as in the game».
    pub fn as_in_game(&self) -> bool {
        self.variant == "game"
    }
}

/// Every place's decision of a mode (a story only the CN client has waits for its English).
pub async fn decisions(pool: &PgPool, review: bool) -> Result<Vec<Decision>, sqlx::Error> {
    let from = if review {
        "SELECT DISTINCT ON (p.edit_key) p.edit_key AS key, COALESCE(p.text_key, p.edit_key) AS english,
                p.text, 'proposal' AS variant, COALESCE(NULLIF(u.nickname, ''), u.uid) AS by,
                COUNT(*) OVER (PARTITION BY p.edit_key) AS alternatives
         FROM translators.proposals p JOIN users u ON u.id = p.author_id
         WHERE p.deleted_at IS NULL AND p.rejected_at IS NULL AND NOT p.context AND p.by_place
           AND p.outdated_at IS NULL
           AND NOT EXISTS (SELECT 1 FROM translators.approvals a
                           WHERE a.edit_key = p.edit_key AND a.outdated_at IS NULL)
         ORDER BY p.edit_key,
                  (SELECT COUNT(*) FROM translators.agreements g WHERE g.proposal_id = p.id) DESC,
                  p.created_at"
    } else {
        "SELECT a.edit_key AS key, COALESCE(a.text_key, a.edit_key) AS english, a.text, a.variant,
                COALESCE(NULLIF(u.nickname, ''), u.uid) AS by, 1::bigint AS alternatives
         FROM translators.approvals a JOIN users u ON u.id = a.approved_by
         WHERE a.outdated_at IS NULL AND a.by_place"
    };
    sqlx::query_as(&format!(
        "SELECT x.key, x.english, x.text, x.variant, x.by, x.alternatives,
                (s.tm_key IS NOT NULL OR q.tm_key IS NOT NULL) AS tm,
                CASE WHEN s.place_key IS NOT NULL THEN s.ru_game WHEN q.tm_key IS NOT NULL THEN q.ru END AS ru_here,
                s.story_id, s.ord, q.section, q.object_id, q.object_en, q.field, q.idx, q.note
         FROM ({from}) x
         LEFT JOIN translators.story_lines s ON s.server = $1 AND s.place_key = x.key
         LEFT JOIN LATERAL (SELECT * FROM translators.text_places y
                            WHERE y.server = $1 AND y.place_key = x.key
                            ORDER BY y.section, y.object_id, y.ord LIMIT 1) q ON TRUE
         WHERE x.key NOT LIKE 'cn:%'
         ORDER BY x.key"
    ))
    .bind(SERVER)
    .fetch_all(pool)
    .await
}

/// The decisions with the keys written with theirs (`tm_twins`: a skill's other levels with
/// the template's English), each such key a decision of its own; `places` gets their words
/// (the place's, with the key's level).
pub async fn with_twins(
    pool: &PgPool,
    decided: Vec<Decision>,
    places: &mut HashMap<String, String>,
) -> Result<Vec<Decision>, sqlx::Error> {
    let keys: Vec<&str> = decided
        .iter()
        .filter(|d| d.tm)
        .map(|d| d.key.as_str())
        .collect();
    let twins: Vec<(String, String)> = sqlx::query_as(
        "SELECT tm_key, twin FROM translators.tm_twins WHERE server = $1 AND tm_key = ANY($2)
         ORDER BY tm_key, twin",
    )
    .bind(SERVER)
    .bind(&keys)
    .fetch_all(pool)
    .await?;
    let by_key: HashMap<&str, &Decision> = decided.iter().map(|d| (d.key.as_str(), d)).collect();
    let mut extra = Vec::new();
    for (key, twin) in twins {
        let Some(d) = by_key.get(key.as_str()) else {
            continue;
        };
        let words = places.get(&key).cloned().unwrap_or_else(|| key.clone());
        let level = level_word(&twin);
        places.insert(twin.clone(), format!("{words} · {level}"));
        let mut copy = (*d).clone();
        copy.key = twin;
        // The game's Russian there is not known: the export compares with the file's own.
        copy.ru_here = None;
        extra.push(copy);
    }
    let mut out = decided;
    out.extend(extra);
    Ok(out)
}

/// `skill_table:x:levels:6:description` → `уровень 7`.
fn level_word(key: &str) -> String {
    let mut parts = key.split(':');
    while let Some(p) = parts.next() {
        if p == "levels"
            && let Some(n) = parts.next().and_then(|n| n.parse::<u32>().ok())
        {
            return format!("уровень {}", n + 1);
        }
    }
    key.to_owned()
}

/// A place in words, for the report: `Сюжет › <история> › реплика 12`,
/// `Оперативник › Amiya [char_002_amiya] › skill.description 2`,
/// `Интерфейс и прочее › <таблица> › <остаток ключа>`. `stories` names each story.
pub fn place_words(d: &Decision, stories: &HashMap<String, String>) -> String {
    if let Some(id) = &d.story_id {
        let name = stories.get(id).map_or(id.as_str(), String::as_str);
        return format!("Сюжет › {name} › реплика {}", d.ord.unwrap_or(0) + 1);
    }
    let (Some(section), Some(object_id), Some(field)) = (&d.section, &d.object_id, &d.field) else {
        return d.key.clone();
    };
    let section = match section.as_str() {
        "operators" => "Оперативник",
        "enemies" => "Враг",
        "stages" => "Этап",
        "items" => "Предмет",
        "archives" => "Архивы",
        "other" => "Интерфейс и прочее",
        other => other,
    };
    let object = match d.object_en.as_deref().filter(|n| n != object_id) {
        Some(name) => format!("{name} [{object_id}]"),
        None => object_id.clone(),
    };
    let field = match d.note.as_deref().filter(|n| !n.is_empty()) {
        Some(note) if field == super::textmap::apply::TM_FIELD => note.to_owned(),
        _ if d.idx.unwrap_or(0) > 0 => format!("{field} {}", d.idx.unwrap_or(0)),
        _ => field.clone(),
    };
    format!("{section} › {object} › {field}")
}

/// The textmap the export starts from.
pub struct Source<'a> {
    pub path: &'a Path,
    /// Its name and date when uploaded, for the report.
    pub name: &'a str,
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// The export: the textmap with the decisions put in, and the report. `places` holds
/// each decision's place in words (by key).
pub fn build(
    decisions: &[Decision],
    places: &HashMap<String, String>,
    source: &Source<'_>,
    review: bool,
    by: &str,
    at: i64,
) -> anyhow::Result<ExportResult> {
    let started = Instant::now();
    let src = std::fs::read(source.path)
        .map_err(|e| anyhow::anyhow!("textmap {}: {e}", source.path.display()))?;
    let spots = json::spots(&src)?;
    let written: Vec<&Decision> = decisions.iter().filter(|d| !d.as_in_game()).collect();
    let texts: HashMap<&str, &str> = written
        .iter()
        .map(|d| (d.key.as_str(), d.text.as_str()))
        .collect();
    let (out, done) = json::patch(&src, &spots, &texts)?;
    let by_key: HashMap<&str, &Decision> = written.iter().map(|d| (d.key.as_str(), *d)).collect();
    let place_of = |key: &str| places.get(key).cloned().unwrap_or_else(|| key.to_owned());

    let tag = if review { "REVIEW_" } else { "" };
    let when = chrono::DateTime::from_timestamp(at, 0)
        .map(|t| t.format("%Y-%m-%d_%H%M").to_string())
        .unwrap_or_default();
    let source_sha256 = sha(&src);
    // Nothing written: the same bytes, the same hash.
    let sha256 = if out.len() == src.len() && out == src {
        source_sha256.clone()
    } else {
        sha(&out)
    };
    let mut report = ExportReport {
        mode: if review { "review" } else { "approved" }.to_owned(),
        at,
        by: by.to_owned(),
        source: source.name.to_owned(),
        source_sha256,
        file: format!("{tag}textmap.json"),
        size: i64::try_from(out.len()).unwrap_or(i64::MAX),
        sha256,
        entries: i32::try_from(spots.len()).unwrap_or(i32::MAX),
        archive: format!("translators_{tag}textmap_{when}.zip"),
        ..ExportReport::default()
    };
    drop(src);
    // The changes in the file's order.
    for spot in &spots {
        if let (Some(Outcome::Changed(before)), Some(d)) =
            (done.get(&spot.key), by_key.get(spot.key.as_str()))
        {
            report.changes.push(ExportChange {
                key: spot.key.clone(),
                place: place_of(&spot.key),
                before: before.clone(),
                after: d.text.clone(),
                by: d.by.clone(),
            });
        }
    }
    report.written = i32::try_from(report.changes.len()).unwrap_or(i32::MAX);
    for d in decisions {
        let missing = match done.get(&d.key) {
            _ if d.as_in_game() => None,
            Some(Outcome::Same) => {
                report.same += 1;
                None
            }
            Some(Outcome::Changed(_)) => None,
            Some(Outcome::NoField) => Some("noField"),
            None => Some("notInTextmap"),
        };
        if d.as_in_game() {
            report.same += 1;
        }
        report.with_alternatives += i32::from(d.alternatives > 1);
        if let Some(reason) = missing {
            report.missing.push(ExportMissing {
                key: d.key.clone(),
                place: place_of(&d.key),
                text: d.text.clone(),
                by: d.by.clone(),
                reason: reason.to_owned(),
            });
        }
    }
    let content = String::from_utf8(out).map_err(|e| {
        anyhow::anyhow!(
            "textmap: not UTF-8 at byte {}",
            e.utf8_error().valid_up_to()
        )
    })?;
    report.millis = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
    let files = vec![
        ExportFile::new(report.file.clone(), content),
        ExportFile::new(format!("{tag}report.txt"), report_text(&report)),
    ];
    Ok(ExportResult { files, report })
}

/// A value on one line of the report: line breaks as `\n`.
fn one_line(s: &str) -> String {
    s.replace('\r', "\\r").replace('\n', "\\n")
}

/// The report as a text file in the archive.
pub fn report_text(r: &ExportReport) -> String {
    let mut out = String::new();
    let when = chrono::DateTime::from_timestamp(r.at, 0)
        .map(|t| t.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_default();
    let review = r.mode == "review";
    out.push_str(&format!(
        "Выгрузка раздела «Для переводчиков» — textmap\nРежим: {}\nКогда: {when}\nКто выгрузил: {}\n\n",
        if review {
            "все предложения — на проверку (REVIEW, не для игры)"
        } else {
            "утверждённое — для игры"
        },
        r.by
    ));
    out.push_str(&format!(
        "Исходный textmap: {}\n  sha256 {}\nВыгрузка: {} — {} байт, записей {}\n  sha256 {}{}\n\n",
        r.source,
        r.source_sha256,
        r.file,
        r.size,
        r.entries,
        r.sha256,
        if r.written == 0 {
            " (равна исходному файлу)"
        } else {
            ""
        }
    ));
    out.push_str(&format!(
        "Изменено записей: {}\nУже совпадали с textmap (не меняются): {}\nНе выгружено: {}\n",
        r.written,
        r.same,
        r.missing.len()
    ));
    if review {
        out.push_str(&format!(
            "Мест с несколькими предложениями (взято с наибольшим «согласен»): {}\n",
            r.with_alternatives
        ));
    }
    let who = if review {
        "предложил(а)"
    } else {
        "утвердил(а)"
    };
    out.push_str("\nИзменённые записи (в порядке файла):\n");
    for c in &r.changes {
        out.push_str(&format!(
            "\n{}\n  место: {}\n  было: {}\n  стало: {}\n  {who}: {}\n",
            c.key,
            c.place,
            if c.before.is_empty() {
                "(пусто)".to_owned()
            } else {
                one_line(&c.before)
            },
            one_line(&c.after),
            c.by
        ));
    }
    if !r.missing.is_empty() {
        out.push_str(
            "\nНе выгружено — этих мест нет в textmap (выборы, надписи, истории, которых нет в файле…):\n",
        );
        for m in &r.missing {
            out.push_str(&format!(
                "\n{}\n  место: {}\n  текст: {}\n  {who}: {}\n{}",
                m.key,
                m.place,
                one_line(&m.text),
                m.by,
                if m.reason == "noField" {
                    "  у записи нет поля translation\n"
                } else {
                    ""
                }
            ));
        }
    }
    out.push_str(
        "\nКак проверить: загрузите файл обратно во вкладке «Админ» → «Textmap» и запустите импорт — \
         на сайте ничего не должно поменяться, утверждённое станет текстом «в игре».\n",
    );
    out
}

/// A pack version and what went out in it.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Release {
    #[ts(type = "number")]
    pub id: i64,
    pub version: String,
    pub note: Option<String>,
    pub by: Option<String>,
    #[ts(type = "number")]
    pub at: i64,
    /// Entries marked: textmap entries (`dictionary`; before the textmap, dictionary lines),
    /// and the old kinds — plugin lines, one-place lines.
    pub dictionary: i32,
    pub plugin: i32,
    pub context: i32,
}

/// Mark a pack version: which version, and a note.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInput {
    pub version: String,
    #[serde(default)]
    pub note: Option<String>,
}

/// Mark every approved place the textmap has, not «as in the game», whose text is not
/// the game's there and has not gone out with the same text, as gone out in `version`
/// (kind `dictionary`: an entry of the textmap). Returns the release's id; nothing new is
/// still a release (0).
pub async fn mark_release(
    pool: &PgPool,
    version: &str,
    note: Option<&str>,
    by: uuid::Uuid,
) -> Result<i64, sqlx::Error> {
    let decided = decisions(pool, false).await?;
    let mut tx = pool.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO translators.releases (version, note, released_by) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(version)
    .bind(note)
    .bind(by)
    .fetch_one(&mut *tx)
    .await?;
    for d in decided
        .iter()
        .filter(|d| d.tm && !d.as_in_game() && d.ru_here.as_deref() != Some(d.text.as_str()))
    {
        sqlx::query(
            "INSERT INTO translators.release_items (release_id, edit_key, text, kind)
             SELECT $1, $2, $3, 'dictionary'
             WHERE NOT EXISTS (SELECT 1 FROM translators.release_items i
                               WHERE i.edit_key = $2 AND i.text = $3
                                 AND i.story_id IS NULL AND i.line IS NULL AND i.part IS NULL)",
        )
        .bind(id)
        .bind(&d.key)
        .bind(&d.text)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(id)
}

/// Every pack version marked, newest first, with its counts.
pub async fn releases(pool: &PgPool) -> Result<Vec<Release>, sqlx::Error> {
    #[allow(clippy::type_complexity)]
    let rows: Vec<(
        i64,
        String,
        Option<String>,
        Option<String>,
        chrono::DateTime<chrono::Utc>,
        i64,
        i64,
        i64,
    )> = sqlx::query_as(
        "SELECT r.id, r.version, r.note, COALESCE(NULLIF(u.nickname, ''), u.uid), r.released_at,
                    COUNT(*) FILTER (WHERE i.kind = 'dictionary'),
                    COUNT(*) FILTER (WHERE i.kind = 'plugin'),
                    COUNT(*) FILTER (WHERE i.kind = 'context')
             FROM translators.releases r
             LEFT JOIN users u ON u.id = r.released_by
             LEFT JOIN translators.release_items i ON i.release_id = r.id
             GROUP BY r.id, u.nickname, u.uid ORDER BY r.id DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, version, note, by, at, d, p, c)| Release {
            id,
            version,
            note,
            by,
            at: at.timestamp(),
            dictionary: i32::try_from(d).unwrap_or(i32::MAX),
            plugin: i32::try_from(p).unwrap_or(i32::MAX),
            context: i32::try_from(c).unwrap_or(i32::MAX),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decision(key: &str, text: &str, variant: &str) -> Decision {
        Decision {
            key: key.into(),
            english: "x".into(),
            text: text.into(),
            variant: variant.into(),
            by: "lead".into(),
            alternatives: 1,
            tm: true,
            ..Decision::default()
        }
    }

    fn file(dir: &Path) -> std::path::PathBuf {
        let path = dir.join("textmap.json");
        std::fs::write(
            &path,
            "[\n{\"key\":\"a\",\"en\":\"A\",\"translation\":\"А\"},\n{\"key\":\"b\",\"en\":\"B\",\"translation\":\"\"},\n{\"key\":\"c\",\"en\":\"C\",\"translation\":\"Ц\"}\n]\n",
        )
        .unwrap();
        path
    }

    #[test]
    fn a_twins_level_in_words() {
        assert_eq!(
            level_word("skill_table:skchr_x_2:levels:6:description"),
            "уровень 7"
        );
        assert_eq!(
            level_word("character_table:x:name"),
            "character_table:x:name"
        );
    }

    #[test]
    fn no_decisions_no_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = file(dir.path());
        let source = Source {
            path: &path,
            name: "t.json",
        };
        let r = build(
            &[decision("a", "А", "game"), decision("c", "Ц", "proposal")],
            &HashMap::new(),
            &source,
            false,
            "me",
            0,
        )
        .unwrap();
        assert_eq!(r.report.sha256, r.report.source_sha256);
        assert_eq!(r.files[0].content, std::fs::read_to_string(&path).unwrap());
        assert_eq!((r.report.written, r.report.same), (0, 2));
        assert!(r.report.missing.is_empty());
    }

    #[test]
    fn one_decision_one_entry() {
        let dir = tempfile::tempdir().unwrap();
        let path = file(dir.path());
        let source = Source {
            path: &path,
            name: "t.json",
        };
        let places = HashMap::from([("b".to_owned(), "Сюжет › 0-1 › реплика 2".to_owned())]);
        let r = build(
            &[
                decision("b", "Б\nбэ", "proposal"),
                decision("line:x#1.0", "нет", "proposal"),
            ],
            &places,
            &source,
            true,
            "me",
            0,
        )
        .unwrap();
        let before = std::fs::read_to_string(&path).unwrap();
        let after = &r.files[0].content;
        let diff: Vec<(&str, &str)> = before
            .lines()
            .zip(after.lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(
            diff,
            [(
                "{\"key\":\"b\",\"en\":\"B\",\"translation\":\"\"},",
                "{\"key\":\"b\",\"en\":\"B\",\"translation\":\"Б\\nбэ\"},"
            )]
        );
        assert_eq!(r.files[0].name, "REVIEW_textmap.json");
        assert_eq!(r.report.written, 1);
        assert_eq!(r.report.changes[0].place, "Сюжет › 0-1 › реплика 2");
        assert_eq!(r.report.missing.len(), 1);
        assert_eq!(r.report.missing[0].reason, "notInTextmap");
        let text = &r.files[1].content;
        assert!(
            text.contains("было: (пусто)\n  стало: Б\\nбэ\n  предложил(а): lead"),
            "{text}"
        );
    }

    #[test]
    fn places_in_words() {
        let mut d = decision("k", "т", "proposal");
        d.section = Some("operators".into());
        d.object_id = Some("char_002_amiya".into());
        d.object_en = Some("Amiya".into());
        d.field = Some("skill.description".into());
        d.idx = Some(2);
        assert_eq!(
            place_words(&d, &HashMap::new()),
            "Оперативник › Amiya [char_002_amiya] › skill.description 2"
        );
        d.section = Some("other".into());
        d.object_id = Some("item_table".into());
        d.object_en = Some("item_table".into());
        d.field = Some("tm".into());
        d.note = Some("items:3003:name".into());
        assert_eq!(
            place_words(&d, &HashMap::new()),
            "Интерфейс и прочее › item_table › items:3003:name"
        );
        let mut s = decision("k", "т", "proposal");
        s.story_id = Some("main_0_level_main_00-01_end".into());
        s.ord = Some(3);
        let names = HashMap::from([(
            "main_0_level_main_00-01_end".to_owned(),
            "0-1 Свернуть".to_owned(),
        )]);
        assert_eq!(place_words(&s, &names), "Сюжет › 0-1 Свернуть › реплика 4");
    }

    /// The real textmap (`TRANSLATORS_TEXTMAP_FILE`): no edits → the same bytes; one edit → one entry differs.
    #[test]
    #[ignore = "reads the textmap from TRANSLATORS_TEXTMAP_FILE"]
    fn the_real_textmap_round_trip() {
        let path = std::path::PathBuf::from(
            std::env::var("TRANSLATORS_TEXTMAP_FILE").expect("TRANSLATORS_TEXTMAP_FILE"),
        );
        let source = Source {
            path: &path,
            name: "real",
        };
        let r = build(&[], &HashMap::new(), &source, false, "me", 0).unwrap();
        assert_eq!(r.report.sha256, r.report.source_sha256);
        println!(
            "no edits: {} bytes, {} entries, sha256 {} = source, {} ms",
            r.report.size, r.report.entries, r.report.sha256, r.report.millis
        );
        let orig = std::fs::read_to_string(&path).unwrap();
        // One edit: the first story entry whose translation has a line break.
        let spots = json::spots(orig.as_bytes()).unwrap();
        let key = spots
            .iter()
            .find(|s| {
                s.key.starts_with("story:")
                    && s.translation
                        .clone()
                        .is_some_and(|t| orig[t].contains("\\n"))
            })
            .map(|s| s.key.clone())
            .unwrap();
        let d = decision(&key, "Тест\nвторая строка", "proposal");
        let r = build(&[d], &HashMap::new(), &source, false, "me", 0).unwrap();
        let a: Vec<&str> = orig.split_inclusive('\n').collect();
        let b: Vec<&str> = r.files[0].content.split_inclusive('\n').collect();
        assert_eq!(a.len(), b.len());
        let diff: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
        assert_eq!(diff.len(), 1, "one entry");
        assert_eq!(r.report.written, 1);
        println!(
            "one edit: line {}, {} ms\n- {}+ {}",
            diff[0] + 1,
            r.report.millis,
            a[diff[0]],
            b[diff[0]]
        );
    }
}
