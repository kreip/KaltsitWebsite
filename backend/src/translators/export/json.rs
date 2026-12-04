//! The textmap's JSON with some entries' `translation` replaced and every
//! other byte as it was: the order of the entries, their fields, the spacing,
//! the escapes, a BOM. The file is walked once to find each entry's `key` and
//! the bytes of its `translation`; only those bytes change, written as JSON
//! writes a string (`\n` for a line break, `\"`, `\\`, `\u00XX` for other
//! control characters, the rest as UTF-8 — the way the textmap writes them).

use std::collections::HashMap;
use std::ops::Range;

/// One entry of the file: its key and where its `translation` value stands.
#[derive(Debug, Clone)]
pub struct Spot {
    pub key: String,
    pub translation: Option<Range<usize>>,
}

struct Scan<'a> {
    b: &'a [u8],
    i: usize,
}

impl Scan<'_> {
    fn err(&self, what: &str) -> anyhow::Error {
        anyhow::anyhow!("textmap: {what} at byte {}", self.i)
    }

    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn expect(&mut self, c: u8) -> anyhow::Result<()> {
        self.ws();
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(self.err(&format!("expected '{}'", c as char)))
        }
    }

    /// A string, quotes included.
    fn string(&mut self) -> anyhow::Result<Range<usize>> {
        self.ws();
        let start = self.i;
        if self.peek() != Some(b'"') {
            return Err(self.err("expected a string"));
        }
        self.i += 1;
        while let Some(c) = self.peek() {
            match c {
                b'\\' => self.i += 2,
                b'"' => {
                    self.i += 1;
                    return Ok(start..self.i);
                }
                _ => self.i += 1,
            }
        }
        Err(self.err("unterminated string"))
    }

    /// Any value, as it is written.
    fn value(&mut self) -> anyhow::Result<Range<usize>> {
        self.ws();
        let start = self.i;
        match self.peek() {
            Some(b'"') => self.string(),
            Some(b'{' | b'[') => {
                let mut depth = 0usize;
                while let Some(c) = self.peek() {
                    match c {
                        b'"' => {
                            self.string()?;
                            continue;
                        }
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                self.i += 1;
                                return Ok(start..self.i);
                            }
                        }
                        _ => {}
                    }
                    self.i += 1;
                }
                Err(self.err("unterminated value"))
            }
            Some(_) => {
                while let Some(c) = self.peek() {
                    if matches!(c, b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n') {
                        break;
                    }
                    self.i += 1;
                }
                if self.i == start {
                    Err(self.err("expected a value"))
                } else {
                    Ok(start..self.i)
                }
            }
            None => Err(self.err("unexpected end")),
        }
    }
}

/// Every entry of the file in order, with its key and the place of its translation.
pub fn spots(b: &[u8]) -> anyhow::Result<Vec<Spot>> {
    let mut s = Scan { b, i: 0 };
    if b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        s.i = 3;
    }
    s.expect(b'[')?;
    let mut out = Vec::new();
    s.ws();
    if s.peek() == Some(b']') {
        return Ok(out);
    }
    loop {
        s.expect(b'{')?;
        let mut key: Option<String> = None;
        let mut translation = None;
        s.ws();
        if s.peek() == Some(b'}') {
            s.i += 1;
        } else {
            loop {
                let name = s.string()?;
                s.expect(b':')?;
                let value = s.value()?;
                match &b[name] {
                    br#""key""# => {
                        key = Some(
                            serde_json::from_slice(&b[value])
                                .map_err(|e| s.err(&format!("key: {e}")))?,
                        );
                    }
                    br#""translation""# => translation = Some(value),
                    _ => {}
                }
                s.ws();
                match s.peek() {
                    Some(b',') => s.i += 1,
                    Some(b'}') => {
                        s.i += 1;
                        break;
                    }
                    _ => return Err(s.err("expected ',' or '}'")),
                }
            }
        }
        out.push(Spot {
            key: key.ok_or_else(|| s.err("an entry without a key"))?,
            translation,
        });
        s.ws();
        match s.peek() {
            Some(b',') => s.i += 1,
            Some(b']') => {
                s.i += 1;
                break;
            }
            _ => return Err(s.err("expected ',' or ']'")),
        }
    }
    s.ws();
    if s.i != b.len() {
        return Err(s.err("text after the list"));
    }
    Ok(out)
}

/// A translation as the site reads it: a literal `\n` is a line break (`textmap::load`).
pub fn read_translation(raw: &[u8]) -> Option<String> {
    let s: Option<String> = serde_json::from_slice(raw).ok()?;
    s.map(|t| {
        if t.contains("\\n") {
            t.replace("\\r\\n", "\n").replace("\\n", "\n")
        } else {
            t
        }
    })
}

/// What happened to one of the asked entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Written: the translation before (empty when none).
    Changed(String),
    /// The file holds this text already.
    Same,
    /// The entry has no `translation` field.
    NoField,
}

/// The file with the asked entries' translations (key → text) put in. Keys the
/// file does not have are not in the outcome.
pub fn patch(
    src: &[u8],
    spots: &[Spot],
    texts: &HashMap<&str, &str>,
) -> anyhow::Result<(Vec<u8>, HashMap<String, Outcome>)> {
    let mut out = Vec::with_capacity(src.len() + 64 * 1024);
    let mut done = HashMap::new();
    let mut last = 0usize;
    for spot in spots {
        let Some(&text) = texts.get(spot.key.as_str()) else {
            continue;
        };
        let Some(range) = spot.translation.clone() else {
            done.insert(spot.key.clone(), Outcome::NoField);
            continue;
        };
        let before = read_translation(&src[range.clone()]).unwrap_or_default();
        if before == text {
            done.insert(spot.key.clone(), Outcome::Same);
            continue;
        }
        out.extend_from_slice(&src[last..range.start]);
        out.extend_from_slice(&serde_json::to_vec(text)?);
        last = range.end;
        done.insert(spot.key.clone(), Outcome::Changed(before));
    }
    out.extend_from_slice(&src[last..]);
    Ok((out, done))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "\u{feff}[\n{\"key\":\"a:1\",\"cn\":\"\",\"en\":\"Hi \\\"you\\\"\",\"translation\":\"Привет\",\"kind\":\"text\",\"x\":{\"y\":[1,\"]\"]}},\n{\"key\":\"story:b.json:block:2\",\"en\":\"One\\nTwo\",\"translation\":\"Раз\\\\nДва\",\"n\":null},\n{\"key\":\"c\",\"translation\":\"\"},\n{\"key\":\"d\"}\n]\n";

    #[test]
    fn spots_are_found() {
        let s = spots(FILE.as_bytes()).unwrap();
        let keys: Vec<&str> = s.iter().map(|x| x.key.as_str()).collect();
        assert_eq!(keys, ["a:1", "story:b.json:block:2", "c", "d"]);
        assert_eq!(
            &FILE.as_bytes()[s[0].translation.clone().unwrap()],
            "\"Привет\"".as_bytes()
        );
        assert!(s[3].translation.is_none());
    }

    #[test]
    fn nothing_asked_is_the_same_file() {
        let s = spots(FILE.as_bytes()).unwrap();
        let (out, done) = patch(FILE.as_bytes(), &s, &HashMap::new()).unwrap();
        assert_eq!(out, FILE.as_bytes());
        assert!(done.is_empty());
    }

    #[test]
    fn only_the_translation_changes() {
        let s = spots(FILE.as_bytes()).unwrap();
        let texts = HashMap::from([
            ("c", "Три\n\"кавычки\"\t\\"),
            // A literal \n in the file reads as a break: the same text, left as it is.
            ("story:b.json:block:2", "Раз\nДва"),
            ("d", "нет поля"),
            ("zzz", "нет ключа"),
        ]);
        let (out, done) = patch(FILE.as_bytes(), &s, &texts).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert_eq!(
            out,
            FILE.replace(
                "{\"key\":\"c\",\"translation\":\"\"}",
                "{\"key\":\"c\",\"translation\":\"Три\\n\\\"кавычки\\\"\\t\\\\\"}"
            )
        );
        assert_eq!(done["c"], Outcome::Changed(String::new()));
        assert_eq!(done["story:b.json:block:2"], Outcome::Same);
        assert_eq!(done["d"], Outcome::NoField);
        assert!(!done.contains_key("zzz"));
        // It reads back.
        let v: serde_json::Value =
            serde_json::from_str(out.trim_start_matches('\u{feff}')).unwrap();
        assert_eq!(v[2]["translation"], "Три\n\"кавычки\"\t\\");
    }

    #[test]
    fn broken_files_are_refused() {
        assert!(spots(b"[{\"key\":\"a\"").is_err());
        assert!(spots(b"{\"key\":\"a\"}").is_err());
        assert!(spots(b"[{\"en\":\"a\"}]").is_err());
        assert!(spots(b"[]").unwrap().is_empty());
    }
}
