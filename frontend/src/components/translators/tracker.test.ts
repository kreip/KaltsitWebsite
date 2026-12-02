import { describe, expect, it } from "vitest";
import type { TrackerOperator } from "#/types/generated/TrackerOperator";
import { dayOf, filterOperators, markKey, marksOf, subOf, type TrackerStatus, tabStatuses, tally } from "./tracker";

const op = (id: string, name: string, nameRu: string | null, profession: string, columns: string[]): TrackerOperator => ({ id, name, nameRu, rarity: 6, profession, columns });
const OPS = [op("char_002_amiya", "Amiya", "Амия", "CASTER", ["dossier", "moduleX", "record1"]), op("char_003_kalts", "Kal'tsit", "Кальцит", "MEDIC", ["dossier", "record1"]), op("char_017_huang", "Blaze", "Блэйз", "WARRIOR", ["dossier", "moduleX", "moduleY"])];
const MARKS = marksOf({
    marks: [
        { kind: "operator", objectId: "char_002_amiya", columnId: "moduleX", status: "work" },
        { kind: "operator", objectId: "char_003_kalts", columnId: "dossier", status: "game" },
        { kind: "story", objectId: "main_0", columnId: "", status: "game" },
    ],
});

describe("the translation tracker", () => {
    it("puts a story group under its sub-tab, a record nowhere", () => {
        expect(subOf({ category: "main" })).toBe("main");
        expect(subOf({ category: "side" })).toBe("side");
        expect(subOf({ category: "vignette" })).toBe("collections");
        expect(subOf({ category: "record" })).toBeNull();
    });

    it("keys the statuses; absent is «нет перевода»", () => {
        expect(MARKS.get(markKey("story", "main_0"))).toBe("game");
        expect(MARKS.get(markKey("operator", "char_002_amiya", "moduleX"))).toBe("work");
        expect(MARKS.get(markKey("operator", "char_002_amiya", "dossier"))).toBeUndefined();
    });

    it("finds an operator by a part of either name, ё = е, any case", () => {
        expect(filterOperators(OPS, MARKS, "амИ", "all", "all").map((o) => o.id)).toEqual(["char_002_amiya"]);
        expect(filterOperators(OPS, MARKS, "blaze", "all", "all").map((o) => o.id)).toEqual(["char_017_huang"]);
        expect(filterOperators(OPS, MARKS, "", "all", "MEDIC").map((o) => o.id)).toEqual(["char_003_kalts"]);
    });

    it("filters by a status in any column the operator has", () => {
        expect(filterOperators(OPS, MARKS, "", "work", "all").map((o) => o.id)).toEqual(["char_002_amiya"]);
        expect(filterOperators(OPS, MARKS, "", "game", "all").map((o) => o.id)).toEqual(["char_003_kalts"]);
        // Kal'tsit's record has no status: she is «нет перевода» there.
        expect(filterOperators(OPS, MARKS, "", "none", "all").map((o) => o.id)).toEqual(["char_002_amiya", "char_003_kalts", "char_017_huang"]);
    });

    it("reads a day as a local calendar day", () => {
        const d = dayOf("2026-12-02");
        expect([d.getFullYear(), d.getMonth(), d.getDate()]).toEqual([2026, 11, 2]);
    });
});

describe("the changes' form", () => {
    it("writes today's day as the server reads it", async () => {
        const { isoDay } = await import("./tracker");
        expect(isoDay(new Date(2026, 0, 5))).toBe("2026-01-05");
    });
});

describe("tally", () => {
    it("counts a story group each, and an operator's existing columns each", () => {
        const marks = new Map<string, TrackerStatus>([
            [markKey("story", "main_0"), "game"],
            [markKey("story", "main_1"), "work"],
            [markKey("operator", "a", "moduleX"), "work"],
        ]);
        expect(tally(tabStatuses("stories", ["main_0", "main_1", "main_2"], [], marks))).toEqual({ none: 1, work: 1, game: 1 });
        const ops = [op("a", "A", null, "WARRIOR", ["dossier", "moduleX"])];
        expect(tally(tabStatuses("operators", [], ops, marks))).toEqual({ none: 1, work: 1, game: 0 });
    });
});
