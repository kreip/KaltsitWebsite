//! Wire types of the translators' section.

use serde::Serialize;
use ts_rs::TS;
use utoipa::ToSchema;

/// What the page needs to know about the caller.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TranslatorsMe {
    /// A signed-in translator: sees Sova's and the AI's texts.
    pub member: bool,
    /// The member's user id, to tell their own proposals and votes.
    pub user_id: Option<String>,
    /// The member's role as a one-item list: `user` (proposes, agrees,
    /// remarks), `translator` (also approves, rejects, exports for the game)
    /// or `admin` (all of it, the pack's releases, the admin panel); empty
    /// for a non-member.
    pub roles: Vec<String>,
    /// The member's game nickname, shown for `{@nickname}`; null when unknown.
    pub nickname: Option<String>,
    /// The development sign-in is switched on for this backend.
    pub dev_login: bool,
    /// The rule that marks a line's recommended variant, the same for the
    /// whole team (the lead switches it): `B` (only when the game's text has a
    /// mark; the default) or `A` (the best variant of every line).
    pub recommend_rule: String,
    /// Signed in to the site (a member or not).
    pub signed_in: bool,
    /// Signed in, not a member, and their request for access waits.
    pub access_requested: bool,
}

/// The lead's choice of the "recommended" rule.
#[derive(Debug, serde::Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecommendRuleInput {
    /// `A` or `B`.
    pub rule: String,
}

/// One displayed text of a story with its Russian and the hints.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TranslatorLine {
    /// 1-based line in the EN script.
    pub line: u32,
    /// The option number of a decision (1-based), else 0.
    pub part: i16,
    /// `dialog`, `narration`, `subtitle`, `sticker` or `option`.
    pub kind: String,
    pub speaker_en: String,
    pub speaker_ru: Option<String>,
    pub en: String,
    /// The Russian the game shows now: the textmap's translation once the textmap has the line (`tm_key`).
    pub ru_game: Option<String>,
    /// The old pack's Russian (the dictionaries'), where the textmap gave the game's: the «Старый пак»
    /// variant while the textmap has no translation. Members only.
    pub ru_old: Option<String>,
    /// The textmap's key of the line (for a text: of its place), when the textmap has it.
    pub tm_key: Option<String>,
    /// The Russian the game showed before the last import that changed it (a new pack), if one did.
    pub ru_game_before: Option<String>,
    /// Unix seconds of that import.
    #[ts(type = "number | null")]
    pub ru_game_changed_at: Option<i64>,
    /// `plugin:story` or the dictionary file it came from.
    pub ru_game_source: Option<String>,
    /// `exact`, `normalized`, `lines` or `plugin`.
    pub ru_game_match: Option<String>,
    /// `story` when the text is in the plugin's catalog, `ambiguous:story` when the plugin leaves it in English.
    pub plugin_role: Option<String>,
    /// The dictionary's value when the plugin's differs.
    pub ru_dict: Option<String>,
    pub speaker_cn: Option<String>,
    pub cn: Option<String>,
    /// The speaker's gender, `f` or `m`, when the speaker is an operator (an operator's voice line: the operator's).
    pub speaker_gender: Option<String>,
    /// A text outside the story that is an operator's (a card's, the archives'): that operator.
    pub owner: Option<LineSpeaker>,
    /// Sova's translation: signed-in translators only.
    pub sova: Option<String>,
    /// The second translator's (Артём's corrections of the machine's text, arktr): members only.
    pub artem: Option<String>,
    /// The AI's translation: signed-in translators only.
    pub ai: Option<String>,
    /// Glossary terms found in the English, in order.
    pub terms: Vec<LineTerm>,
    /// The key of this place an edit is made for (one proposal = one place): the textmap's key,
    /// else the site's own (`line:…`, `cn:…`, `at:…`).
    pub edit_key: String,
    /// The English entry (the dictionaries' key) the place shows: places with the same one are
    /// offered the same text («Тот же английский ещё в N местах»).
    pub text_key: String,
    /// False for a line with nothing to translate (only punctuation).
    pub editable: bool,
    /// No longer offered (every proposal is for its place); kept for the page's older builds.
    pub context_allowed: bool,
    /// Places holding the same English (story lines and fields of the game data), this one included.
    pub places: i32,
    /// A shared entry of the textmap (a class, a subclass, a base skill, a speaker's name): how many
    /// places show this one key — an edit here changes them all; 0 for a place of its own.
    pub shared: i32,
    /// `unchecked`, `proposed`, `approved` or `outdated`.
    pub status: String,
    /// A story the EN client has not got yet: the line has no English and its edits stay out of the export.
    pub cn_only: bool,
    /// The variants whose Russian lacks a glossary term's form (a variant not
    /// listed holds them all): `game`, `sova`, `ai`, `approved`, `proposal:<id>`.
    pub variant_glossary: Vec<VariantGlossary>,
    /// A skill's description template: how many dictionary entries carry its
    /// levels' numbers ("Apply to the levels" fills them from a proposal).
    pub level_texts: i32,
}

/// An operator named beside a line: whose text it is, or one of those who say it.
#[derive(Debug, Clone, Default, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LineSpeaker {
    pub name_en: String,
    pub name_ru: Option<String>,
    /// `f` or `m`; null when the game's files do not say.
    pub gender: Option<String>,
    /// The operator's id in the game data, unless known as a story's speaker only.
    pub char_id: Option<String>,
    /// Who says it by a voice line: the line's number in the archives.
    pub voice: Option<i16>,
    /// Who says it in the story: the first such line, its story and 0-based order.
    pub story_id: Option<String>,
    pub ord: Option<i32>,
}

/// One variant of a line and the glossary terms its Russian lacks.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VariantGlossary {
    pub variant: String,
    pub missing: Vec<MissingTerm>,
}

/// A glossary term missing from a variant: as in the English line, and the glossary's Russian.
#[derive(Debug, Clone, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MissingTerm {
    pub en: String,
    pub ru: String,
}

/// One story's lines.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TranslatorStoryLines {
    pub story_id: String,
    /// Unix seconds of the last import, null when nothing was imported yet.
    #[ts(type = "number | null")]
    pub imported_at: Option<i64>,
    /// The lines carry Sova's and the AI's texts.
    pub hints: bool,
    pub lines: Vec<TranslatorLine>,
    /// What was proposed, approved and said for the lines' entries (by `editKey`).
    pub edits: Vec<super::edits::dto::KeyEdits>,
    /// Decisions left at this story's places for an English that has changed.
    pub outdated: Vec<super::edits::dto::OutdatedEdit>,
    /// Sova's footnotes to the story's chapter (arktr), members only like her texts.
    pub sova_notes: Vec<String>,
    /// Who has read the story ("I have read this scene"), first readers first.
    pub reads: Vec<super::edits::dto::StoryRead>,
}

/// The import's state (the service key's route, and the admin panel's).
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImportStatus {
    pub running: bool,
    /// The running import's step: `starting`, `reading`, `storing`, `glossary`, `problems`.
    pub phase: Option<String>,
    /// Unix seconds the running import started at.
    #[ts(type = "number | null")]
    pub started_at: Option<i64>,
    /// Why the last run failed, while this process remembers it.
    pub error: Option<String>,
    /// Unix seconds of the last finished import.
    #[ts(type = "number | null")]
    pub last_finished_at: Option<i64>,
    /// The last finished import's summary (`ImportSummary`).
    #[schema(value_type = Object)]
    #[ts(type = "{ lines?: number; texts?: number; textPlaces?: number; millis?: number } | null")]
    pub last: Option<serde_json::Value>,
}

/// A glossary term found in a line's English.
#[derive(Debug, Clone, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LineTerm {
    pub term_id: i32,
    /// The text as it stands in the English line.
    pub matched: String,
    pub sheet: String,
    pub ru: String,
    pub ru_plural: Option<String>,
    pub qualifier: Option<String>,
    pub note: Option<String>,
    /// From the sheet copied from Sova's glossary: a variant, never marked as not found.
    pub from_sova: bool,
    /// Whether the line's Russian holds the glossary form (by stem, ё = е); null when not checked.
    pub found: Option<bool>,
    /// The line was approved after the glossary last changed the term: checked by the team, not marked.
    pub verified: bool,
    /// The line is approved, but the glossary changed the term since: checked again, with a note.
    pub changed_after_approval: bool,
}

/// One glossary entry for the Glossary tab.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GlossaryTerm {
    pub id: i32,
    pub sheet: String,
    /// 1-based row in the sheet.
    pub row: i32,
    /// The English cell as written.
    pub en: String,
    /// The English the site searches for.
    pub key: String,
    pub qualifier: Option<String>,
    pub ru: String,
    pub ru_plural: Option<String>,
    pub note: Option<String>,
    pub synonyms: Option<String>,
    pub comment: Option<String>,
    pub cn: Option<String>,
    pub case_sensitive: bool,
    pub from_sova: bool,
    /// Story lines whose English holds the key.
    pub story_lines: i32,
    /// The Russian words the game uses for it, most lines first (up to 5).
    pub game_variants: Vec<super::glossary::GameVariant>,
    /// Its lines that have a Russian to check, and of those, the lines holding the glossary's form.
    pub checked_lines: i32,
    pub found_lines: i32,
    /// Its Chinese from the game's speaker names, when it is a speaker.
    pub cn_game: Option<String>,
}

/// One story line holding a glossary term.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GlossaryLine {
    pub story_id: String,
    /// 0-based order in its story (the table's № minus one).
    pub ord: i32,
    pub en: String,
    pub ru_game: Option<String>,
    /// The Russian holds the glossary's form; null when not checked.
    pub found: Option<bool>,
    /// Approved after the glossary last changed the term: counted as holding the form.
    pub verified: bool,
}

/// "Replace with the glossary's form" for one of a term's game variants.
#[derive(Debug, serde::Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GlossaryFixInput {
    /// The variant's stem(s), as `GameVariant.stem`.
    pub stem: String,
    /// Write the proposals (else only list what would be written).
    #[serde(default)]
    pub apply: bool,
    /// With `apply`: only these lines (the ticked ones; a "check by hand"
    /// line with the text written for it); absent — every sure line.
    #[serde(default)]
    pub picked: Option<Vec<LinePick>>,
    /// The game's variant as shown ("Зои Перрис"): names the replacement in the Edits list.
    #[serde(default)]
    pub from: Option<String>,
}

/// One line of a replacement list, as `GlossaryFixLine` names it.
#[derive(Debug, Clone, serde::Deserialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LinePick {
    pub story_id: String,
    pub ord: i32,
    /// A "check by hand" line: the text written for it in the dialog (the
    /// proposal gets it as it is). Absent for a line replaced by the rules.
    #[serde(default)]
    #[ts(optional)]
    pub text: Option<String>,
}

impl LinePick {
    /// The text written by hand for this line among `picked`, if one was.
    pub fn written<'a>(
        picked: Option<&'a [LinePick]>,
        story_id: &str,
        ord: i32,
    ) -> Option<&'a str> {
        picked?
            .iter()
            .find(|l| l.story_id == story_id && l.ord == ord)
            .and_then(|l| l.text.as_deref())
            .filter(|t| !t.trim().is_empty())
    }
}

/// "Replace the word in other lines": a proposal changed one word
/// (`Бибек` → `Байбик`); the other texts holding the old word, each with the
/// new one in the same case.
#[derive(Debug, serde::Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WordReplaceInput {
    /// The old word, as the line had it (any case form: the nominative is best).
    pub from: String,
    /// The new word, in the same case as `from`.
    pub to: String,
    /// Write the proposals (else only list what would be written).
    #[serde(default)]
    pub apply: bool,
    /// With `apply`: only these lines (the ticked ones; a "check by hand"
    /// line with the text written for it).
    #[serde(default)]
    pub picked: Option<Vec<LinePick>>,
    /// The entry the proposal was made for: left out.
    #[serde(default)]
    pub skip: Option<String>,
}

/// A glossary term whose Russian is the old word: the glossary may need fixing.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WordGlossaryTerm {
    pub en: String,
    pub ru: String,
}

/// What "Replace the word in other lines" would do, or did. A text outside
/// the story is listed with `storyId = "@text"` and its number as `ord`.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WordReplace {
    pub lines: Vec<GlossaryFixLine>,
    /// Entries a proposal was written for; 0 when only listing.
    pub created: i32,
    /// Lines left to a person: the case is not sure.
    pub unsure: i32,
    /// More texts hold the word than listed.
    pub more: bool,
    /// Glossary terms whose Russian is the old word.
    pub glossary: Vec<WordGlossaryTerm>,
}

/// One line the glossary's form would be put into.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GlossaryFixLine {
    pub story_id: String,
    /// 0-based order in its story.
    pub ord: i32,
    pub en: String,
    /// The Russian the line stands with now (the approved text, else the game's).
    pub text: String,
    /// The text with the glossary's form in the same case; null when the case is not sure ("check by hand").
    pub result: Option<String>,
    /// The entry is approved already (a proposal is still written, as a newer one).
    pub approved: bool,
    /// Story lines of the same entry: one proposal covers them all.
    pub places: i32,
}

/// What "Replace with the glossary's form" would do, or did.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GlossaryFix {
    pub lines: Vec<GlossaryFixLine>,
    /// Entries (not lines) a proposal was written for; 0 when only listing.
    pub created: i32,
    /// Lines left to a person: the case is not sure.
    pub unsure: i32,
}

/// A term's story lines.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GlossaryLines {
    /// Every line holding the term (with `missing`: those without the form).
    pub total: i32,
    /// Up to 200, in story order.
    pub lines: Vec<GlossaryLine>,
}

/// Which lines of a term.
#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct GlossaryLinesQuery {
    /// Only the lines whose Russian lacks the glossary's form.
    #[serde(default)]
    pub missing: bool,
}

/// The whole stored glossary and its freshness.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Glossary {
    /// The Google Sheet, to open and edit it.
    pub sheet_url: String,
    /// Unix seconds of the stored copy's download, null when there is none.
    #[ts(type = "number | null")]
    pub fetched_at: Option<i64>,
    /// Unix seconds of the last attempt, successful or not.
    #[ts(type = "number | null")]
    pub attempted_at: Option<i64>,
    /// Why the last attempt failed (the stored copy is older then).
    pub last_error: Option<String>,
    /// A download is running now.
    pub refreshing: bool,
    /// Every sheet of the workbook at the last successful download, in its order.
    pub sheets_found: Vec<String>,
    /// The sheets the site reads that the last download did not find (renamed or deleted):
    /// their rows are not in the glossary.
    pub sheets_missing: Vec<String>,
    pub terms: Vec<GlossaryTerm>,
}
