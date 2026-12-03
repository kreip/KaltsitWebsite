import { describe, expect, it } from "vitest";
import type { TranslatorLine } from "#/types/generated/TranslatorLine";
import { addressOf, checkVariant, cnAddress, genderOf, type ICandidate, lineProblems, neighbourAddress, passes, pronounGender, recommend } from "./checks";
import { tagHealth } from "./markup";

function line(over: Partial<TranslatorLine>): TranslatorLine {
    return {
        line: 1,
        part: 0,
        kind: "dialog",
        speakerEn: "Amiya",
        speakerRu: "Амия",
        en: "Doctor, look.",
        ruGame: "Доктор, смотрите.",
        ruOld: null,
        tmKey: null,
        ruGameBefore: null,
        ruGameChangedAt: null,
        ruGameSource: null,
        ruGameMatch: null,
        pluginRole: null,
        ruDict: null,
        speakerCn: null,
        cn: null,
        speakerGender: null,
        mixedGender: false,
        mixedSpeakers: [],
        owner: null,
        artem: null,
        cnOnly: false,
        sova: null,
        ai: null,
        terms: [],
        editKey: "Doctor, look.",
        editable: true,
        contextAllowed: true,
        places: 1,
        status: "unchecked",
        variantGlossary: [],
        levelTexts: 0,
        ...over,
    };
}

describe("variant checks", () => {
    it("pass a faithful variant", () => {
        expect(passes(checkVariant("Доктор, взгляните.", "sova", line({}), null))).toBe(true);
    });

    it("catch a lost tag, a lost substitution and a changed line break", () => {
        const l = line({ en: "<i>{@nickname}</i>,\\nlook.", ruGame: "<i>{@nickname}</i>,\nсмотри." });
        expect(passes(checkVariant(l.ruGame ?? "", "game", l, null))).toBe(true);
        const c = checkVariant("Доктор, смотри.", "ai", l, null);
        // The <i> lost is a lost highlight; the nickname written as a word is its own mark.
        expect(c.brokenTag).toBe(false);
        expect(c.noHighlight).toBe(true);
        expect(c.placeholders).toEqual([]);
        expect(c.noNickname).toBe(true);
        expect(c.newlines).toEqual({ en: 1, ru: 0 });
        const plain = line({ en: "Well done, {@nickname}.", ruGame: "Отлично, Доктор." });
        const g = checkVariant(plain.ruGame ?? "", "game", plain, null);
        expect([g.brokenTag, g.noNickname, g.placeholders]).toEqual([false, true, []]);
    });

    it("mark a variant noticeably longer than the game's, never a short one", () => {
        const l = line({ ruGame: "Доктор, смотрите." });
        expect(checkVariant("Доктор, смотрите внимательно на этот огромный корабль.", "proposal:1", l, null).longer).toBeGreaterThan(0.3);
        expect(checkVariant("Доктор, гляньте-ка.", "proposal:1", l, null).longer).toBeNull();
    });

    it("read ты and вы, and compare with the speaker's neighbouring lines", () => {
        expect(addressOf("Я помогу тебе.")).toBe("ты");
        expect(addressOf("Ваш план хорош, вы правы.")).toBe("вы");
        expect(addressOf("Смотрите.")).toBeNull();
        const lines = [line({ ruGame: "Вы устали?" }), line({ ruGame: "Вам помочь?" }), line({ ruGame: "?" }), line({ speakerEn: "Kal'tsit", ruGame: "Ты." })];
        expect(neighbourAddress(lines, 2)).toBe("вы");
        expect(checkVariant("Тебе помочь?", "sova", lines[2], "вы").address).toBe("вы");
        expect(checkVariant("Вам помочь?", "sova", lines[2], "вы").address).toBeNull();
    });

    it("use the backend's glossary verdict for the variant", () => {
        const l = line({ variantGlossary: [{ variant: "sova", missing: [{ en: "Ursus", ru: "Урсин" }] }] });
        expect(checkVariant("Урсус.", "sova", l, null).glossary).toEqual([{ en: "Ursus", ru: "Урсин" }]);
        expect(checkVariant("Урсус.", "ai", l, null).glossary).toEqual([]);
    });
});

describe("tags", () => {
    const en = "Deals <@ba.vup>120%</> damage to {0} targets";
    it("tell a broken tag from a missing highlight, as the backend does", () => {
        expect(tagHealth(en, "Наносит <@ba.vup>120%</> урона {0} целям")).toEqual({ broken: false, noHighlight: false });
        // The highlight dropped, but the plugin colours the number again; a word's highlight it cannot put back.
        expect(tagHealth(en, "Наносит 120% урона {0} целям")).toEqual({ broken: false, noHighlight: false });
        expect(tagHealth("<@ba.vup>Stealth</> for {0}", "Невидимость на {0}")).toEqual({ broken: false, noHighlight: true });
        expect(tagHealth(en, "Наносит <@ba.vup>120% урона {0} целям")).toEqual({ broken: true, noHighlight: false });
        expect(tagHealth(en, "Наносит <@ba.vup120%</> урона {0} целям")).toEqual({ broken: true, noHighlight: false });
        expect(tagHealth(en, "Наносит <@ba.vup>120%</> урона целям")).toEqual({ broken: true, noHighlight: false });
        expect(tagHealth("Plain", "Просто</>")).toEqual({ broken: true, noHighlight: false });
        expect(tagHealth("<Roadblock> ahead", "<Заграждение> впереди")).toEqual({ broken: false, noHighlight: false });
    });

    it("name a line's problems, none once approved", () => {
        const l = line({ en: "<@ba.vup>Stealth</> for {0}", ruGame: "Невидимость на {0}" });
        const checks = new Map([["game", checkVariant(l.ruGame ?? "", "game", l, null)]]);
        expect([...lineProblems(checks.get("game"), false, false, checks)]).toEqual(["noHighlight"]);
        // Approved with a text that keeps the highlight: nothing wrong.
        const fixed = checkVariant("<@ba.vup>Невидимость</> на {0}", "approved", l, null);
        expect([...lineProblems(fixed, true, false, checks)]).toEqual([]);
        // …unless the glossary changed the term since.
        expect([...lineProblems(fixed, true, true, checks)]).toEqual(["glossary"]);
    });
});

describe("recommended", () => {
    const ok = checkVariant("Доктор, взгляните.", "sova", line({}), null);
    const bad = { ...ok, brokenTag: true };
    const c = (variant: string, agreements: number, pass = true): ICandidate => ({ variant, agreements, check: pass ? ok : bad });

    it("rule B: nothing when the game's Russian passes; else the best passing variant", () => {
        expect(recommend([c("proposal:1", 3), c("sova", 0), c("game", 0)], false)).toBeNull();
        expect(recommend([c("proposal:1", 1), c("proposal:2", 3), c("sova", 0), c("game", 0, false)], false)).toBe("proposal:2");
        expect(recommend([c("proposal:1", 5, false), c("sova", 0), c("ai", 0), c("game", 0, false)], false)).toBe("sova");
        expect(recommend([c("sova", 0, false), c("ai", 0), c("game", 0, false)], false)).toBe("ai");
        expect(recommend([c("sova", 0, false), c("game", 0, false)], false)).toBeNull();
        expect(recommend([c("sova", 0), c("game", 0, false)], true)).toBeNull();
    });

    it("rule A (switched off): the best passing variant, the game's Russian last", () => {
        expect(recommend([c("proposal:1", 1), c("proposal:2", 3), c("sova", 0), c("game", 0)], false, "A")).toBe("proposal:2");
        expect(recommend([c("sova", 0, false), c("ai", 0, false), c("game", 0)], false, "A")).toBe("game");
        expect(recommend([c("sova", 0, false), c("game", 0, false)], false, "A")).toBeNull();
    });
});

describe("gender and address by the Chinese (the same cases as texts/forms.rs)", () => {
    it("tells the speaker's gender by «я …»", () => {
        expect(genderOf("Я сделал всё, что мог.")).toBe("m");
        expect(genderOf("Я так рада тебя видеть!")).toBe("f");
        expect(genderOf("Я уже не уверена…")).toBe("f");
        expect(genderOf("Я тебя понял.")).toBeNull();
        expect(genderOf("Он сказал: «Я ушёл».")).toBeNull();
        expect(genderOf("Я — Амия.")).toBeNull();
    });
    it("reads only verbs and short forms of the first person", () => {
        expect(genderOf("Я готов.")).toBe("m");
        expect(genderOf("Я занята.")).toBe("f");
        expect(genderOf("Я не нужна.")).toBe("f");
        expect(genderOf("Я вернулся.")).toBe("m");
        expect(genderOf("Я... понял!")).toBe("m");
        expect(genderOf("Я? Боялся?")).toBe("m");
        expect(genderOf("Я ОБЯЗАН его увидеть.")).toBe("m");
        expect(genderOf("Я сам пришёл.")).toBe("m");
        // Nouns, adverbs, pronouns, names, the next sentence.
        expect(genderOf("Вообще-то я профессионал!")).toBeNull();
        expect(genderOf("Я тоже генерал.")).toBeNull();
        expect(genderOf("Я сначала схожу в доки.")).toBeNull();
        expect(genderOf("Здесь я выступаю как я сама.")).toBeNull();
        expect(genderOf("Я сама разберусь.")).toBeNull();
        expect(genderOf("Я Грейвл, рыцарь.")).toBeNull();
        expect(genderOf("Ты видел больше, чем я. Слышал о городе?")).toBeNull();
    });
    it("checks the pronouns against the Chinese", () => {
        expect(pronounGender("Он ушёл.", "她走了。")).toBe("f");
        expect(pronounGender("Она ушла.", "她走了。")).toBeNull();
        expect(pronounGender("Она ушла.", "其他人走了。")).toBeNull();
        expect(pronounGender("Её нет.", "他不在。")).toBe("m");
        expect(pronounGender("Он и она.", "他和她。")).toBeNull();
    });
    it("checks ты / вы against the Chinese", () => {
        expect(cnAddress("Ты устал?", "您累了吗？")).toBe("вы");
        expect(cnAddress("Вы устали?", "您累了吗？")).toBeNull();
        expect(cnAddress("Вы устали?", "你累了吗？")).toBeNull();
        expect(cnAddress("Вы устали?", "你们累了吗？")).toBeNull();
        expect(cnAddress("Устали?", "你累了吗？")).toBeNull();
    });
    it("marks a variant, never as an error", () => {
        const c = checkVariant("Я сделал это.", "sova", line({ speakerGender: "f", cn: "我做到了。" }), null);
        expect(c.gender).toEqual({ want: "f", by: "speaker" });
        expect(passes(c)).toBe(true);
        expect(lineProblems(c, false, false, new Map()).has("gender")).toBe(true);
    });
    it("marks one line for operators of different genders instead", () => {
        const l = line({ speakerGender: "f", mixedGender: true, cn: null });
        const c = checkVariant("Я готов.", "game", l, null);
        expect(c.gender).toBeNull();
        expect(c.mixedGender).toBe(true);
        expect(passes(c)).toBe(true);
        expect([...lineProblems(c, false, false, new Map())]).toContain("mixedGender");
        expect(checkVariant("Всё готово.", "game", l, null).mixedGender).toBe(false);
        // A separate translation is checked against its own operator only.
        expect(checkVariant("Я готов.", "proposal:1", l, null, "here").gender).toEqual({ want: "f", by: "speaker" });
        expect(checkVariant("Я готова.", "proposal:1", l, null, "here").mixedGender).toBe(false);
        expect(checkVariant("Я готов.", "proposal:1", l, null, "elsewhere").gender).toBeNull();
    });
});
