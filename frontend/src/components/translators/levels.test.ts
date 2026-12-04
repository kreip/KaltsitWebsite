import { describe, expect, it } from "vitest";
import { atLevel, formatValue } from "./levels";

describe("formatValue", () => {
    it("writes a value as the game does", () => {
        expect(formatValue(0.35, "0%")).toBe("35%");
        expect(formatValue(0.355, "0.0%")).toBe("35.5%");
        expect(formatValue(6, "0")).toBe("6");
        expect(formatValue(1.25, "0.0")).toBe("1.3");
        expect(formatValue(6)).toBe("6");
        expect(formatValue(1.25)).toBe("1.25");
    });
});

describe("atLevel", () => {
    it("puts a level's numbers into the template", () => {
        const ru = "Мгновенно получает <@ba.vup>{cost}</> ОР; наносит {blkngt_s_2.atk_scale:0%} урона, {-move_speed:0%} скорости, {@nickname}";
        expect(atLevel(ru, { cost: 4, "blkngt_s_2.atk_scale": 1.2, MOVE_SPEED: -0.3 })).toBe("Мгновенно получает <@ba.vup>4</> ОР; наносит 120% урона, 30% скорости, {@nickname}");
    });
    it("leaves a substitution the level has no number for", () => {
        expect(atLevel("{unknown} и {cost}", { cost: 7 })).toBe("{unknown} и 7");
    });
});
