/**
 * Where a text stands in the game data, in words: «Operator › Amiya ›
 * Skill 2 › description», «Item › Orirock › how to get», «Interface and
 * other › Medals» (a table of the game data by what it holds, never by its
 * name). The field names are the import's (`texts/gamedata.rs`).
 */
import type { TypedT } from "#/lib/i18n/messages";
import type { messages } from "./translators.messages";

type T = TypedT<typeof messages>;

const PARTS = new Set(["talent", "skill", "module", "base", "skin", "file", "record", "voice", "zone"]);
const FIELDS = new Set(["name", "appellation", "class", "subclass", "tag", "trait", "description", "potential", "mission", "effect", "story", "group", "usage", "dialog", "title", "text", "ability", "obtain", "first", "second", "third", "locked", "level"]);

/** The field of a dictionary entry with a skill level's numbers put in (the backend's `levels::FIELD`): «Skill 1 · level 7». */
export const LEVEL_FIELD = "skill.level";
const SECTIONS = new Set(["story", "operators", "enemies", "stages", "items", "archives", "other"]);

/** `skill.description` with 2 -> «Skill 2 › description»; `potential` with 3 -> «potential 3»; the `name` of an operator or an enemy -> «name», of anything else -> «title». */
export function fieldWords(field: string, idx: number, t: T, separator = " › ", section = "", note = ""): string {
    const n = idx > 0 ? ` ${idx}` : "";
    const leaf = (f: string) => (FIELDS.has(f) ? t(`at.field.${f}` as "at.field.name") : f);
    const dot = field.indexOf(".");
    // An operator and an enemy have a name; a stage, an item, a skill have a title.
    if (field === "name" && (section === "operators" || section === "enemies")) return t("at.field.who");
    // A record's name by its code, for the plugin (`char_487_bobb` in 13_names.txt).
    if (field === NAME_BY_CODE) return section === "enemies" ? t("at.field.nameByCode.enemy") : section === "items" ? t("at.field.nameByCode.item") : t("at.field.nameByCode.operator");
    if (dot < 0) return `${leaf(field)}${n}`;
    const part = field.slice(0, dot);
    const head = PARTS.has(part) ? t(`at.part.${part}` as "at.part.skill") : part;
    // A level's entry says which level («Skill 1 · skill level 7»), or that it is not known.
    if (field === LEVEL_FIELD) return `${head}${n}${separator}${noteWords(note, t) || t("at.field.levelUnknown")}`;
    return `${head}${n}${separator}${leaf(field.slice(dot + 1))}`;
}

/** A field as a card's row names it: «Skill 2 · description», «Name». */
export function fieldLabel(section: string, field: string, idx: number, t: T, note = ""): string {
    const words = fieldWords(field, idx, t, " · ", section, note);
    return words.charAt(0).toLocaleUpperCase() + words.slice(1);
}

/** The words of a note's codes that carry a number, and of those that stand alone. */
const NUMBERED: Record<string, string> = { E: "elite", L: "level", P: "potential", S: "skillLevel", M: "mastery", T: "moduleStage", N: "number", V: "voiceSet" };
const NAMED: Record<string, string> = { C: "challenge", DE: "easy", DN: "normal", DT: "tough" };

/** One code in words; several numbers of one kind as a range («skill level 1–7»). */
function codeWords(code: string, upTo: number | null, t: T): string {
    if (code.startsWith("#")) return code.slice(1);
    const named = NAMED[code];
    if (named) return t(`at.note.${named}` as "at.note.challenge");
    const kind = NUMBERED[code.charAt(0)];
    const n = code.slice(1);
    if (!kind || !/^\d+$/.test(n)) return code;
    return t(`at.note.${kind}` as "at.note.elite", { n: upTo === null ? n : `${n}–${upTo}` });
}

/**
 * What tells a text from the others at its field, in words (the backend's
 * `ObjectLine.note`): «Elite 2 · potential 6», «skill level 1–7, mastery
 * 1–3», «Challenge Mode». Variants are joined by `,`, the parts of one by `+`.
 */
export function noteWords(note: string, t: T): string {
    // `@…` names a story to read (`noteStories`), not a difference.
    const variants = note.split(",").filter((v) => v && !v.startsWith("@"));
    const out: string[] = [];
    for (let i = 0; i < variants.length; i++) {
        const v = variants[i];
        // A run of one kind's consecutive numbers reads as a range.
        const m = /^([A-Z])(\d+)$/.exec(v);
        if (m) {
            let last = Number(m[2]);
            let j = i;
            while (variants[j + 1] === `${m[1]}${last + 1}`) {
                j++;
                last++;
            }
            out.push(codeWords(v, j > i ? last : null, t));
            i = j;
            continue;
        }
        out.push(
            v
                .split("+")
                .map((code) => codeWords(code, null, t))
                .join(" · "),
        );
    }
    return out.join(", ");
}

/** The stories a note leads to (an operator record's introduction: the record's story in the Story tab). */
export function noteStories(note: string): string[] {
    return note
        .split(",")
        .filter((v) => v.startsWith("@"))
        .map((v) => v.slice(1));
}

/** The game sections whose texts stand at objects: a card per object on the Game sections tab. */
export const CARD_SECTIONS = ["operators", "enemies", "stages", "items", "archives"] as const;
export type CardSection = (typeof CARD_SECTIONS)[number];

export function isCardSection(section: string): section is CardSection {
    return (CARD_SECTIONS as readonly string[]).includes(section);
}

/**
 * What names an object in the address (the backend's `GameObject.id`): an
 * operator's id in the game data (for its card and for its archives); the
 * English name for the rest, where several records under one name are one card.
 */
export function objectKey(section: string, objectId: string | null, objectEn: string | null): string | null {
    return section === "operators" || section === "archives" ? objectId : objectEn;
}

export function sectionWord(section: string, t: T): string {
    return SECTIONS.has(section) ? t(`at.${section}` as "at.story") : section;
}

/** The game's tables behind «Interface and other», by what the game shows from them. */
const TABLES: Record<string, string> = {
    roguelike_topic_table: "rogue",
    roguelike_table: "rogue",
    activity_table: "events",
    building_data: "base",
    medal_table: "medals",
    sandbox_perm_table: "sandbox",
    sandbox_table: "sandbox",
    main_text: "ui",
    init_text: "ui",
    meta_ui_table: "ui",
    gamedata_const: "ui",
    stage_table: "stages",
    zone_table: "stages",
    chapter_table: "stages",
    handbook_info_table: "files",
    character_table: "operators",
    char_meta_table: "operators",
    char_patch_table: "operators",
    char_master_table: "operators",
    special_operator_table: "operators",
    token_table: "operators",
    charword_table: "voice",
    display_meta_table: "display",
    player_avatar_table: "display",
    story_review_meta_table: "review",
    story_review_table: "review",
    story_table: "review",
    retro_table: "review",
    shop_client_table: "shop",
    mission_table: "missions",
    open_server_table: "missions",
    checkin_table: "missions",
    gacha_table: "gacha",
    climb_tower_table: "tower",
    skin_table: "skins",
    charm_table: "charms",
    audio_data: "audio",
    crisis_v2_table: "crisis",
    crisis_table: "crisis",
    tip_table: "tips",
    uniequip_table: "modules",
    uniequip_data: "modules",
    battle_equip_table: "modules",
    enemy_handbook_table: "enemies",
    handbook_team_table: "teams",
    skill_table: "skills",
    clue_data: "clues",
    campaign_table: "campaign",
    item_table: "items",
};

/** A table of the game data in words («Medals»); its name when the section does not know it. */
export function tableWord(table: string, t: T): string {
    const known = TABLES[table];
    return known ? t(`at.table.${known}` as "at.table.ui") : table;
}

const FILES: Record<string, string> = { "11_ui.txt": "ui", "12_story.txt": "story", "13_names.txt": "names", "14_new.txt": "new", "_AutoGeneratedTranslations.txt": "auto" };

/** Where an entry tied to no place of the game data is kept, in words: the plugin's catalog, else «not tied» (a dictionary's name is a file, not a section; it shows on hover). */
export function fileWord(file: string, t: T): string {
    if (file.startsWith("plugin:")) return t("at.file.plugin");
    return FILES[file] ? t("at.file.unlinked") : file;
}

/** A place named by a textmap key alone (the backend's `textmap::apply::TM_FIELD`): the object is the table, the note the rest of the key. */
export const TM_FIELD = "tm";

/** A segment of a key that names a record (`furni_skadisp_bed_01`, `char_002_amiya`, `act18side`), not a container or a number. */
function isRecord(segment: string): boolean {
    return /[a-z]/i.test(segment) && /[_\d]/.test(segment) && !/^\d+$/.test(segment);
}

/**
 * The rest of a textmap key in a few words: its record and its last field —
 * `customData:furnitures:furni_skadisp_bed_01:name` → «furni_skadisp_bed_01 › title»;
 * `talents:0:candidates:1:description` → «description». The whole key shows on hover.
 */
export function keyWords(rest: string, t: T): string {
    const parts = rest.split(":").filter((p) => p !== "");
    const last = [...parts].reverse().find((p) => !/^\d+$/.test(p)) ?? "";
    const record = parts.find((p, i) => i < parts.length - 1 && isRecord(p));
    const leaf = FIELDS.has(last) ? t(`at.field.${last}` as "at.field.name") : last;
    return [record, leaf].filter(Boolean).join(" › ");
}

/** A field of a game object (`object` is a table's name for `other`, shown in words; its field says nothing more). */
export function gameWhere(section: string, object: string | null, field: string | null, idx: number | null, t: T, note = ""): string {
    const parts = [sectionWord(section, t)];
    if (object) parts.push(section === "other" ? tableWord(object, t) : object);
    // A textmap place: the key's record and field.
    if (field === TM_FIELD) {
        const words = keyWords(note, t);
        if (words) parts.push(words);
        return parts.join(" › ");
    }
    if (field && !(section === "other" && field === "text")) parts.push(fieldWords(field, idx ?? 0, t, " › ", section, note));
    return parts.join(" › ");
}

/** A record's name written by its code for the plugin (the backend's `texts::NAME_BY_CODE`): the key is the code. */
export const NAME_BY_CODE = "name.code";

/** A key that is a game code (`char_487_bobb`, `enemy_1007_slime`), not English. */
export function isCode(key: string): boolean {
    return /^[a-z]+_[0-9a-z]+_[0-9a-z_]+$/.test(key);
}

/** A speaker's name in a story scene (the backend's `texts::SPEAKER`; the object is the story). */
export const SPEAKER_FIELD = "speaker";

/** The story id of a text outside the story (the backend's `TEXT_PLACE`): an edit there holds everywhere. */
export const TEXT_PLACE = "@text";

/** A short mark of an entry's English, to tell two texts of one field apart in an address. */
function keyMark(key: string): string {
    let h = 5381;
    for (let i = 0; i < key.length; i++) h = (Math.imul(h, 33) + key.charCodeAt(i)) >>> 0;
    return h.toString(36);
}

/** A card's row as the address names it (`#at-voice.text-17-1x2y3z`): its field, its number and, when known, its entry. */
export function rowAnchor(field: string, idx: number, editKey?: string): string {
    return `at-${field}-${idx}${editKey === undefined ? "" : `-${keyMark(editKey)}`}`;
}

/** The index of the row an address's `#at-…` names; -1 when none does. */
export function anchoredRow(hash: string, rows: readonly { field: string; idx: number; editKey: string }[]): number {
    const exact = rows.findIndex((r) => rowAnchor(r.field, r.idx, r.editKey) === hash);
    if (exact >= 0) return exact;
    // A link that did not know the entry, or one to a text the import has changed since: the field's first.
    return rows.findIndex((r) => {
        const field = rowAnchor(r.field, r.idx);
        return hash === field || hash.startsWith(`${field}-`);
    });
}

/** The English without its tags, as the search reads it. */
export function plainText(s: string): string {
    return s.replace(/<[^>]*>/g, "").trim();
}
