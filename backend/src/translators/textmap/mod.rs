//! Kolooo's textmap: one JSON list of every text of the game, each by its
//! address (`key`) with the English, the Chinese, the speaker and the game's
//! Russian (`translation`, empty where the pack has none). The import reads it
//! as the source of «в игре»; an admin uploads a new one on the Admin tab
//! (`upload.rs`). The file lives in `TRANSLATORS_TEXTMAP_DIR` as
//! `textmap.json` (the one before it as `textmap.prev.json`).
//!
//! Keys:
//! - `story:gamedata/story/<path>.json:block:<id>` — a line of a story; the id
//!   is the 0-based line of the script (the site's line is `id + 1`);
//!   `:choice:<id>:<n>` an option (the site's part `n + 1`), `:subtitle:<id>`,
//!   `:multiline:<id>`, `:note:<id>` (an interlude's picture name and such);
//!   `story:<path>.json:<n>` — an old numeric key, shown as it is;
//! - `story:speaker:<hash>` — a speaker's name;
//! - `<table>:<path…>` — a text of a table of the game data.

pub mod apply;
pub mod upload;

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The current file's name in the folder.
pub const CURRENT: &str = "textmap.json";
/// The file before the last upload.
pub const PREVIOUS: &str = "textmap.prev.json";

/// The folder of the uploaded textmap, when configured.
pub fn dir() -> Option<PathBuf> {
    std::env::var("TRANSLATORS_TEXTMAP_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
}

/// The current textmap file, when there is one.
pub fn current() -> Option<PathBuf> {
    dir().map(|d| d.join(CURRENT)).filter(|p| p.is_file())
}

/// One entry of the file.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Entry {
    pub key: String,
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub cn: String,
    #[serde(default)]
    pub speaker_en: String,
    #[serde(default)]
    pub speaker_cn: String,
    #[serde(default)]
    pub translation: String,
    #[serde(default)]
    pub kind: String,
}

impl Entry {
    /// The translation, `None` when empty.
    pub fn ru(&self) -> Option<&str> {
        Some(self.translation.as_str()).filter(|t| !t.trim().is_empty())
    }

    /// The speaker's English and Chinese names. Some entries have the two
    /// the other way round (the Chinese under `speaker_en`): put them back.
    pub fn speakers(&self) -> (&str, &str) {
        if has_han(&self.speaker_en) && !has_han(&self.speaker_cn) {
            (&self.speaker_cn, &self.speaker_en)
        } else {
            (&self.speaker_en, &self.speaker_cn)
        }
    }
}

fn has_han(s: &str) -> bool {
    s.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
}

/// A literal `\n` (a backslash and an n) is a line break (Kolooo, 03.12): the
/// file writes breaks as JSON `\n`, a few old ones came doubly escaped.
fn real_breaks(s: &mut String) -> bool {
    if s.contains("\\n") {
        *s = s.replace("\\r\\n", "\n").replace("\\n", "\n");
        true
    } else {
        false
    }
}

/// What a key names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Address<'a> {
    /// A story's text: the script's path under `gamedata/story` (no extension),
    /// its kind, the 1-based line of the script and the option number (1-based, 0 when none).
    Story {
        path: &'a str,
        kind: StoryKind,
        line: u32,
        part: i16,
    },
    /// An old numeric key of a story: its number, no line known.
    Numbered { path: &'a str, n: u32 },
    /// A speaker's name.
    Speaker,
    /// A text of a table: the table and the rest of the key.
    Table { table: &'a str, rest: &'a str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryKind {
    Block,
    Choice,
    Subtitle,
    Multiline,
    Note,
}

impl StoryKind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Choice => "choice",
            Self::Subtitle => "subtitle",
            Self::Multiline => "multiline",
            Self::Note => "note",
        }
    }

    /// The site's kind of line for a text of this kind (a block: by its speaker).
    pub fn line_kind(self, has_speaker: bool) -> &'static str {
        match self {
            Self::Choice => "option",
            Self::Subtitle => "subtitle",
            Self::Note => "sticker",
            Self::Block | Self::Multiline if has_speaker => "dialog",
            Self::Block | Self::Multiline => "narration",
        }
    }
}

const STORY_PREFIX: &str = "story:gamedata/story/";

/// Read a key. `None` for one the rules above do not know.
pub fn address(key: &str) -> Option<Address<'_>> {
    if key.starts_with("story:speaker:") {
        return Some(Address::Speaker);
    }
    if let Some(rest) = key.strip_prefix(STORY_PREFIX) {
        let (path, tail) = rest.split_once(".json:")?;
        let mut parts = tail.split(':');
        let first = parts.next()?;
        if let Ok(n) = first.parse::<u32>() {
            return parts
                .next()
                .is_none()
                .then_some(Address::Numbered { path, n });
        }
        let kind = match first {
            "block" => StoryKind::Block,
            "choice" => StoryKind::Choice,
            "subtitle" => StoryKind::Subtitle,
            "multiline" => StoryKind::Multiline,
            "note" => StoryKind::Note,
            _ => return None,
        };
        let id: u32 = parts.next()?.parse().ok()?;
        let part = if kind == StoryKind::Choice {
            let n: i16 = parts.next()?.parse().ok()?;
            n.checked_add(1)?
        } else {
            0
        };
        if parts.next().is_some() {
            return None;
        }
        return Some(Address::Story {
            path,
            kind,
            line: id.checked_add(1)?,
            part,
        });
    }
    if key.starts_with("story:") {
        return None;
    }
    let (table, rest) = key.split_once(':')?;
    Some(Address::Table { table, rest })
}

/// The kind of a key for the import's counts: `block`, `choice`, `subtitle`,
/// `multiline`, `note`, `numeric`, `speaker`, `info` (the library's story
/// names, `story_review_table:…:infoUnlockDatas:…`), `table` or `unknown`.
pub fn key_kind(key: &str) -> &'static str {
    match address(key) {
        Some(Address::Story { kind, .. }) => kind.word(),
        Some(Address::Numbered { .. }) => "numeric",
        Some(Address::Speaker) => "speaker",
        Some(Address::Table { .. }) if key.contains(":infoUnlockDatas:") => "info",
        Some(Address::Table { .. }) => "table",
        None => "unknown",
    }
}

/// The file read: its entries (line breaks made real) and how many had a literal `\n`.
pub struct Loaded {
    pub entries: Vec<Entry>,
    pub literal_breaks: usize,
}

/// Read the file. The whole of it is parsed at once (~250 MB, a few seconds).
pub fn load(path: &Path) -> anyhow::Result<Loaded> {
    let bytes = std::fs::read(path)
        .map_err(|e| anyhow::anyhow!("textmap {}: {e}", path.display()))?;
    // A BOM before the list, if an editor put one.
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    let mut entries: Vec<Entry> = serde_json::from_slice(body)
        .map_err(|e| anyhow::anyhow!("textmap {}: not a textmap: {e}", path.display()))?;
    drop(bytes);
    let mut literal_breaks = 0;
    for e in &mut entries {
        let a = real_breaks(&mut e.translation);
        let b = real_breaks(&mut e.en);
        let c = real_breaks(&mut e.cn);
        literal_breaks += usize::from(a || b || c);
    }
    Ok(Loaded {
        entries,
        literal_breaks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_read() {
        assert_eq!(
            address("story:gamedata/story/activities/a001/level_a001_01_beg.json:block:100"),
            Some(Address::Story {
                path: "activities/a001/level_a001_01_beg",
                kind: StoryKind::Block,
                line: 101,
                part: 0
            })
        );
        assert_eq!(
            address("story:gamedata/story/obt/main/level_main_08-14_end.json:choice:377:3"),
            Some(Address::Story {
                path: "obt/main/level_main_08-14_end",
                kind: StoryKind::Choice,
                line: 378,
                part: 4
            })
        );
        assert_eq!(
            address("story:gamedata/story/activities/act12d0/level_act12d0_st02.json:112"),
            Some(Address::Numbered {
                path: "activities/act12d0/level_act12d0_st02",
                n: 112
            })
        );
        assert_eq!(address("story:speaker:000797e4df1831ae"), Some(Address::Speaker));
        assert_eq!(
            address("character_table:char_002_amiya:description"),
            Some(Address::Table {
                table: "character_table",
                rest: "char_002_amiya:description"
            })
        );
        assert_eq!(address("story:gamedata/story/x.json:block:abc"), None);
        assert_eq!(
            key_kind("story_review_table:story_reviews:1stact:infoUnlockDatas:0:avgTag"),
            "info"
        );
        assert_eq!(key_kind("story:gamedata/story/x.json:note:5"), "note");
    }

    #[test]
    fn speakers_put_back() {
        let e = Entry {
            speaker_en: "苏茜".into(),
            speaker_cn: "Susie".into(),
            ..Entry::default()
        };
        assert_eq!(e.speakers(), ("Susie", "苏茜"));
        let e = Entry {
            speaker_en: "Susie".into(),
            speaker_cn: "苏茜".into(),
            ..Entry::default()
        };
        assert_eq!(e.speakers(), ("Susie", "苏茜"));
    }

    #[test]
    fn literal_breaks_become_real() {
        let mut s = "a\\nb".to_owned();
        assert!(real_breaks(&mut s));
        assert_eq!(s, "a\nb");
        let mut s = "a\nb".to_owned();
        assert!(!real_breaks(&mut s));
    }
}
