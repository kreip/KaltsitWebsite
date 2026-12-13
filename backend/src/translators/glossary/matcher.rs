//! Finding glossary terms in an English line, and whether the Russian line
//! carries the glossary's form.
//!
//! Rules (translators/README.md, "XUnity dictionary and plugin format"):
//! names, classes and races match only as capitalised in the glossary, the
//! "various terms" sheet in any case; longer terms win over shorter ones; the
//! Russian is compared by word stem (one ending cut, stem at least 3 letters,
//! `ё` = `е`, quotes and `ООО` ignored), a multi-word term word by word in a
//! row, an indeclinable name by prefix.

use std::collections::HashMap;

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};

use super::parse::Term;

/// Endings cut from a Russian word, longest first.
const ENDINGS: &[&str] = &[
    "ами", "ями", "ого", "его", "ому", "ему", "ыми", "ими", "ой", "ей", "ом", "ем", "ам", "ям",
    "ах", "ях", "ов", "ев", "ий", "ый", "ая", "яя", "ое", "ее", "ую", "юю", "ых", "их", "ые", "ие",
    "ым", "им", "ы", "и", "а", "я", "у", "ю", "е", "о", "ь", "й",
];

fn words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .replace('ё', "е")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The byte spans of a text's words (runs of letters and digits), in order.
pub fn word_spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, text.len()));
    }
    out
}

/// The stem the kit compares by.
pub fn stem(word: &str) -> String {
    for e in ENDINGS {
        if let Some(base) = word.strip_suffix(e)
            && base.chars().count() >= 3
        {
            return base.to_owned();
        }
    }
    word.to_owned()
}

/// Suffixes of an adjective made of a name («Урсус» → «урсусский»), before its ending.
const ADJECTIVE: &[&str] = &["овск", "евск", "инск", "ск", "ов", "ев", "ин"];

/// Whether a word (lower case, `ё` = `е`) is `stem` with an ending — none,
/// one of the endings, or an adjective's suffix and ending («урсусский»).
/// Anything else is another word: «доберманн» is not «доберман».
pub fn stem_match(word: &str, stem: &str) -> bool {
    let Some(rest) = word.strip_prefix(stem) else {
        return false;
    };
    rest.is_empty()
        || ENDINGS.contains(&rest)
        || ADJECTIVE.iter().any(|a| {
            rest.strip_prefix(a)
                .is_some_and(|e| ENDINGS.contains(&e) || e == "ий" || e == "ый")
        })
}

/// Whether `text` holds `form`, word by word in a row: by stem, or as one of
/// the word's case forms (`paradigm`).
pub fn has_form(text: &str, form: &str) -> bool {
    let cleaned = form.replace(['"', '«', '»', '„', '“', '”'], " ");
    let forms: Vec<String> = words(&cleaned).into_iter().filter(|w| w != "ооо").collect();
    if forms.is_empty() {
        return false;
    }
    let stems: Vec<String> = forms.iter().map(|w| stem(w)).collect();
    let text_words = words(text);
    text_words.windows(forms.len()).any(|win| {
        win.iter()
            .zip(forms.iter().zip(&stems))
            .all(|(w, (f, s))| stem_match(w, s) || inflects(w, f))
    })
}

pub fn is_consonant(c: char) -> bool {
    "бвгджзклмнпрстфхцчшщ".contains(c)
}

/// The singular endings of a word by case — nominative, genitive, dative,
/// accusative, instrumental, prepositional — each with the endings accepted
/// for it, the usual one first.
pub type Cases = [&'static [&'static str]; 6];

const CASES_IA: Cases = [&["я"], &["и"], &["и"], &["ю"], &["ей", "ею"], &["и"]];
const CASES_YA: Cases = [&["я"], &["и"], &["е"], &["ю"], &["ей", "ею"], &["е"]];
const CASES_A: Cases = [&["а"], &["ы"], &["е"], &["у"], &["ой", "ою"], &["е"]];
/// After г к х: `и`, not `ы`.
const CASES_A_VELAR: Cases = [&["а"], &["и"], &["е"], &["у"], &["ой", "ою"], &["е"]];
/// After ж ш ч щ: `и`, and `ей` as well as `ой`.
const CASES_A_HUSHING: Cases = [
    &["а"],
    &["и"],
    &["е"],
    &["у"],
    &["ей", "ею", "ой", "ою"],
    &["е"],
];
/// A man's name or a noun in a consonant; the accusative as a person's (= genitive).
const CASES_CONSONANT: Cases = [&[""], &["а"], &["у"], &["а"], &["ом"], &["е"]];
const CASES_CONSONANT_HUSHING: Cases = [&[""], &["а"], &["у"], &["а"], &["ем", "ом"], &["е"]];
/// A noun in `-ние` / `-тие` (Воссоединение: Воссоединения, Воссоединению, Воссоединением, Воссоединении).
const CASES_IE: Cases = [&["ие"], &["ия"], &["ию"], &["ие"], &["ием"], &["ии"]];
const CASES_YI: Cases = [
    &["ый"],
    &["ого"],
    &["ому"],
    &["ого", "ый"],
    &["ым"],
    &["ом"],
];
const CASES_OE: Cases = [&["ое"], &["ого"], &["ому"], &["ое"], &["ым"], &["ом"]];
const CASES_AYA: Cases = [&["ая"], &["ой"], &["ой"], &["ую"], &["ой", "ою"], &["ой"]];
const CASES_AYA_HUSHING: Cases = [
    &["ая"],
    &["ей", "ой"],
    &["ей", "ой"],
    &["ую"],
    &["ей", "ею", "ой"],
    &["ей", "ой"],
];

/// A word's stem (what stays, lower case) and its endings by case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paradigm {
    pub stem: String,
    pub cases: &'static Cases,
}

impl Paradigm {
    /// Every ending of the word, the nominative's first.
    pub fn endings(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        for e in self.cases.iter().flat_map(|c| c.iter().copied()) {
            if !out.contains(&e) {
                out.push(e);
            }
        }
        out
    }

    pub fn nominative(&self) -> &'static str {
        self.cases[0][0]
    }

    /// The cases `word` (lower case, `ё` = `е`) may stand in; empty when it is not a form of this word.
    pub fn cases_of(&self, word: &str) -> Vec<usize> {
        word.strip_prefix(self.stem.as_str())
            .map(|e| (0..6).filter(|&i| self.cases[i].contains(&e)).collect())
            .unwrap_or_default()
    }
}

/// The singular case forms of a word (lower case, `ё` = `е`) by simple
/// rules. Names and nouns in `-ия` (Амия: Амии, Амию, Амией), `-а`
/// (Маргарита: Маргариты, Маргарите, Маргариту, Маргаритой), `-я` (Зоя: Зои,
/// Зое, Зою, Зоей), a consonant (Рэндолл: Рэндолла, Рэндоллу, Рэндоллом,
/// Рэндолле), `-ние` / `-тие` (Воссоединение: Воссоединения, Воссоединении);
/// adjectives in `-ый`, `-ое`, `-ая`. None for any other word
/// (`-ь` may not decline at all — Чэнь; `-о`, `-и`, `-ий`…).
pub fn paradigm(word: &str) -> Option<Paradigm> {
    let chars: Vec<char> = word.chars().collect();
    let n = chars.len();
    if n < 2 || !chars.iter().all(|c| c.is_alphabetic()) {
        return None;
    }
    let keep = |k: usize| chars[..n - k].iter().collect::<String>();
    let at = |k: usize| chars[n - 1 - k];
    let hushing = |c: char| "жшчщ".contains(c);
    let make = |k: usize, cases: &'static Cases| {
        Some(Paradigm {
            stem: keep(k),
            cases,
        })
    };
    let last = at(0);
    let end2: String = chars[n - 2..].iter().collect();
    if n >= 4 {
        match end2.as_str() {
            "ый" => return make(2, &CASES_YI),
            "ое" => return make(2, &CASES_OE),
            "ая" if hushing(at(2)) => return make(2, &CASES_AYA_HUSHING),
            "ая" => return make(2, &CASES_AYA),
            // A noun in -ние / -тие; not an adjective's plural («морские»).
            "ие" if n >= 5 && "нт".contains(at(2)) => return make(2, &CASES_IE),
            _ => {}
        }
    }
    match last {
        'я' if at(1) == 'и' => make(1, &CASES_IA),
        'я' => make(1, &CASES_YA),
        'а' if hushing(at(1)) => make(1, &CASES_A_HUSHING),
        'а' if "гкх".contains(at(1)) => make(1, &CASES_A_VELAR),
        'а' => make(1, &CASES_A),
        c if is_consonant(c) && (hushing(c) || c == 'ц') => make(0, &CASES_CONSONANT_HUSHING),
        c if is_consonant(c) => make(0, &CASES_CONSONANT),
        _ => None,
    }
}

/// Whether `word` is a case form of `form` by `paradigm` (both lower case, `ё` = `е`).
pub fn inflects(word: &str, form: &str) -> bool {
    paradigm(form).is_some_and(|p| !p.cases_of(word).is_empty())
}

/// A word that keeps one form in every case: no case rules, and it ends in a
/// vowel other than `а` / `я` (`-о`, `-е`, `-и`, `-у`, `-ю`, `-э`, `-ы`).
pub fn indeclinable(word: &str) -> bool {
    paradigm(word).is_none()
        && word
            .chars()
            .next_back()
            .is_some_and(|c| "оеиуюэы".contains(c))
}

/// Whether `text` holds any of a term's Russian forms (variants split by ` / `,
/// plus the plural; a bracket such as `(Страж)` is not looked for).
pub fn term_found(text: &str, term: &Term) -> bool {
    term.ru
        .split(" / ")
        .chain(term.ru_plural.as_deref())
        .any(|f| has_form(text, &super::parse::split_bracket(f).0))
}

/// The glossary indexed for finding its keys in English text.
pub struct Finder {
    exact: Option<AhoCorasick>,
    exact_terms: Vec<Vec<usize>>,
    folded: Option<AhoCorasick>,
    folded_terms: Vec<Vec<usize>>,
    /// Per term: a class's name (the classes' sheet), a common noun of the
    /// game — inside another name («Royal Guard») it is not the class.
    common: Vec<bool>,
    /// Per term: [`Term::common_word`] — at the start of a sentence it is the word.
    common_word: Vec<bool>,
}

/// The glossary's sheet of the operators' classes.
const CLASSES_SHEET: &str = "Классы";

/// Words that open a sentence with a capital without naming anything: a
/// class after one of them is still the class («The Guard…»).
const OPENERS: &[&str] = &[
    "The", "A", "An", "This", "That", "These", "Those", "Our", "Your", "My", "His", "Her", "Their",
    "Its", "Every", "Each", "No", "Any", "Some", "All", "One", "Another", "Other", "Then", "And",
    "But", "Or", "So", "If", "When", "While", "As", "At", "In", "On", "Of", "For", "To", "From",
    "With", "By", "Like", "Not", "Only", "Even", "Just", "Yes", "Hey", "Oh", "Ah", "Dear", "I",
    "We", "You", "They", "He", "She", "It", "Is", "Are", "Was", "Were", "Be", "Being", "What",
    "Which", "Who", "Where", "Why", "How", "Our", "Two", "Three", "Many", "More", "Most",
    "Several", "Both", "New", "Old", "Best", "Good",
];

/// Lower-case words after a verb at the start of a sentence: «Guard this
/// place», «Silence them» are orders, not the term.
const OBJECTS: &[&str] = &[
    "the",
    "this",
    "that",
    "these",
    "those",
    "your",
    "my",
    "our",
    "his",
    "her",
    "their",
    "its",
    "it",
    "him",
    "them",
    "us",
    "me",
    "you",
    "yourself",
    "yourselves",
    "against",
    "with",
    "here",
    "every",
    "each",
    "all",
    "a",
    "an",
];

/// The word right before `start`, separated by spaces only (a run of letters,
/// digits and apostrophes); None after anything else.
fn word_before(text: &str, start: usize) -> Option<&str> {
    let head = &text[..start];
    let trimmed = head.trim_end_matches(' ');
    if trimmed.len() == head.len() {
        return None;
    }
    let from = trimmed
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric() || *c == '\'' || *c == '’')
        .last()
        .map(|(i, _)| i)?;
    Some(&trimmed[from..])
}

/// A capitalised word before a class's name makes them one name («Royal
/// Guard», «Redsteel Guard», «Yulin Guard»), unless it only opens the
/// sentence («The Guard») or is a possessive («Amiya's Guard»).
fn inside_name(text: &str, start: usize) -> bool {
    word_before(text, start).is_some_and(|w| {
        w.chars().next().is_some_and(char::is_uppercase)
            && !w.ends_with("'s")
            && !w.ends_with("’s")
            && !OPENERS.contains(&w)
    })
}

/// Titles written with a full stop before a name: after «Mr.» a sentence goes on («Mr. Cannot»).
const TITLES: &[&str] = &[
    "Mr", "Mrs", "Ms", "Dr", "St", "Prof", "Sgt", "Lt", "Capt", "Col", "Gen", "Jr", "Sr",
];

/// The word at `start` opens a sentence (or the line): nothing before it but a full stop,
/// a question or exclamation mark, a quote, a dash, a colon, a line break or a tag.
fn opens_sentence(text: &str, start: usize) -> bool {
    let mut head = text[..start].trim_end();
    // Tags before the word (`<i>Will do.</i>`) are not text.
    while head.ends_with('>') {
        match head.rfind('<') {
            Some(i) => head = head[..i].trim_end(),
            None => break,
        }
    }
    if head.is_empty() {
        return true;
    }
    if let Some(before) = head.strip_suffix('.') {
        let word: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_alphabetic())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if TITLES.contains(&word.as_str()) {
            return false;
        }
    }
    head.ends_with([
        '.', '!', '?', '…', '"', '“', '«', '\'', '‘', '(', '[', '—', '–', ':', '\n',
    ])
}

/// Capitalised words that stand before a name without making one name with it: a title, an
/// address, a verb opening a sentence («Captain Will», «Ask Will»).
const BEFORE_NAMES: &[&str] = &[
    "Captain",
    "Miss",
    "Mister",
    "Sir",
    "Lady",
    "Lord",
    "Madam",
    "Madame",
    "Doctor",
    "Dr",
    "Professor",
    "Uncle",
    "Aunt",
    "Brother",
    "Sister",
    "Little",
    "Big",
    "Mr",
    "Mrs",
    "Ms",
    "Ask",
    "Tell",
    "Thank",
    "Thanks",
    "Hi",
    "Hello",
    "Bye",
    "Goodbye",
    "Dear",
    "Poor",
];

/// An everyday word after a capitalised word is part of a longer name («Royal Guard», «Young
/// Master», «Landen Guard»), unless that word is a title or an address («Captain Will»).
fn inside_name_of_word(text: &str, start: usize) -> bool {
    inside_name(text, start) && !word_before(text, start).is_some_and(|w| BEFORE_NAMES.contains(&w))
}

/// The key opens a sentence and a pronoun or a determiner follows it: an
/// order («Guard this place.», «Silence them!»).
fn is_order(text: &str, start: usize, end: usize) -> bool {
    if !opens_sentence(text, start) {
        return false;
    }
    let Some(rest) = text[end..].strip_prefix(' ') else {
        return false;
    };
    let next: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
    OBJECTS.contains(&next.as_str())
}

/// Story lines a word must stand in, in lower case, to be an everyday word.
const COMMON_MIN_LINES: usize = 5;

/// Per term: [`Term::common_word`] over the story's English. A one-word key matched with its
/// case (a name, a race, a class…) whose lower-case form stands in at least
/// [`COMMON_MIN_LINES`] lines and in at least as many lines as the key as written: «will»
/// (12 794 lines) against «Will» (266), «young» against «Young», «guard» against «Guard»;
/// not «nine» (105) against «Nine» (136), not «scout» against «Scout».
pub fn common_words<'a>(terms: &[Term], lines: impl Iterator<Item = &'a str>) -> Vec<bool> {
    let wanted: std::collections::HashSet<String> = terms
        .iter()
        .filter(|t| t.case_sensitive && !t.from_sova && !t.key.contains(' '))
        .flat_map(|t| [t.key.clone(), t.key.to_lowercase()])
        .collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut in_line: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for line in lines {
        in_line.clear();
        for word in
            line.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’' || c == '-'))
        {
            if !word.is_empty() && wanted.contains(word) {
                in_line.insert(word);
            }
        }
        for w in &in_line {
            *seen.entry((*w).to_owned()).or_default() += 1;
        }
    }
    terms
        .iter()
        .map(|t| {
            if !t.case_sensitive || t.from_sova || t.key.contains(' ') {
                return false;
            }
            let lower = t.key.to_lowercase();
            if lower == t.key {
                return false;
            }
            let lower_lines = seen.get(&lower).copied().unwrap_or(0);
            let as_written = seen.get(&t.key).copied().unwrap_or(0);
            lower_lines >= COMMON_MIN_LINES && lower_lines >= as_written
        })
        .collect()
}

/// One term key found in a text: the byte range and the terms (rows) it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub start: usize,
    pub end: usize,
    pub terms: Vec<usize>,
}

fn build(keys: Vec<(String, Vec<usize>)>, fold: bool) -> (Option<AhoCorasick>, Vec<Vec<usize>>) {
    if keys.is_empty() {
        return (None, Vec::new());
    }
    let (patterns, terms): (Vec<String>, Vec<Vec<usize>>) = keys.into_iter().unzip();
    let ac = AhoCorasickBuilder::new()
        .match_kind(MatchKind::LeftmostLongest)
        .ascii_case_insensitive(fold)
        .build(&patterns)
        .ok();
    (ac, terms)
}

fn is_word_char(c: Option<char>) -> bool {
    c.is_some_and(char::is_alphanumeric)
}

impl Finder {
    pub fn new(terms: &[Term]) -> Self {
        let mut exact: HashMap<String, Vec<usize>> = HashMap::new();
        let mut folded: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, t) in terms.iter().enumerate() {
            if t.case_sensitive {
                exact.entry(t.key.clone()).or_default().push(i);
            } else {
                folded.entry(t.key.to_lowercase()).or_default().push(i);
            }
        }
        let (exact, exact_terms) = build(exact.into_iter().collect(), false);
        let (folded, folded_terms) = build(folded.into_iter().collect(), true);
        let common = terms
            .iter()
            .map(|t| t.sheet.starts_with(CLASSES_SHEET) && !t.from_sova)
            .collect();
        let common_word = terms.iter().map(|t| t.common_word).collect();
        Self {
            exact,
            exact_terms,
            folded,
            folded_terms,
            common,
            common_word,
        }
    }

    /// Every term key in `text` on word boundaries; overlaps go to the longer
    /// key. A word that is part of a longer name is not the term: a class's
    /// name after a capitalised word («Royal Guard»), a one-word key that
    /// opens an order («Guard this place»), and an everyday word that opens a
    /// sentence («Will do.», «Young one…»).
    pub fn find(&self, text: &str) -> Vec<Found> {
        let mut all = Vec::new();
        for (ac, terms) in [
            (&self.exact, &self.exact_terms),
            (&self.folded, &self.folded_terms),
        ] {
            let Some(ac) = ac else { continue };
            for m in ac.find_iter(text) {
                let before = text[..m.start()].chars().next_back();
                let after = text[m.end()..].chars().next();
                if is_word_char(before) || is_word_char(after) {
                    continue;
                }
                let one_word = !text[m.start()..m.end()].contains(' ');
                let names = &terms[m.pattern().as_usize()];
                if one_word
                    && (is_order(text, m.start(), m.end())
                        || (names.iter().all(|&t| self.common[t]) && inside_name(text, m.start()))
                        || (names.iter().all(|&t| self.common_word[t])
                            && (opens_sentence(text, m.start())
                                || inside_name_of_word(text, m.start()))))
                {
                    continue;
                }
                all.push(Found {
                    start: m.start(),
                    end: m.end(),
                    terms: terms[m.pattern().as_usize()].clone(),
                });
            }
        }
        all.sort_by(|a, b| {
            a.start
                .cmp(&b.start)
                .then((b.end - b.start).cmp(&(a.end - a.start)))
        });
        let mut out: Vec<Found> = Vec::new();
        for f in all {
            if out.last().is_some_and(|l| f.start < l.end) {
                continue;
            }
            out.push(f);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(key: &str, ru: &str, cs: bool) -> Term {
        Term {
            key: key.into(),
            en: key.into(),
            ru: ru.into(),
            case_sensitive: cs,
            ..Term::default()
        }
    }

    #[test]
    fn russian_forms_match_by_stem() {
        assert!(has_form("Мы вернулись на Родос Айленд.", "Родос Айленд"));
        assert!(has_form("Без Амии ничего не выйдет.", "Амия"));
        assert!(has_form("Спросите Маунтена.", "Маунтен"));
        assert!(has_form(
            "Сотрудники фармацевтической компании «Родос Айленд»",
            "Фармацевтическая компания \"Родос Айленд\""
        ));
        assert!(has_form("Ёжик", "ежик"));
        assert!(!has_form("Айленд Родос", "Родос Айленд"));
        assert!(!has_form("Ничего нет", "Амия"));
        // Another word with the stem inside it is not the form.
        assert!(!has_form("Это Доберманн.", "Доберман"));
        assert!(has_form("С Доберманом.", "Доберман"));
        assert!(has_form("Урсусский ребёнок.", "Урсус"));
        assert!(has_form("Из урсусской армии.", "Урсус"));
    }

    #[test]
    fn simple_case_forms_count() {
        for text in [
            "У Зои царапина.",
            "Скажи Зое.",
            "Вижу Зою.",
            "С Зоей.",
            "Зоя тут.",
        ] {
            assert!(has_form(text, "Зоя"), "{text}");
        }
        assert!(!has_form("У Зоуи царапина.", "Зоя"));
        assert!(has_form("Спроси Амию.", "Амия"));
        assert!(has_form("С Амией.", "Амия"));
        assert!(has_form("Письмо Рэндоллу.", "Рэндолл"));
        assert!(has_form("Он с Рэндоллом.", "Рэндолл"));
        assert!(has_form("С Маргаритой.", "Маргарита"));
        assert!(has_form("У Ольги.", "Ольга"));
        assert!(!has_form("Чени нет.", "Чэнь"));
        assert_eq!(paradigm("чэнь"), None);
        assert!(inflects("фармацевтической", "фармацевтическая"));
        assert!(!inflects("фармацевтическаой", "фармацевтическая"));
        assert!(has_form("Члены Воссоединения.", "Воссоединение"));
        assert!(has_form("О Воссоединении.", "Воссоединение"));
        assert_eq!(paradigm("морские"), None);
    }

    #[test]
    fn plural_counts_for_races() {
        let mut t = term("Sarkaz", "Сарказ", true);
        t.ru_plural = Some("Саркази".into());
        assert!(term_found("Эти саркази опасны.", &t));
    }

    #[test]
    fn the_russian_bracket_is_not_looked_for() {
        let t = term("Amiya", "Амия (Страж)", true);
        assert!(term_found("Амия кивнула.", &t));
    }

    #[test]
    fn longer_terms_win_and_case_rules_hold() {
        let terms = vec![
            term("Rhodes Island", "Родос Айленд", true),
            term("Rhodes", "Родос", true),
            term("Guard", "Страж", true),
            term("originium", "ориджиниум", false),
        ];
        let f = Finder::new(&terms);
        let found = f.find("Rhodes Island's guard found Originium.");
        let keys: Vec<&str> = found
            .iter()
            .map(|m| terms[m.terms[0]].key.as_str())
            .collect();
        assert_eq!(keys, ["Rhodes Island", "originium"]);
        assert!(f.find("Guardian").is_empty());
    }

    #[test]
    fn a_class_inside_a_longer_name_is_not_the_class() {
        let mut guard = term("Guard", "Страж", true);
        guard.sheet = "Классы и подклассы".into();
        let mut chen = term("Ch'en", "Чэнь", true);
        chen.sheet = "Игровые персонажи".into();
        let terms = vec![guard, chen];
        let f = Finder::new(&terms);
        for text in [
            "A missing member of the Emperor's Royal Guard.",
            "The Redsteel Guard.",
            "Who sent the Yulin Guard away?",
            "Guard this place.",
            "Guard your position well.",
        ] {
            assert!(f.find(text).is_empty(), "{text}");
        }
        for text in [
            "The Guard have sealed it off.",
            "A Guard operator.",
            "Amiya's Guard skills.",
            "Ask the Guard, Doctor.",
        ] {
            assert_eq!(f.find(text).len(), 1, "{text}");
        }
        // A name after a title is still the name.
        assert_eq!(f.find("Captain Ch'en is here.").len(), 1);
    }

    #[test]
    fn an_everyday_word_opening_a_sentence_is_not_the_name() {
        let mut will = term("Will", "Уилл", true);
        will.common_word = true;
        let mut cannot = term("Cannot", "Кэннот", true);
        cannot.common_word = true;
        let missy = term("Missy", "Мисси", true);
        let terms = vec![will, cannot, missy];
        let f = Finder::new(&terms);
        for text in [
            "Will do.",
            "Is he infected or not? Will he really sell the shop to me?",
            "<i>Will</i> you come?",
            "\"Will you?\"",
            "'Will all who are lost find salvation.'",
            "Cannot be helped.",
            "The Royal Will has spoken.",
        ] {
            assert!(f.find(text).is_empty(), "{text}");
        }
        for text in [
            "Ask Will about it.",
            "Captain Will is here.",
            "Tell me, Will.",
            "Where are the goods, Mr. Cannot?",
            "Mr. Cannot... you never told us.",
            "Missy? What are you bawling about...?",
        ] {
            assert_eq!(f.find(text).len(), 1, "{text}");
        }
    }

    #[test]
    fn everyday_words_are_told_by_the_story() {
        let terms = vec![
            term("Will", "Уилл", true),
            term("Nine", "Найн", true),
            term("Rhodes Island", "Родос Айленд", true),
            term("originium", "ориджиниум", false),
        ];
        let mut lines: Vec<&str> = vec![
            "We will go.",
            "I will.",
            "You will see.",
            "It will rain.",
            "Who will?",
            "Will do.",
        ];
        lines.extend(["Nine is here.", "Nine!", "nine of them."]);
        assert_eq!(
            common_words(&terms, lines.into_iter()),
            [true, false, false, false]
        );
    }
}
