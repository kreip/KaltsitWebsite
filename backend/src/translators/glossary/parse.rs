//! The team glossary (a Google Sheet, read as its xlsx export) into terms.
//!
//! Sheet and cell rules (translators/README.md, "XUnity dictionary and plugin
//! format"): sheets found by name, case-insensitive (Sova's by its prefix, Excel
//! cuts names at 31 characters); the first row is a header; rows without
//! Russian are skipped; every cell is trimmed; empty sheets are not an error.
//!
//! * `A / B` in a cell is several English keys for one Russian;
//! * on Sova's sheet only, `A, B` → `X, Y` pairs up when the counts match,
//!   else every English key gets the whole Russian;
//! * `Amiya (Guard)`: the key is `Amiya`, the bracket is shown beside it.

use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};

/// How a sheet is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SheetRule {
    /// The sheet's name as the team writes it, for «лист … не найден».
    title: &'static str,
    /// Lower-case names (the current one first, then the ones it had before), or prefixes when `prefix`.
    names: &'static [&'static str],
    prefix: bool,
    /// A sheet the team may drop (Sova's): not missing when absent.
    optional: bool,
    /// The characters sheet: a real name beside some call signs, in C and D.
    real_names: bool,
    /// Terms match only with the case as written (names, classes, races).
    case_sensitive: bool,
    from_sova: bool,
    /// Column of the Russian plural, if the sheet has one.
    plural: Option<usize>,
    /// Columns of the note (shown beside the term) and the comment.
    note: Option<usize>,
    comment: Option<usize>,
    cn: Option<usize>,
}

const SHEETS: &[SheetRule] = &[
    SheetRule {
        title: "Игровые персонажи",
        names: &["игровые персонажи"],
        optional: false,
        real_names: true,
        prefix: false,
        case_sensitive: true,
        from_sova: false,
        plural: None,
        note: None,
        comment: Some(4),
        cn: None,
    },
    SheetRule {
        title: "Классы и подклассы",
        names: &["классы и подклассы"],
        optional: false,
        real_names: false,
        prefix: false,
        case_sensitive: true,
        from_sova: false,
        plural: None,
        note: Some(2),
        comment: Some(4),
        cn: Some(3),
    },
    SheetRule {
        title: "Расы и не только",
        names: &["расы и не только"],
        optional: false,
        real_names: false,
        prefix: false,
        case_sensitive: true,
        from_sova: false,
        plural: Some(2),
        note: None,
        comment: Some(3),
        cn: None,
    },
    SheetRule {
        title: "Термины и прочее",
        names: &["термины и прочее", "различные термины"],
        optional: false,
        real_names: false,
        prefix: false,
        case_sensitive: false,
        from_sova: false,
        plural: None,
        note: None,
        comment: Some(2),
        cn: None,
    },
    SheetRule {
        title: "Имена (NPC) и прочее",
        names: &["имена (npc) и прочее"],
        optional: false,
        real_names: false,
        prefix: false,
        case_sensitive: true,
        from_sova: false,
        plural: None,
        note: None,
        comment: Some(2),
        cn: None,
    },
    SheetRule {
        title: "Организации",
        names: &["организации"],
        optional: false,
        real_names: false,
        prefix: false,
        case_sensitive: true,
        from_sova: false,
        plural: None,
        note: None,
        comment: Some(2),
        cn: None,
    },
    SheetRule {
        title: "Страны, города и локации",
        names: &["страны, города и локации"],
        optional: false,
        real_names: false,
        prefix: false,
        case_sensitive: true,
        from_sova: false,
        plural: None,
        note: None,
        comment: Some(2),
        cn: None,
    },
    SheetRule {
        title: "Украдено у Совы",
        names: &["украдено у совы"],
        optional: true,
        real_names: false,
        prefix: true,
        case_sensitive: true,
        from_sova: true,
        plural: None,
        note: Some(2),
        comment: Some(4),
        cn: None,
    },
];

/// One glossary entry: one row's English (one of its variants) and its Russian.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Term {
    pub sheet: String,
    /// 1-based row in the sheet, for "open in the sheet".
    pub row: u32,
    /// The English as written in the cell (all variants).
    pub en: String,
    /// The search key: one English variant without its bracket.
    pub key: String,
    /// The bracket after the key (`Guard` in `Amiya (Guard)`), if any.
    pub qualifier: Option<String>,
    pub ru: String,
    pub ru_plural: Option<String>,
    pub note: Option<String>,
    pub synonyms: Option<String>,
    pub comment: Option<String>,
    pub cn: Option<String>,
    pub case_sensitive: bool,
    pub from_sova: bool,
    /// Unix seconds of the last change of its Russian in the sheet, when known
    /// (set from the stored copy; the parser leaves it None).
    pub changed_at: Option<i64>,
    /// The key is also an everyday English word («Will», «Young», «Guard»): the story writes
    /// it in lower case at least as often as with a capital, so at the start of a sentence it
    /// is the word, not the name (`matcher::common_words`; set by the recount, the parser
    /// leaves it false).
    pub common_word: bool,
}

fn cell(row: &[Data], i: usize) -> String {
    row.get(i)
        .map(|d| d.to_string().trim().to_owned())
        .unwrap_or_default()
}

fn opt(row: &[Data], i: Option<usize>) -> Option<String> {
    i.map(|i| cell(row, i)).filter(|s| !s.is_empty())
}

/// `Amiya (Guard)` → (`Amiya`, `Guard`).
pub fn split_bracket(s: &str) -> (String, Option<String>) {
    match (s.find('('), s.rfind(')')) {
        (Some(open), Some(close)) if close > open => {
            let key = format!("{} {}", s[..open].trim(), s[close + 1..].trim())
                .trim()
                .to_owned();
            let q = s[open + 1..close].trim().to_owned();
            (key, (!q.is_empty()).then_some(q))
        }
        _ => (s.trim().to_owned(), None),
    }
}

fn rule_for(sheet: &str) -> Option<SheetRule> {
    let lower = sheet.trim().to_lowercase();
    SHEETS.iter().copied().find(|r| {
        r.names.iter().any(|name| {
            if r.prefix {
                lower.starts_with(name)
            } else {
                lower == *name
            }
        })
    })
}

/// Which sheets the workbook has, and which of the ones the site reads it lacks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SheetCheck {
    /// Every sheet of the workbook, in its order.
    pub found: Vec<String>,
    /// The sheets the site reads (the glossary's and «Трекер сюжетов») that are not there,
    /// as the team writes them: renamed or deleted, so their rows are not read.
    pub missing: Vec<String>,
}

/// [`SheetCheck`] over the sheets' names.
pub fn check_names(found: Vec<String>) -> SheetCheck {
    let mut missing: Vec<String> = SHEETS
        .iter()
        .filter(|r| !r.optional && !found.iter().any(|f| rule_for(f) == Some(**r)))
        .map(|r| r.title.to_owned())
        .collect();
    if !found
        .iter()
        .any(|f| f.trim().to_lowercase() == TITLES_SHEET)
    {
        missing.push("Трекер сюжетов".to_owned());
    }
    SheetCheck { found, missing }
}

/// [`SheetCheck`] of the xlsx bytes.
pub fn check_sheets(xlsx: &[u8]) -> anyhow::Result<SheetCheck> {
    let book: Xlsx<_> = Xlsx::new(Cursor::new(xlsx))?;
    Ok(check_names(
        book.sheet_names()
            .into_iter()
            .map(|s| s.trim().to_owned())
            .collect(),
    ))
}

/// Every English key of a cell with the Russian each one gets.
fn pairs(en: &str, ru: &str, split_commas: bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in en.split(" / ") {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if split_commas && part.contains(", ") {
            let ens: Vec<&str> = part.split(", ").map(str::trim).collect();
            let rus: Vec<&str> = ru.split(", ").map(str::trim).collect();
            if ens.len() == rus.len() {
                out.extend(
                    ens.iter()
                        .zip(&rus)
                        .map(|(e, r)| ((*e).to_owned(), (*r).to_owned())),
                );
            } else {
                out.extend(ens.iter().map(|e| ((*e).to_owned(), ru.to_owned())));
            }
        } else {
            out.push((part.to_owned(), ru.to_owned()));
        }
    }
    out
}

/// A story group's Russian name from the sheet «Трекер сюжетов».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryTitle {
    /// The group's name as the game writes it: «Evil Time Part 1».
    pub en: String,
    pub ru: String,
    /// 1-based row in the sheet.
    pub row: u32,
}

/// The sheet with the story groups' Russian names.
const TITLES_SHEET: &str = "трекер сюжетов";

/// `Episode 9: Stormwatch` → `Stormwatch`; `Эпизод 9: Штормовой дозор` → `Штормовой дозор`;
/// a name without such a head stays whole («Ideal City: Endless Carnival»).
fn without_episode(s: &str) -> &str {
    let Some((head, rest)) = s.split_once(':') else {
        return s;
    };
    let head = head.trim();
    let numbered = |word: &str| {
        head.strip_prefix(word)
            .is_some_and(|n| !n.trim().is_empty() && n.trim().chars().all(|c| c.is_ascii_digit()))
    };
    if head == "Prologue" || head == "Пролог" || numbered("Episode ") || numbered("Эпизод ")
    {
        rest.trim()
    } else {
        s
    }
}

/// The groups' Russian names from «Трекер сюжетов»: a row with the English in A and the
/// Russian in B (a row without B — an event the team has not named — is skipped). Of two
/// Russian variants written «А | Б», the first. No such sheet — none.
pub fn story_titles(xlsx: &[u8]) -> anyhow::Result<Vec<StoryTitle>> {
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(xlsx))?;
    let Some(sheet) = book
        .sheet_names()
        .into_iter()
        .find(|s| s.trim().to_lowercase() == TITLES_SHEET)
    else {
        return Ok(Vec::new());
    };
    let range = book.worksheet_range(&sheet)?;
    let first_row = range.start().map_or(0, |(r, _)| r);
    let mut out: Vec<StoryTitle> = Vec::new();
    for (i, row) in range.rows().enumerate() {
        let (en, ru) = (cell(row, 0), cell(row, 1));
        let ru = ru.split(" | ").next().unwrap_or_default().trim().to_owned();
        if en.is_empty() || ru.is_empty() {
            continue;
        }
        let en = without_episode(&en).to_owned();
        let ru = without_episode(&ru).to_owned();
        if en.is_empty() || ru.is_empty() || out.iter().any(|t| t.en == en) {
            continue;
        }
        out.push(StoryTitle {
            en,
            ru,
            row: first_row + u32::try_from(i).unwrap_or(0) + 1,
        });
    }
    Ok(out)
}

/// The workbook is not the glossary the site knows.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    /// None of the sheets has a known name; the names found.
    #[error("no known sheet; found: {0}")]
    NoSheets(String),
    /// The known sheets have rows but no terms: the English and Russian columns moved.
    #[error("no terms on the sheets: {0}")]
    NoTerms(String),
}

/// Read every term from the xlsx bytes.
pub fn parse(xlsx: &[u8]) -> anyhow::Result<Vec<Term>> {
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(xlsx))?;
    let mut out = Vec::new();
    let mut known: Vec<String> = Vec::new();
    let mut rows_seen = 0usize;
    for sheet in book.sheet_names() {
        let Some(rule) = rule_for(&sheet) else {
            continue;
        };
        known.push(sheet.trim().to_owned());
        let range = book.worksheet_range(&sheet)?;
        rows_seen += range.rows().count().saturating_sub(1);
        let first_row = range.start().map_or(0, |(r, _)| r);
        for (i, row) in range.rows().enumerate().skip(1) {
            let en = cell(row, 0);
            let ru = cell(row, 1);
            if en.is_empty() || ru.is_empty() {
                continue;
            }
            let row_no = first_row + u32::try_from(i).unwrap_or(0) + 1;
            let plural = opt(row, rule.plural);
            let base = Term {
                sheet: sheet.trim().to_owned(),
                row: row_no,
                en: en.clone(),
                ru_plural: plural,
                note: opt(row, rule.note),
                synonyms: if rule.from_sova {
                    opt(row, Some(3))
                } else {
                    None
                },
                comment: opt(row, rule.comment),
                cn: opt(row, rule.cn),
                case_sensitive: rule.case_sensitive,
                from_sova: rule.from_sova,
                ..Term::default()
            };
            for (key, ru) in pairs(&en, &ru, rule.from_sova) {
                let (key, qualifier) = split_bracket(&key);
                if key.chars().count() < 2 {
                    continue;
                }
                out.push(Term {
                    key,
                    qualifier,
                    ru,
                    ..base.clone()
                });
            }
            // The characters sheet carries a real name beside some call signs.
            if rule.real_names {
                let (real_en, real_ru) = (cell(row, 2), cell(row, 3));
                if !real_en.is_empty() && !real_ru.is_empty() {
                    let (key, qualifier) = split_bracket(&real_en);
                    if key.chars().count() >= 2 {
                        out.push(Term {
                            en: real_en.clone(),
                            key,
                            qualifier,
                            ru: real_ru,
                            ..base.clone()
                        });
                    }
                }
            }
        }
    }
    if known.is_empty() {
        return Err(ParseError::NoSheets(book.sheet_names().join(", ")).into());
    }
    if out.is_empty() && rows_seen > 0 {
        return Err(ParseError::NoTerms(known.join(", ")).into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brackets_become_qualifiers() {
        assert_eq!(
            split_bracket("Amiya (Guard)"),
            ("Amiya".to_owned(), Some("Guard".to_owned()))
        );
        assert_eq!(split_bracket("Arts "), ("Arts".to_owned(), None));
    }

    #[test]
    fn slash_variants_and_sova_commas() {
        assert_eq!(
            pairs("Elfins / Spirits", "Эльфины", false),
            vec![
                ("Elfins".into(), "Эльфины".into()),
                ("Spirits".into(), "Эльфины".into())
            ]
        );
        assert_eq!(
            pairs(
                "Lungmen Guard Department, LGD",
                "Департамент Охраны Лунмэня, Д. О. Л.",
                true
            ),
            vec![
                (
                    "Lungmen Guard Department".into(),
                    "Департамент Охраны Лунмэня".into()
                ),
                ("LGD".into(), "Д. О. Л.".into())
            ]
        );
        assert_eq!(
            pairs("A, B", "Один", true),
            vec![("A".into(), "Один".into()), ("B".into(), "Один".into())]
        );
        // Commas split only on Sova's sheet.
        assert_eq!(pairs("Rhodes Island, Inc.", "Родос", false).len(), 1);
    }

    #[test]
    fn a_chapter_is_named_without_its_episode() {
        assert_eq!(without_episode("Episode 9: Stormwatch"), "Stormwatch");
        assert_eq!(
            without_episode("Prologue: Evil Time Part 1"),
            "Evil Time Part 1"
        );
        assert_eq!(
            without_episode("Эпизод 14: Маяк милосердия"),
            "Маяк милосердия"
        );
        assert_eq!(
            without_episode("Пролог: Смутные времена (Часть 1)"),
            "Смутные времена (Часть 1)"
        );
        assert_eq!(
            without_episode("Ideal City: Endless Carnival"),
            "Ideal City: Endless Carnival"
        );
        assert_eq!(without_episode("Episode X: Y"), "Episode X: Y");
        assert_eq!(without_episode("Babel"), "Babel");
    }

    #[test]
    fn sheets_are_found_by_name_and_prefix() {
        assert!(rule_for("Игровые персонажи").is_some());
        assert!(rule_for("Украдено у Совы, посмотреть, чт").is_some_and(|r| r.from_sova));
        assert!(rule_for("Трекер сюжетов").is_none());
        assert!(rule_for("ТыВы").is_none());
        assert!(rule_for("Различные термины").is_some_and(|r| !r.case_sensitive));
        assert!(rule_for("Термины и прочее").is_some_and(|r| !r.case_sensitive));
        assert!(rule_for("Имена (NPC) и прочее").is_some_and(|r| r.case_sensitive));
    }

    #[test]
    fn a_renamed_sheet_is_missing() {
        let names = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let all = names(&[
            "Трекер сюжетов",
            "Игровые персонажи",
            "Расы и не только",
            "Имена (NPC) и прочее",
            "Термины и прочее",
            "Организации",
            "Страны, города и локации",
            "Классы и подклассы",
        ]);
        assert!(check_names(all.clone()).missing.is_empty());
        // The old name of the terms' sheet still reads; Sova's sheet may go.
        let mut old = all.clone();
        old[4] = "Различные термины".into();
        assert!(check_names(old).missing.is_empty());
        let mut renamed = all;
        renamed[3] = "Имена NPC".into();
        renamed[0] = "Трекер".into();
        let check = check_names(renamed);
        assert_eq!(
            check.missing,
            names(&["Имена (NPC) и прочее", "Трекер сюжетов"])
        );
        assert_eq!(check.found[3], "Имена NPC");
    }
}

#[cfg(test)]
mod real_file {
    #[test]
    #[ignore = "needs TRANSLATORS_GLOSSARY_XLSX"]
    fn parses_the_real_export() {
        let path = std::env::var("TRANSLATORS_GLOSSARY_XLSX").unwrap();
        let bytes = std::fs::read(path).unwrap();
        eprintln!("{:?}", super::check_sheets(&bytes).unwrap());
        for t in super::story_titles(&bytes).unwrap() {
            eprintln!("{} → {} (row {})", t.en, t.ru, t.row);
        }
        let terms = super::parse(&bytes).unwrap();
        let mut by_sheet = std::collections::BTreeMap::<&str, usize>::new();
        for t in &terms {
            *by_sheet.entry(t.sheet.as_str()).or_default() += 1;
        }
        eprintln!("{by_sheet:#?}");
        for t in terms
            .iter()
            .filter(|t| t.qualifier.is_some() || t.ru_plural.is_some())
            .take(8)
        {
            eprintln!("{t:?}");
        }
    }
}
