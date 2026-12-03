import { describe, expect, it } from "vitest";
import { formatMessage } from "#/lib/i18n";
import type { TypedT } from "#/lib/i18n/messages";
import type { messages } from "./translators.messages";
import ru from "./translators.ru.json";
import { anchoredRow, fieldLabel, fieldWords, fileWord, gameWhere, isCardSection, keyWords, noteStories, noteWords, objectKey, plainText, rowAnchor, TM_FIELD, tableWord } from "./where";

const t = ((key: string, args?: Parameters<typeof formatMessage>[2]) => formatMessage((ru as Record<string, string>)[key], "ru", args)) as unknown as TypedT<typeof messages>;

describe("where a text stands, in words", () => {
    it("names the part, its number and the field", () => {
        expect(fieldWords("skill.description", 2, t)).toBe("Навык 2 › описание");
        expect(fieldWords("potential", 3, t)).toBe("потенциал 3");
        expect(fieldWords("name", 0, t)).toBe("название");
        expect(fieldWords("odd.thing", 0, t)).toBe("odd › thing");
    });

    it("names a card's row with a dot and a capital", () => {
        expect(fieldLabel("operators", "skill.description", 2, t)).toBe("Навык 2 · описание");
        expect(fieldLabel("operators", "skill.name", 2, t)).toBe("Навык 2 · название");
        expect(fieldLabel("operators", "name", 0, t)).toBe("Имя");
        expect(fieldLabel("enemies", "name", 0, t)).toBe("Имя");
        expect(fieldLabel("items", "name", 0, t)).toBe("Название");
        expect(fieldLabel("operators", "class", 0, t)).toBe("Класс");
        expect(fieldLabel("operators", "trait", 0, t)).toBe("Черта");
        expect(fieldLabel("items", "obtain", 0, t)).toBe("Где получить");
    });

    it("names a card's row in an address", () => {
        const rows = [
            { field: "voice.text", idx: 1, editKey: "Hello." },
            { field: "voice.text", idx: 17, editKey: "I'm all set." },
            { field: "voice.text", idx: 17, editKey: "Another." },
        ];
        expect(anchoredRow(rowAnchor("voice.text", 17, "Another."), rows)).toBe(2);
        expect(anchoredRow(rowAnchor("voice.text", 17), rows)).toBe(1);
        expect(anchoredRow(rowAnchor("voice.text", 17, "Gone."), rows)).toBe(1);
        // 1 is not the start of 17, nor is a story's row one.
        expect(anchoredRow(rowAnchor("voice.text", 1), rows)).toBe(0);
        expect(anchoredRow("n-2", rows)).toBe(-1);
    });

    it("names an object by its id for an operator and by its name for the rest", () => {
        expect(objectKey("operators", "char_002_amiya", "Amiya")).toBe("char_002_amiya");
        expect(objectKey("archives", "char_002_amiya", "Amiya")).toBe("char_002_amiya");
        expect(objectKey("stages", "main_00-01", "0-1 Collapse")).toBe("0-1 Collapse");
        expect(isCardSection("operators")).toBe(true);
        expect(isCardSection("other")).toBe(false);
        expect(isCardSection("story")).toBe(false);
    });

    it("puts the section and the object first; a table of the rest says no field", () => {
        expect(gameWhere("operators", "Amiya", "skill.name", 1, t)).toBe("Оперативник › Amiya › Навык 1 › название");
        expect(gameWhere("operators", "Amiya", "name", 0, t)).toBe("Оперативник › Amiya › имя");
        expect(gameWhere("items", "LMD", "name", 0, t)).toBe("Предмет › LMD › название");
        expect(gameWhere("other", "campaign_table", "text", 0, t)).toBe("Интерфейс и прочее › Аннигиляция");
    });

    it("names a table and a dictionary in words, and leaves an unknown one as it is", () => {
        expect(tableWord("clue_data", t)).toBe("Улики");
        expect(tableWord("character_table", t)).toBe("Оперативники (прочее)");
        expect(tableWord("brand_new_table", t)).toBe("brand_new_table");
        expect(fileWord("13_names.txt", t)).toBe("Без привязки");
        expect(fileWord("plugin:skill", t)).toBe("Каталог плагина");
        expect(fileWord("99_other.txt", t)).toBe("99_other.txt");
    });

    it("reads the English without tags", () => {
        expect(plainText("<i>Ursus</i> Slug ")).toBe("Ursus Slug");
    });

    it("says what tells a text from the others at its field", () => {
        expect(noteWords("E2", t)).toBe("Элитный 2");
        expect(noteWords("E2,E2+P6", t)).toBe("Элитный 2, Элитный 2 · потенциал 6");
        expect(noteWords("S1,S2,S3,S4,S5,S6,S7,M1,M2,M3", t)).toBe("ур. навыка 1–7, мастерство 1–3");
        expect(noteWords("S7,M1", t)).toBe("ур. навыка 7, мастерство 1");
        expect(noteWords("T2+P6,T3", t)).toBe("этап модуля 2 · потенциал 6, этап модуля 3");
        expect(noteWords("DT+C", t)).toBe("неблагоприятная обстановка · режим испытания");
        expect(noteWords("#PB1,#ES7", t)).toBe("PB1, ES7");
        expect(noteWords("N2", t)).toBe("№ 2");
        expect(noteWords("", t)).toBe("");
    });

    it("names the parts of an operator's archives and the story a record leads to", () => {
        expect(fieldLabel("archives", "file.text", 3, t)).toBe("Досье 3 · текст");
        expect(fieldLabel("archives", "record.description", 1, t)).toBe("Личная история 1 · описание");
        expect(fieldLabel("archives", "voice.text", 12, t)).toBe("Реплика 12 · текст");
        expect(noteStories("@story_amiya_1,V2")).toEqual(["story_amiya_1"]);
        expect(noteWords("@story_amiya_1", t)).toBe("");
        expect(noteWords("V1,V3", t)).toBe("набор реплик 1, набор реплик 3");
        expect(isCardSection("archives")).toBe(true);
    });
});

describe("a textmap place in words", () => {
    it("names the key's record and its last field", () => {
        expect(keyWords("customData:furnitures:furni_skadisp_bed_01:name", t)).toBe("furni_skadisp_bed_01 › название");
        expect(keyWords("talents:0:candidates:1:description", t)).toBe("описание");
        expect(gameWhere("other", "building_data", TM_FIELD, 0, t, "customData:furnitures:furni_skadisp_bed_01:name")).toBe("Интерфейс и прочее › База › furni_skadisp_bed_01 › название");
    });
});

describe("names written by their code", () => {
    it("tells a game code from English", async () => {
        const { isCode } = await import("./where");
        expect(isCode("char_487_bobb")).toBe(true);
        expect(isCode("enemy_1007_slime_2")).toBe(true);
        expect(isCode("Bobbing")).toBe(false);
        expect(isCode("A long_dash text")).toBe(false);
    });
});
