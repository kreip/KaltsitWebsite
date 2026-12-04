/**
 * A skill's levels with a textmap: the game reads the description's template
 * (`{cost}`, `{atk_scale:0%}`…) at every level and puts in the level's numbers.
 * The card shows how a Russian template reads at each level (the same rule as
 * the backend's `texts/levels.rs::format_value`).
 */

/** A value as the game writes it for a substitution's format: `0%` → `35%`, `0.0%` → `35.5%`, `0` → `6`, `0.0` → `1.3`, none → `6` or `1.25`. */
export function formatValue(value: number, spec?: string): string {
    if (spec?.endsWith("%")) {
        const dot = spec.indexOf(".");
        const decimals = dot < 0 ? 0 : spec.length - dot - 2;
        return `${(value * 100).toFixed(decimals)}%`;
    }
    if (spec !== undefined) {
        const dot = spec.indexOf(".");
        const decimals = dot < 0 ? 0 : spec.length - dot - 1;
        return value.toFixed(decimals);
    }
    if (Number.isInteger(value)) return String(value);
    return value.toFixed(6).replace(/0+$/, "").replace(/\.$/, "");
}

const SLOT = /\{([^{}<>\n]{1,60})\}/g;

/** A template at one level: each substitution the level has a number for, as the game writes it; the rest stays. */
export function atLevel(template: string, values: Record<string, number>): string {
    const byName = new Map(Object.entries(values).map(([k, v]) => [k.toLowerCase(), v]));
    return template.replace(SLOT, (whole, inner: string) => {
        const colon = inner.indexOf(":");
        const raw = colon < 0 ? inner : inner.slice(0, colon);
        const spec = colon < 0 ? undefined : inner.slice(colon + 1);
        const negate = raw.startsWith("-");
        const value = byName.get((negate ? raw.slice(1) : raw).toLowerCase());
        if (value === undefined) return whole;
        return formatValue(negate ? -value : value, spec);
    });
}
