/**
 * The translation tracker's rules without React: the sub-tab of a story group, the
 * statuses by key, the operators' filters, a day of «Последние изменения».
 */
import type { LibGroup } from "#/components/story/library/impl/derive";
import type { TrackerStatus } from "#/lib/translators/api";

export type { TrackerStatus };

import type { TrackerData } from "#/types/generated/TrackerData";
import type { TrackerOperator } from "#/types/generated/TrackerOperator";

/** The page's two tabs; `stories` is the default and never written to the address. */
export type TrackerTab = "stories" | "operators";
/** The Stories tab's sub-tabs; `main` is the default. */
export const TRACKER_SUBS = ["main", "side", "collections"] as const;
export type TrackerSub = (typeof TRACKER_SUBS)[number];

export interface ITrackerSearch {
    tab?: "operators";
    sub?: Exclude<TrackerSub, "main">;
}

/** An operator's columns, in the sheet's order (the backend's `tracker::COLUMNS`). */
export const TRACKER_COLUMNS = ["dossier", "moduleX", "moduleY", "moduleD", "moduleA", "record1", "record2"] as const;
export type TrackerColumn = (typeof TRACKER_COLUMNS)[number];

export const TRACKER_STATUSES: readonly TrackerStatus[] = ["none", "work", "game"];

/** The library's groups under each sub-tab: the main story, the side stories (intermezzi too), the story collections. */
export function subOf(group: Pick<LibGroup, "category">): TrackerSub | null {
    if (group.category === "main") return "main";
    if (group.category === "side") return "side";
    if (group.category === "vignette") return "collections";
    return null;
}

/** The key of a status: a story group, or an operator's column. */
export function markKey(kind: "story" | "operator", object: string, column = ""): string {
    return `${kind}:${object}:${column}`;
}

/** Every status set by hand, by {@link markKey}; absent is «нет перевода». */
export function marksOf(data: Pick<TrackerData, "marks"> | undefined): Map<string, TrackerStatus> {
    const out = new Map<string, TrackerStatus>();
    for (const m of data?.marks ?? []) out.set(markKey(m.kind as "story" | "operator", m.objectId, m.columnId), m.status as TrackerStatus);
    return out;
}

/** Lower case, ё = е: the operators' search. */
export function fold(text: string): string {
    return text.toLocaleLowerCase("ru").replaceAll("ё", "е");
}

/** The operators the filters leave: a part of the English or Russian name, a status in any of its columns, a class. */
export function filterOperators(operators: readonly TrackerOperator[], marks: ReadonlyMap<string, TrackerStatus>, query: string, status: TrackerStatus | "all", profession: string): TrackerOperator[] {
    const q = fold(query.trim());
    return operators.filter((op) => {
        if (profession !== "all" && op.profession !== profession) return false;
        if (q && !fold(op.name).includes(q) && !fold(op.nameRu ?? "").includes(q)) return false;
        if (status !== "all" && !op.columns.some((c) => (marks.get(markKey("operator", op.id, c)) ?? "none") === status)) return false;
        return true;
    });
}

/** A `YYYY-MM-DD` as a local calendar day. */
export function dayOf(day: string): Date {
    const [y, m, d] = day.split("-").map(Number);
    return new Date(y ?? 1970, (m ?? 1) - 1, d ?? 1);
}

/** A date as `YYYY-MM-DD` by its local calendar day (the form's default: today). */
export function isoDay(date: Date): string {
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** How many statuses of each kind: the line over the tabs («В игре: N · В работе: M · Нет перевода: K»). */
export function tally(statuses: Iterable<TrackerStatus>): Record<TrackerStatus, number> {
    const out: Record<TrackerStatus, number> = { none: 0, work: 0, game: 0 };
    for (const s of statuses) out[s] += 1;
    return out;
}

/** The statuses a tab counts: a story group each, or an operator's column each (columns with «—» are not counted). */
export function tabStatuses(tab: TrackerTab, groupIds: readonly string[], operators: readonly TrackerOperator[], marks: ReadonlyMap<string, TrackerStatus>): TrackerStatus[] {
    if (tab === "stories") return groupIds.map((id) => marks.get(markKey("story", id)) ?? "none");
    return operators.flatMap((op) => op.columns.map((c) => marks.get(markKey("operator", op.id, c)) ?? "none"));
}
