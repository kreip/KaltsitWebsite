//! The textmap laid over what the import built from the scripts and the old
//! pack: the game's Russian becomes the textmap's `translation` at each key,
//! the old pack's Russian is kept apart (`ru_old`, the «Старый пак» variant).
//!
//! - **The story**: a site line finds its entry by the script's path, line and
//!   option (`Address::Story`); an entry of a site story with no line there (an
//!   old numeric key) is added to the story as it is (a `note`, a picture's
//!   name, is not shown); a story the site's library lacks becomes a story of its own (`tm:<path>`, `/` as `:`), its lines
//!   straight from the textmap.
//! - **Every other text**: by its English (as the game looks it up); each game
//!   data place takes an entry of its record when the key names the record's
//!   id, else the next one with that English; the entries left over are places
//!   of their own («Интерфейс и прочее», named by the key). An English no text
//!   of the site has becomes a text of its own.
//!
//! The old pack's dictionaries are no longer the game's text: a story line or a
//! text the textmap does not have (a sticker, an option it lacks, a skill level's
//! line…) shows the old pack's Russian as «Старый пак» only, with no «в игре».
//! Without a textmap the import keeps the dictionaries as the game's text.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::Serialize;
use utoipa::ToSchema;

use super::{Address, Entry, StoryKind, key_kind};
use crate::translators::import::StoryLines;
use crate::translators::import::lines::{Line, Matcher};
use crate::translators::texts::gamedata::{OTHER, STORY};
use crate::translators::texts::{NAME_BY_CODE, SPEAKER, levels};
use crate::translators::texts::{TextPlace, TextRow, Texts};

/// The field of a place named by a textmap key alone (`object_id` the table, `note` the rest of the key).
pub const TM_FIELD: &str = "tm";
/// A site story's line for an old numeric key: past every line of a script.
const NUMBERED_LINE: u32 = 1_000_000;
const EXAMPLES: usize = 5;

/// How many entries of a kind of key there were, had a translation, and found their place.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct KindCount {
    pub entries: usize,
    pub with_ru: usize,
    /// Found a site line or a site text (by the address, or by the English).
    pub matched: usize,
    /// Shown as they are: lines added to a site story, a story of their own, a text of their own.
    pub added: usize,
}

/// An entry that found no site line or text, as an example.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TmExample {
    pub kind: String,
    pub key: String,
    pub en: String,
}

/// What the textmap gave, for the import's summary.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TextmapSummary {
    pub entries: usize,
    /// Entries whose `\n` was written as a backslash and an n (made real breaks).
    pub literal_breaks: usize,
    /// By kind of key: `block`, `choice`, `subtitle`, `multiline`, `note`, `numeric`, `speaker`, `info`, `table`.
    pub by_kind: HashMap<String, KindCount>,
    /// The site's story lines, and those with a textmap key; the others by kind (the scripts' stickers…).
    pub story_lines: usize,
    pub story_lines_with_key: usize,
    pub story_lines_without_key: HashMap<String, usize>,
    /// Lines added to site stories (notes, old numeric keys) by kind of key.
    pub story_lines_added: HashMap<String, usize>,
    /// Stories the library lacks, shown from the textmap: stories, their lines, groups.
    pub tm_only_stories: usize,
    pub tm_only_lines: usize,
    /// Story lines with a key (the site's, added and the textmap's own stories): the textmap's
    /// Russian and the old pack's — both, the same, different; only one of them; neither.
    pub story_same: usize,
    pub story_differ: usize,
    pub story_tm_only: usize,
    /// «Старый пак»: no translation in the textmap, the old pack's Russian shown as a variant.
    pub story_old_pack: usize,
    pub story_no_ru: usize,
    /// Texts outside the story (and the story's entries in the list of every text).
    pub texts_with_tm: usize,
    pub texts_without_tm: usize,
    pub texts_added: usize,
    pub texts_old_pack: usize,
    pub texts_no_ru: usize,
    /// Texts whose entries have different translations at different places.
    pub texts_differ: usize,
    pub places_with_key: usize,
    pub places_added: usize,
    /// Places of a dictionary file («Интерфейс и прочее» by file) replaced by the textmap's keys,
    /// or dropped as twins of a keyed place (the same string with other spacing).
    pub places_replaced: usize,
    /// Speakers' names with a translation in the textmap.
    pub speakers_with_ru: usize,
    /// Story lines and texts the textmap lacks whose old pack's Russian moved to «Старый пак».
    pub lines_old_only: usize,
    pub texts_old_only: usize,
    /// A skill level's dictionary entry (its numbers put in) is no place with a textmap: the
    /// game reads the description's template at every level.
    pub level_places_dropped: usize,
    /// Of their texts (and the codes'), gone from the list (no textmap entry has that English).
    pub level_texts_dropped: usize,
    /// An operator's name the old pack keyed by its code (`char_002_amiya=Амия`): the
    /// game reads names from the textmap, the code is no text (hidden like pictures' names).
    pub codes_dropped: usize,
    /// A skill's level entries written with the place of another level of the
    /// same English (`tm_twins`), not places of their own.
    pub level_twins: usize,
    /// `note` entries (the names of an interlude's pictures: `bg_black`, `cutin_char_18`): nothing
    /// to translate, so no line and no edit; the export leaves them as they are.
    pub hidden_notes: usize,
    /// Shared entries: one entry of the textmap many places show (a class, a subclass, a base
    /// skill, a speaker's name) — the entries, and the places that took one as their key.
    pub shared_keys: usize,
    pub shared_places: usize,
    /// Entries of a place's records with its English beside the one it took (a voice line's
    /// other voice set): written with that place's key (`tm_twins`), not places of their own.
    pub record_twins: usize,
    pub examples: Vec<TmExample>,
}

/// A story only the textmap has (not in the site's library).
#[derive(Debug, Clone)]
pub struct TmStory {
    pub story_id: String,
    pub path: String,
    pub group_id: String,
    pub group_en: String,
    pub group_ru: String,
    pub name: String,
    pub sort: i32,
    pub lines: Vec<Line>,
}

/// What the overlay adds to the import's output.
#[derive(Default)]
pub struct Applied {
    pub tm_only: Vec<TmStory>,
    pub summary: TextmapSummary,
}

struct Index {
    /// `(path, line, part)` → entry.
    story: HashMap<(String, u32, i16), usize>,
    /// A story's every entry (line-keyed and numbered), in the file's order.
    by_path: HashMap<String, Vec<usize>>,
    /// A choice's options by `(path, line)`, in the file's order.
    choices: HashMap<(String, u32), Vec<usize>>,
    /// Table and speaker entries by English.
    by_en: HashMap<String, Vec<usize>>,
    /// A speaker's English name → the textmap's Russian.
    speaker_ru: HashMap<String, String>,
    /// Every table entry's table and English with spaces collapsed (`spaced`).
    spaced: HashSet<(String, String)>,
}

/// A skill level's key with the level left out (`skill_table:skchr_x_2:levels:*:description`):
/// the levels of one skill with one English are one place.
fn level_group(key: &str) -> Option<String> {
    let rest = key.strip_prefix("skill_table:")?;
    let mut parts: Vec<&str> = rest.split(':').collect();
    let at = parts.iter().position(|p| *p == "levels")? + 1;
    if !parts.get(at)?.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    parts[at] = "*";
    Some(format!("skill_table:{}", parts.join(":")))
}

/// The English with every run of spaces and breaks one space, trimmed: a
/// table's string the dictionary holds with a trailing break or a double space.
fn spaced(en: &str) -> String {
    en.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn index(entries: &[Entry]) -> Index {
    let mut ix = Index {
        story: HashMap::new(),
        by_path: HashMap::new(),
        choices: HashMap::new(),
        by_en: HashMap::new(),
        speaker_ru: HashMap::new(),
        spaced: HashSet::new(),
    };
    for (i, e) in entries.iter().enumerate() {
        match super::address(&e.key) {
            Some(Address::Story {
                path,
                line,
                part,
                kind,
            }) => {
                if kind == StoryKind::Choice {
                    ix.choices
                        .entry((path.to_owned(), line))
                        .or_default()
                        .push(i);
                }
                ix.story.insert((path.to_owned(), line, part), i);
                ix.by_path.entry(path.to_owned()).or_default().push(i);
            }
            Some(Address::Numbered { path, .. }) => {
                ix.by_path.entry(path.to_owned()).or_default().push(i);
            }
            Some(Address::Speaker) => {
                if let Some(ru) = e.ru() {
                    ix.speaker_ru.insert(e.en.clone(), ru.to_owned());
                }
                ix.by_en.entry(e.en.clone()).or_default().push(i);
            }
            Some(Address::Table { table, .. }) => {
                ix.spaced.insert((table.to_owned(), spaced(&e.en)));
                ix.by_en.entry(e.en.clone()).or_default().push(i);
            }
            None => {}
        }
    }
    ix
}

/// The entry a place shares with others, when it is one: a speaker's name (the textmap's
/// `story:speaker:` entry of that name, at every scene the name speaks in), or the entry the
/// game data names (`TextPlace::tm_hint`: a class, a subclass, a base skill).
fn shared_entry(p: &TextPlace, cands: &[usize], entries: &[Entry]) -> Option<usize> {
    if p.field == SPEAKER {
        return cands
            .iter()
            .copied()
            .find(|&i| super::address(&entries[i].key) == Some(Address::Speaker));
    }
    let hint = p.tm_hint.as_deref()?;
    cands.iter().copied().find(|&i| entries[i].key == hint)
}

/// Whether a key is an entry of one of the records: one of its parts is the record's id
/// (`charword_table:charWords:char_103_angel_CN_021:voiceText` of `char_103_angel_CN_021`).
fn of_records(key: &str, records: &[String]) -> bool {
    key.split(':').any(|part| records.iter().any(|r| r == part))
}

/// A key with its record's id left out (`charword_table:charWords::voiceText`): the same
/// field of another record has the same; `None` when no part is one of the records.
fn record_field(key: &str, records: &[String]) -> Option<String> {
    let parts: Vec<&str> = key.split(':').collect();
    let at = parts.iter().position(|p| records.iter().any(|r| r == p))?;
    let mut rest = parts;
    rest[at] = "";
    Some(rest.join(":"))
}

/// A choice's option's entry: the one of its line with its English (spacing aside), else,
/// when the line has as many entries as the site has options, the one at its position.
fn option_entry(
    ix: &Index,
    entries: &[Entry],
    used: &[bool],
    path: &str,
    l: &Line,
    options: usize,
) -> Option<usize> {
    let list = ix.choices.get(&(path.to_owned(), l.line))?;
    let en = spaced(&l.en);
    if let Some(&i) = list
        .iter()
        .find(|&&i| !used[i] && spaced(&entries[i].en) == en)
    {
        return Some(i);
    }
    if list.len() != options {
        return None;
    }
    ix.story
        .get(&(path.to_owned(), l.line, l.part))
        .copied()
        .filter(|&i| !used[i])
}

/// The textmap's Russian over a line built from a script: the old pack's moves to `ru_old`.
fn lay_over(l: &mut Line, e: &Entry, speaker_ru: &HashMap<String, String>) {
    l.ru_old = l.ru_game.take();
    l.ru_game = e.ru().map(str::to_owned);
    l.ru_game_source = Some("textmap".to_owned());
    l.ru_game_match = None;
    // The dictionary's value beside the plugin's: the old pack's business, «Старый пак» shows it.
    l.ru_dict = None;
    l.tm_key = Some(e.key.clone());
    if !e.cn.trim().is_empty() {
        l.cn = Some(e.cn.clone());
    }
    let (_, speaker_cn) = e.speakers();
    if !speaker_cn.trim().is_empty() {
        l.speaker_cn = Some(speaker_cn.to_owned());
    }
    if let Some(ru) = speaker_ru.get(&l.speaker_en) {
        l.speaker_ru = Some(ru.clone());
    }
}

/// A line straight from an entry (an added one, or a story of the textmap's own).
fn entry_line(
    e: &Entry,
    matcher: &Matcher<'_>,
    speaker_ru: &HashMap<String, String>,
) -> Option<Line> {
    let (line, part, kind) = match super::address(&e.key)? {
        Address::Story {
            line, part, kind, ..
        } => (line, part, kind),
        Address::Numbered { n, .. } => (NUMBERED_LINE + n, 0, StoryKind::Block),
        _ => return None,
    };
    let (speaker_en, _) = e.speakers();
    let mut l = Line {
        line,
        part,
        kind: kind.line_kind(!speaker_en.trim().is_empty() && kind != StoryKind::Note),
        speaker_en: if kind == StoryKind::Note {
            String::new()
        } else {
            speaker_en.trim().to_owned()
        },
        en: e.en.clone(),
        ..Line::default()
    };
    // The old pack's Russian and the edit's key, as for a line of a script.
    matcher.apply(&mut l);
    lay_over(&mut l, e, speaker_ru);
    Some(l)
}

/// The group of a story the library lacks: Integrated Strategies, Reclamation Algorithm, April Fools, tutorials, or the rest.
fn group_of(path: &str) -> (&'static str, &'static str, &'static str) {
    let p = path.to_lowercase();
    if p.contains("/roguelike/") {
        (
            "tm:roguelike",
            "Integrated Strategies",
            "Интегрированные стратегии",
        )
    } else if p.contains("/sandboxperm/") {
        ("tm:sandbox", "Reclamation Algorithm", "Алгоритм рекламации")
    } else if p
        .split('/')
        .any(|s| s.starts_with("act") && s.ends_with("fun"))
    {
        ("tm:fun", "April Fools", "Первое апреля")
    } else if p.starts_with("obt/guide/") || p.starts_with("obt/tutorial/") {
        ("tm:tutorial", "Tutorials", "Обучение")
    } else {
        ("tm:other", "Other stories", "Прочие истории")
    }
}

/// A story's name from the game's story table (`story_review_table.json`): code, name, «before / after».
fn review_names(excel_dir: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(text) = std::fs::read_to_string(excel_dir.join("story_review_table.json")) else {
        return out;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return out;
    };
    let reviews = v
        .get("Story_reviews")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    for r in reviews {
        let datas = r
            .pointer("/value/InfoUnlockDatas")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        for d in datas {
            let s = |k: &str| {
                d.get(k)
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_owned()
            };
            let txt = s("StoryTxt");
            if txt.is_empty() {
                continue;
            }
            let name = [s("StoryCode"), s("StoryName")]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            let tag = s("AvgTag");
            let name = if tag.is_empty() {
                name
            } else {
                format!("{name} · {tag}")
            };
            if !name.is_empty() {
                out.insert(txt, name);
            }
        }
    }
    out
}

fn example(summary: &mut TextmapSummary, kind: &str, e: &Entry) {
    if summary.examples.iter().filter(|x| x.kind == kind).count() < EXAMPLES {
        summary.examples.push(TmExample {
            kind: kind.to_owned(),
            key: e.key.clone(),
            en: e.en.chars().take(120).collect(),
        });
    }
}

/// The most common translation (the first among equals) and how many different ones there are.
fn majority<'a>(all: impl Iterator<Item = Option<&'a str>>) -> (Option<String>, u32) {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for t in all.flatten() {
        match counts.iter_mut().find(|(x, _)| *x == t) {
            Some(c) => c.1 += 1,
            None => counts.push((t, 1)),
        }
    }
    let best = counts
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.1.cmp(&b.1.1).then(b.0.cmp(&a.0)))
        .map(|(_, (t, _))| (*t).to_owned());
    (best, u32::try_from(counts.len()).unwrap_or(u32::MAX))
}

/// Lay the textmap over the built stories and texts.
#[allow(clippy::too_many_lines)]
pub fn apply(
    entries: &[Entry],
    literal_breaks: usize,
    stories: &mut [StoryLines],
    story_txt: &HashMap<String, String>,
    texts: &mut Texts,
    matcher: &Matcher<'_>,
    excel_dir: &Path,
) -> Applied {
    let ix = index(entries);
    let mut s = TextmapSummary {
        entries: entries.len(),
        literal_breaks,
        speakers_with_ru: ix.speaker_ru.len(),
        ..TextmapSummary::default()
    };
    for e in entries {
        let c = s.by_kind.entry(key_kind(&e.key).to_owned()).or_default();
        c.entries += 1;
        c.with_ru += usize::from(e.ru().is_some());
    }
    let mut used = vec![false; entries.len()];

    // The site's stories.
    let mut site_paths: HashSet<&str> = HashSet::new();
    for (id, lines) in stories.iter_mut() {
        let Some(txt) = story_txt.get(id) else {
            continue;
        };
        site_paths.insert(txt.as_str());
        // A choice's options: the site's script may hold one the textmap lacks
        // («...» first), so an option takes the entry of its line with its English.
        let mut options: HashMap<u32, usize> = HashMap::new();
        for l in lines.iter().filter(|l| l.kind == "option") {
            *options.entry(l.line).or_default() += 1;
        }
        for l in lines.iter_mut() {
            s.story_lines += 1;
            let found = if l.kind == "option" {
                option_entry(&ix, entries, &used, txt, l, options[&l.line])
            } else {
                ix.story.get(&(txt.clone(), l.line, l.part)).copied()
            };
            match found {
                Some(i) => {
                    used[i] = true;
                    lay_over(l, &entries[i], &ix.speaker_ru);
                    s.story_lines_with_key += 1;
                    s.by_kind
                        .entry(key_kind(&entries[i].key).to_owned())
                        .or_default()
                        .matched += 1;
                }
                None => {
                    *s.story_lines_without_key
                        .entry(l.kind.to_owned())
                        .or_default() += 1
                }
            }
        }
        // The story's entries with no line of the script: shown as they are.
        let taken: HashSet<(u32, i16)> = lines.iter().map(|l| (l.line, l.part)).collect();
        let mut added = false;
        for &i in ix.by_path.get(txt).map(Vec::as_slice).unwrap_or_default() {
            if used[i] {
                continue;
            }
            used[i] = true;
            let e = &entries[i];
            let kind = key_kind(&e.key);
            if kind == "note" {
                s.hidden_notes += 1;
                continue;
            }
            match entry_line(e, matcher, &ix.speaker_ru) {
                Some(l) if !taken.contains(&(l.line, l.part)) => {
                    lines.push(l);
                    added = true;
                    *s.story_lines_added.entry(kind.to_owned()).or_default() += 1;
                    s.by_kind.entry(kind.to_owned()).or_default().added += 1;
                    example(&mut s, kind, e);
                }
                _ => example(&mut s, kind, e),
            }
        }
        if added {
            lines.sort_by_key(|l| (l.line, l.part));
        }
    }

    // The stories the library lacks.
    let names = review_names(excel_dir);
    let mut paths: Vec<&String> = ix
        .by_path
        .keys()
        .filter(|p| !site_paths.contains(p.as_str()))
        .collect();
    paths.sort();
    let mut tm_only = Vec::new();
    for (n, path) in paths.into_iter().enumerate() {
        let mut lines: Vec<Line> = Vec::new();
        let mut taken: HashSet<(u32, i16)> = HashSet::new();
        for &i in &ix.by_path[path] {
            used[i] = true;
            let e = &entries[i];
            let kind = key_kind(&e.key);
            if kind == "note" {
                s.hidden_notes += 1;
                continue;
            }
            if let Some(l) = entry_line(e, matcher, &ix.speaker_ru)
                && taken.insert((l.line, l.part))
            {
                lines.push(l);
                s.by_kind.entry(kind.to_owned()).or_default().added += 1;
            }
        }
        // Only pictures' names: no story to show.
        if lines.is_empty() {
            continue;
        }
        lines.sort_by_key(|l| (l.line, l.part));
        let (group_id, group_en, group_ru) = group_of(path);
        let file = path.rsplit('/').next().unwrap_or(path);
        s.tm_only_lines += lines.len();
        tm_only.push(TmStory {
            // No slash: the id stands in a path of the API (`/stories/{id}/lines`).
            story_id: format!("tm:{}", path.replace('/', ":")),
            path: path.clone(),
            group_id: group_id.to_owned(),
            group_en: group_en.to_owned(),
            group_ru: group_ru.to_owned(),
            name: names.get(path).cloned().unwrap_or_else(|| file.to_owned()),
            sort: i32::try_from(n).unwrap_or(i32::MAX),
            lines,
        });
    }
    s.tm_only_stories = tm_only.len();

    // Every story line with a key: the textmap's Russian against the old pack's.
    let mut story_ru: HashMap<&str, Vec<Option<&str>>> = HashMap::new();
    for l in stories
        .iter()
        .flat_map(|(_, ls)| ls.iter())
        .chain(tm_only.iter().flat_map(|st| st.lines.iter()))
        .filter(|l| l.tm_key.is_some())
    {
        match (l.ru_game.as_deref(), l.ru_old.as_deref()) {
            (Some(a), Some(b)) if a == b => s.story_same += 1,
            (Some(_), Some(_)) => s.story_differ += 1,
            (Some(_), None) => s.story_tm_only += 1,
            (None, Some(_)) => s.story_old_pack += 1,
            (None, None) => s.story_no_ru += 1,
        }
        story_ru
            .entry(l.edit_key.as_str())
            .or_default()
            .push(l.ru_game.as_deref());
    }

    // A skill level's dictionary entry (its numbers put in): the game reads
    // the description's template at every level, the card shows the levels
    // from its Russian. Its text goes too, unless the textmap has that English.
    // An operator's code the old pack translated (`char_002_amiya`): no text of the game either.
    let mut level_places: HashMap<String, u32> = HashMap::new();
    let mut codes = 0usize;
    for p in texts
        .places
        .iter()
        .filter(|p| p.field == levels::FIELD || p.field == NAME_BY_CODE)
    {
        *level_places.entry(p.edit_key.clone()).or_default() += 1;
        codes += usize::from(p.field == NAME_BY_CODE);
    }
    texts
        .places
        .retain(|p| p.field != levels::FIELD && p.field != NAME_BY_CODE);
    s.level_places_dropped = level_places.values().map(|&n| n as usize).sum::<usize>() - codes;
    s.codes_dropped = codes;
    let placed: HashSet<&str> = texts.places.iter().map(|p| p.edit_key.as_str()).collect();
    let gone: HashSet<String> = level_places
        .keys()
        .filter(|k| !placed.contains(k.as_str()))
        .cloned()
        .collect();
    let rows_before = texts.rows.len();
    texts.rows.retain(|r| {
        !gone.contains(&r.edit_key)
            || ix.by_en.contains_key(&r.edit_key)
            || story_ru.contains_key(r.edit_key.as_str())
    });
    s.level_texts_dropped = rows_before - texts.rows.len();
    for r in &mut texts.rows {
        if let Some(n) = level_places.get(&r.edit_key) {
            r.places = r.places.saturating_sub(*n);
        }
    }
    let mut twins: Vec<(String, String)> = Vec::new();
    // The places of each shared entry (`shared_entry`).
    let mut shared: HashMap<String, usize> = HashMap::new();

    // The list of every text.
    let mut places_of: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, p) in texts.places.iter().enumerate() {
        places_of.entry(p.edit_key.clone()).or_default().push(i);
    }
    let mut drop_place = vec![false; texts.places.len()];
    let mut new_places: Vec<TextPlace> = Vec::new();
    let mut tm_ord: HashMap<String, i32> = HashMap::new();
    let mut tm_place = |row: &TextRow, e: &Entry, new_places: &mut Vec<TextPlace>| {
        let Some(Address::Table { table, rest }) = super::address(&e.key) else {
            return;
        };
        let ord = tm_ord.entry(table.to_owned()).or_insert(0);
        new_places.push(TextPlace {
            edit_key: row.edit_key.clone(),
            section: OTHER,
            object_id: table.to_owned(),
            object_en: table.to_owned(),
            field: TM_FIELD.to_owned(),
            idx: 0,
            note: rest.to_owned(),
            ord: *ord,
            of_key: None,
            cn: Some(e.cn.clone()).filter(|c| !c.trim().is_empty()),
            tm_key: Some(e.key.clone()),
            ru: e.ru().map(str::to_owned),
            tm_hint: None,
            records: Vec::new(),
        });
        *ord += 1;
    };
    for row in &mut texts.rows {
        let mut cands: Vec<usize> = ix.by_en.get(&row.en).cloned().unwrap_or_default();
        if row.edit_key != row.en {
            cands.extend(ix.by_en.get(&row.edit_key).cloned().unwrap_or_default());
        }
        cands.retain(|&i| !used[i]);
        let story = story_ru.get(row.edit_key.as_str());
        if cands.is_empty() && story.is_none() {
            s.texts_without_tm += 1;
            // A table's string the textmap holds with other spacing (`'Claimed\n'`):
            // the entry is another text's place already, this one is its twin.
            let en = spaced(&row.en);
            for &pi in places_of
                .get(&row.edit_key)
                .map(Vec::as_slice)
                .unwrap_or_default()
            {
                let p = &texts.places[pi];
                if p.section == OTHER
                    && p.field == "text"
                    && ix.spaced.contains(&(p.object_id.clone(), en.clone()))
                {
                    drop_place[pi] = true;
                    row.places = row.places.saturating_sub(1);
                    s.places_replaced += 1;
                }
            }
            continue;
        }
        let (ru, variants) = majority(
            cands
                .iter()
                .map(|&i| entries[i].ru())
                .chain(story.into_iter().flatten().copied()),
        );
        row.ru_old = row.ru.take();
        row.ru = ru;
        row.tm_entries = u32::try_from(cands.len() + story.map_or(0, Vec::len)).unwrap_or(u32::MAX);
        row.tm_variants = variants;
        s.texts_with_tm += 1;
        s.texts_differ += usize::from(variants > 1);
        match (&row.ru, &row.ru_old) {
            (None, Some(_)) => s.texts_old_pack += 1,
            (None, None) => s.texts_no_ru += 1,
            _ => {}
        }
        for &i in &cands {
            s.by_kind
                .entry(key_kind(&entries[i].key).to_owned())
                .or_default()
                .matched += 1;
        }
        // Each game data place: the entry of its record, else the next one; a shared
        // entry (`shared_entry`) only for the places that name it.
        let named: HashSet<usize> = places_of
            .get(&row.edit_key)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .filter_map(|&pi| shared_entry(&texts.places[pi], &cands, entries))
            .collect();
        let mut left: Vec<usize> = cands
            .iter()
            .copied()
            .filter(|i| !named.contains(i))
            .collect();
        // The entries of the records an operator's card names (`TextPlace::records`): only
        // those places take them.
        let owned: HashSet<usize> = places_of
            .get(&row.edit_key)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|&pi| &texts.places[pi].records)
            .filter(|r| !r.is_empty())
            .flat_map(|r| {
                left.iter()
                    .copied()
                    .filter(|&i| of_records(&entries[i].key, r))
                    .collect::<Vec<_>>()
            })
            .collect();
        // The entries given to a place of this text (a record several operators share: theirs too).
        let mut given: Vec<usize> = Vec::new();
        // A skill's levels with this English: the first one's place stands for the others.
        let mut groups: HashMap<String, String> = HashMap::new();
        let mut places = 0i64;
        for &pi in places_of
            .get(&row.edit_key)
            .map(Vec::as_slice)
            .unwrap_or_default()
        {
            let p = &mut texts.places[pi];
            // One entry many places show: every place of it is that one entry.
            if let Some(i) = shared_entry(p, &cands, entries) {
                let e = &entries[i];
                p.tm_key = Some(e.key.clone());
                p.ru = e.ru().map(str::to_owned);
                if p.cn.is_none() && !e.cn.trim().is_empty() {
                    p.cn = Some(e.cn.clone());
                }
                let n = shared.entry(e.key.clone()).or_default();
                *n += 1;
                // The text's places count its edit's places: the entry's are one.
                if *n > 1 {
                    places -= 1;
                }
                s.places_with_key += 1;
                continue;
            }
            if p.section == STORY {
                continue;
            }
            if p.section == OTHER && p.field == "text" {
                if !cands.is_empty() {
                    drop_place[pi] = true;
                    places -= 1;
                    s.places_replaced += 1;
                }
                continue;
            }
            // A card of an operator: an entry of its records only (a free one, else one another
            // place of a shared record has); elsewhere the entry of its record, else the next free one.
            let exact = !p.records.is_empty();
            let own: Vec<String> = if exact {
                p.records.clone()
            } else {
                vec![p.object_id.clone()]
            };
            let free = left.iter().position(|&i| of_records(&entries[i].key, &own));
            let pick = if exact {
                free.map(|k| left.remove(k)).or_else(|| {
                    given
                        .iter()
                        .copied()
                        .find(|&i| of_records(&entries[i].key, &own))
                })
            } else {
                free.or_else(|| left.iter().position(|i| !owned.contains(i)))
                    .map(|k| left.remove(k))
            };
            if let Some(i) = pick {
                let e = &entries[i];
                let n = shared.entry(e.key.clone()).or_default();
                *n += 1;
                if *n > 1 {
                    places -= 1;
                } else {
                    given.push(i);
                    if let Some(g) = level_group(&e.key) {
                        groups.entry(g).or_insert_with(|| e.key.clone());
                    }
                    // The same field of the place's other records (a voice line's other voice
                    // set) with this English: written with this place.
                    if exact {
                        let field = record_field(&e.key, &own);
                        left.retain(|&j| {
                            if record_field(&entries[j].key, &own) != field {
                                return true;
                            }
                            twins.push((e.key.clone(), entries[j].key.clone()));
                            if level_group(&entries[j].key).is_some() {
                                s.level_twins += 1;
                            } else {
                                s.record_twins += 1;
                            }
                            false
                        });
                    }
                }
                p.tm_key = Some(e.key.clone());
                p.ru = e.ru().map(str::to_owned);
                if p.cn.is_none() && !e.cn.trim().is_empty() {
                    p.cn = Some(e.cn.clone());
                }
                s.places_with_key += 1;
            }
        }
        // The rest: places of their own, by the key (a speaker's name is at its scenes already).
        for i in left {
            if matches!(super::address(&entries[i].key), Some(Address::Table { .. })) {
                let key = &entries[i].key;
                if let Some(g) = level_group(key) {
                    if let Some(owner) = groups.get(&g) {
                        twins.push((owner.clone(), key.clone()));
                        s.level_twins += 1;
                        continue;
                    }
                    groups.insert(g, key.clone());
                }
                tm_place(row, &entries[i], &mut new_places);
                places += 1;
                s.places_added += 1;
                if row.sections.is_empty() {
                    row.sections.push(OTHER);
                }
            }
        }
        row.places = u32::try_from((i64::from(row.places) + places).max(0)).unwrap_or(0);
        for &i in &cands {
            used[i] = true;
        }
    }
    // An English no text of the site has: a text of its own.
    let mut fresh: Vec<(String, Vec<usize>)> = Vec::new();
    let mut fresh_at: HashMap<&str, usize> = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        if used[i] || !matches!(super::address(&e.key), Some(Address::Table { .. })) {
            continue;
        }
        match fresh_at.get(e.en.as_str()) {
            Some(&k) => fresh[k].1.push(i),
            None => {
                fresh_at.insert(e.en.as_str(), fresh.len());
                fresh.push((e.en.clone(), vec![i]));
            }
        }
    }
    for (en, list) in fresh {
        let (ru, variants) = majority(list.iter().map(|&i| entries[i].ru()));
        let mut row = TextRow {
            edit_key: en.clone(),
            en,
            ru,
            file: None,
            plugin_role: None,
            ru_plugin: None,
            sections: vec![OTHER],
            places: u32::try_from(list.len()).unwrap_or(u32::MAX),
            ru_old: None,
            tm_entries: u32::try_from(list.len()).unwrap_or(u32::MAX),
            tm_variants: variants,
        };
        let mut groups: HashMap<String, String> = HashMap::new();
        let mut places = 0u32;
        for &i in &list {
            let e = &entries[i];
            let kind = key_kind(&e.key);
            s.by_kind.entry(kind.to_owned()).or_default().added += 1;
            if let Some(g) = level_group(&e.key) {
                if let Some(owner) = groups.get(&g) {
                    twins.push((owner.clone(), e.key.clone()));
                    s.level_twins += 1;
                    continue;
                }
                groups.insert(g, e.key.clone());
            }
            example(&mut s, kind, e);
            tm_place(&row, e, &mut new_places);
            s.places_added += 1;
            places += 1;
        }
        row.places = places;
        s.texts_added += 1;
        s.texts_differ += usize::from(variants > 1);
        if row.ru.is_none() {
            s.texts_no_ru += 1;
        }
        texts.rows.push(row);
    }
    // What the textmap lacks: the dictionaries' Russian is the old pack's, not the game's.
    for l in stories
        .iter_mut()
        .flat_map(|(_, ls)| ls.iter_mut())
        .filter(|l| l.tm_key.is_none())
    {
        if l.ru_game.is_some() {
            l.ru_old = l.ru_game.take();
            s.lines_old_only += 1;
        }
        l.ru_game_source = None;
        l.ru_game_match = None;
        l.ru_dict = None;
    }
    for row in texts.rows.iter_mut().filter(|r| r.tm_entries == 0) {
        if row.ru.is_some() {
            row.ru_old = row.ru.take();
            s.texts_old_only += 1;
        }
    }
    s.shared_keys = shared.values().filter(|&&n| n > 1).count();
    s.shared_places = shared.values().filter(|&&n| n > 1).sum();
    let mut keep = drop_place.into_iter();
    texts.places.retain(|_| !keep.next().unwrap_or(false));
    texts.places.extend(new_places);
    texts.twins = twins;
    Applied {
        tm_only,
        summary: s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majority_picks_the_most_common() {
        let (ru, n) = majority([Some("Ась?"), Some("Что?"), Some("Что?"), None].into_iter());
        assert_eq!(ru.as_deref(), Some("Что?"));
        assert_eq!(n, 2);
        let (ru, n) = majority([None, None].into_iter());
        assert_eq!(ru, None);
        assert_eq!(n, 0);
        let (ru, _) = majority([Some("А"), Some("Б")].into_iter());
        assert_eq!(ru.as_deref(), Some("А"));
    }

    #[test]
    fn a_levels_group() {
        assert_eq!(
            level_group("skill_table:skchr_blkngt_2:levels:7:description").as_deref(),
            Some("skill_table:skchr_blkngt_2:levels:*:description")
        );
        assert_eq!(
            level_group("skill_table:skchr_blkngt_2:levels:x:name"),
            None
        );
        assert_eq!(level_group("character_table:char_002_amiya:name"), None);
    }

    #[test]
    fn a_shared_entry_is_the_one_the_place_names() {
        let entry = |key: &str| Entry {
            key: key.to_owned(),
            en: "Caster".to_owned(),
            ..Entry::default()
        };
        let entries = vec![
            entry("enemy_handbook_table:enemyData:enemy_1011_wizard:name"),
            entry("string_map:CHARACTER_PROFESSION_CASTER"),
            entry("story:speaker:6e66568583d15b8f"),
        ];
        let cands = [0, 1, 2];
        let place = |field: &str, hint: Option<&str>| TextPlace {
            edit_key: "Caster".to_owned(),
            section: "operators",
            object_id: "char_002_amiya".to_owned(),
            object_en: "Amiya".to_owned(),
            field: field.to_owned(),
            idx: 0,
            note: String::new(),
            ord: 0,
            of_key: None,
            cn: None,
            tm_key: None,
            ru: None,
            tm_hint: hint.map(str::to_owned),
            records: Vec::new(),
        };
        let class = place("class", Some("string_map:CHARACTER_PROFESSION_CASTER"));
        assert_eq!(shared_entry(&class, &cands, &entries), Some(1));
        // The game data names an entry the textmap lacks: no shared one.
        let other = place("class", Some("string_map:CHARACTER_PROFESSION_TOKEN"));
        assert_eq!(shared_entry(&other, &cands, &entries), None);
        assert_eq!(shared_entry(&place("name", None), &cands, &entries), None);
        // A speaker's name: the speaker's entry.
        assert_eq!(
            shared_entry(&place(SPEAKER, None), &cands, &entries),
            Some(2)
        );
    }

    #[test]
    fn an_entry_of_the_place_s_records() {
        let angel = ["char_103_angel_CN_021".to_owned()];
        assert!(of_records(
            "charword_table:charWords:char_103_angel_CN_021:voiceText",
            &angel
        ));
        assert!(!of_records(
            "charword_table:charWords:char_241_panda_CN_TOPOLECT_CN_023:voiceText",
            &angel
        ));
        let sets = [
            "char_103_angel_CN_021".to_owned(),
            "char_103_angel_ITA_CN_021".to_owned(),
        ];
        assert_eq!(
            record_field(
                "charword_table:charWords:char_103_angel_ITA_CN_021:voiceText",
                &sets
            ),
            record_field(
                "charword_table:charWords:char_103_angel_CN_021:voiceText",
                &sets
            )
        );
        assert_ne!(
            record_field(
                "character_table:char_1:potentialRanks:0:description",
                &["char_1".to_owned()]
            ),
            record_field(
                "character_table:char_1:potentialRanks:3:description",
                &["char_1".to_owned()]
            )
        );
        // The operator's id alone is no voice line of theirs.
        assert!(!of_records(
            "charword_table:charWords:char_103_angel_CN_021:voiceText",
            &["char_103_angel".to_owned()]
        ));
        assert!(of_records(
            "skin_table:charSkins:char_017_huang@as#1:displaySkin:skinGroupName",
            &["char_017_huang@as#1".to_owned()]
        ));
        assert!(of_records(
            "skill_table:skchr_blkngt_2:levels:3:description",
            &["skchr_blkngt_2".to_owned()]
        ));
    }

    #[test]
    fn spacing_collapsed() {
        assert_eq!(spaced("Claimed\n"), "Claimed");
        assert_eq!(spaced(" Cleared  at\n\nnoon "), "Cleared at noon");
    }

    #[test]
    fn groups_of_stories() {
        assert_eq!(
            group_of("obt/Roguelike/RO1/level_rogue1_ending_1").0,
            "tm:roguelike"
        );
        assert_eq!(
            group_of("obt/sandboxperm/sandbox_1/sandbox_1_1").0,
            "tm:sandbox"
        );
        assert_eq!(
            group_of("activities/act4fun/level_act4fun_entry").0,
            "tm:fun"
        );
        assert_eq!(group_of("obt/tutorial/level/main_01-02").0, "tm:tutorial");
        assert_eq!(
            group_of("activities/act13mini/level_act13mini_st01").0,
            "tm:other"
        );
    }
}
