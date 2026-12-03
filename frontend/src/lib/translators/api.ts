/**
 * The translators' section (`/translators`): its backend calls, under
 * `/api/translators`. Every call goes through a server function so the
 * http-only `site_token` reaches the backend: the section's data is only
 * answered to a member (`translators.members`).
 */
import { infiniteQueryOptions, queryOptions } from "@tanstack/react-query";
import { createServerFn } from "@tanstack/react-start";
import { setCookie } from "@tanstack/react-start/server";
import { env } from "#/env";
import { parseError } from "#/lib/api/_shared";
import { optionalSiteToken } from "#/lib/api/_shared.server";
import { backendFetch } from "#/lib/fetch";
import type { AccessRequest } from "#/types/generated/AccessRequest";
import type { AdminStats } from "#/types/generated/AdminStats";
import type { ApprovalBatchResult } from "#/types/generated/ApprovalBatchResult";
import type { CharName } from "#/types/generated/CharName";
import type { CnOnlyStory } from "#/types/generated/CnOnlyStory";
import type { EditCreated } from "#/types/generated/EditCreated";
import type { EditPlace } from "#/types/generated/EditPlace";
import type { EditRows } from "#/types/generated/EditRows";
import type { ExportResult } from "#/types/generated/ExportResult";
import type { GameObject } from "#/types/generated/GameObject";
import type { GameTag } from "#/types/generated/GameTag";
import type { Glossary } from "#/types/generated/Glossary";
import type { GlossaryFix } from "#/types/generated/GlossaryFix";
import type { GlossaryLines } from "#/types/generated/GlossaryLines";
import type { GlossarySuggestion } from "#/types/generated/GlossarySuggestion";
import type { ImportStatus } from "#/types/generated/ImportStatus";
import type { KeyPlaces } from "#/types/generated/KeyPlaces";
import type { LevelsApplied } from "#/types/generated/LevelsApplied";
import type { LineHistory } from "#/types/generated/LineHistory";
import type { LinePick } from "#/types/generated/LinePick";
import type { LoginResponse } from "#/types/generated/LoginResponse";
import type { MatchingLines } from "#/types/generated/MatchingLines";
import type { MemberRow } from "#/types/generated/MemberRow";
import type { MovedEdits } from "#/types/generated/MovedEdits";
import type { NameRu } from "#/types/generated/NameRu";
import type { ObjectLines } from "#/types/generated/ObjectLines";
import type { OldPackLines } from "#/types/generated/OldPackLines";
import type { ProposalVersion } from "#/types/generated/ProposalVersion";
import type { Release } from "#/types/generated/Release";
import type { SearchLines } from "#/types/generated/SearchLines";
import type { SiteTextsLoaded } from "#/types/generated/SiteTextsLoaded";
import type { SpreadDone } from "#/types/generated/SpreadDone";
import type { StoryProgress } from "#/types/generated/StoryProgress";
import type { TagWord } from "#/types/generated/TagWord";
import type { TestEdits } from "#/types/generated/TestEdits";
import type { TextmapInfo } from "#/types/generated/TextmapInfo";
import type { TextSummary } from "#/types/generated/TextSummary";
import type { TmOnlyStory } from "#/types/generated/TmOnlyStory";
import type { TrackerData } from "#/types/generated/TrackerData";
import type { TranslatorStoryLines } from "#/types/generated/TranslatorStoryLines";
import type { TranslatorsMe } from "#/types/generated/TranslatorsMe";
import type { UploadState } from "#/types/generated/UploadState";
import type { WordReplace } from "#/types/generated/WordReplace";

/** Every query of the section starts with this, so one invalidation refreshes them all (sign-in, sign-out). */
export const TRANSLATORS_QUERY_ROOT = ["translators"] as const;

export const getTranslatorsMeFn = createServerFn({ method: "GET" }).handler(async (): Promise<TranslatorsMe> => {
    const res = await backendFetch("/translators/me", { bearerToken: optionalSiteToken() });
    if (!res.ok) throw await parseError(res);
    return (await res.json()) as TranslatorsMe;
});

/** The lead's choice of the "recommended" rule, for the whole team: `A` or `B`. */
export const setRecommendRuleFn = createServerFn({ method: "POST" })
    .inputValidator((d: { rule: "A" | "B" }) => d)
    .handler(async ({ data }): Promise<null> => {
        const res = await backendFetch("/translators/settings/recommend-rule", { method: "PUT", bearerToken: optionalSiteToken(), body: JSON.stringify({ rule: data.rule }) });
        if (!res.ok) throw await parseError(res);
        return null;
    });

export function translatorsMeQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "me"], queryFn: () => getTranslatorsMeFn(), staleTime: 60_000 });
}

export const getTranslatorLinesFn = createServerFn({ method: "GET" })
    .inputValidator((d: { storyId: string }) => d)
    .handler(async ({ data }): Promise<TranslatorStoryLines> => {
        const res = await backendFetch(`/translators/stories/${encodeURIComponent(data.storyId)}/lines`, { bearerToken: optionalSiteToken() });
        if (!res.ok) throw await parseError(res);
        return (await res.json()) as TranslatorStoryLines;
    });

export function translatorLinesQueryOptions(storyId: string) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "lines", storyId], queryFn: () => getTranslatorLinesFn({ data: { storyId } }), staleTime: 5 * 60_000 });
}

export const getGlossaryFn = createServerFn({ method: "GET" }).handler(async (): Promise<Glossary> => {
    const res = await backendFetch("/translators/glossary", { bearerToken: optionalSiteToken() });
    if (!res.ok) throw await parseError(res);
    return (await res.json()) as Glossary;
});

/** The stored glossary; polled every 2 s while a download runs. */
export function glossaryQueryOptions() {
    return queryOptions({
        queryKey: [...TRANSLATORS_QUERY_ROOT, "glossary"],
        queryFn: () => getGlossaryFn(),
        staleTime: 5 * 60_000,
        refetchInterval: (query) => (query.state.data?.refreshing ? 2_000 : false),
    });
}

/** Download the glossary again from the team's sheet (in the background); answers the stored copy with `refreshing` set. */
export const refreshGlossaryFn = createServerFn({ method: "POST" }).handler(async (): Promise<Glossary> => {
    const res = await backendFetch("/translators/glossary/refresh", { method: "POST", bearerToken: optionalSiteToken() });
    if (!res.ok) throw await parseError(res);
    return (await res.json()) as Glossary;
});

// ---- Line editing. Every change refreshes the
// story lines and My edits through `invalidateEdits`.

/** The query keys an edit changes: every story's lines and My edits. */
export const EDIT_QUERY_ROOTS = [
    [...TRANSLATORS_QUERY_ROOT, "lines"],
    [...TRANSLATORS_QUERY_ROOT, "edits"],
] as const;

/** A place in an address: a text outside the story also names its entry. */
function placeQuery(place: EditPlace): URLSearchParams {
    const q = new URLSearchParams({ storyId: place.storyId, line: String(place.line), part: String(place.part) });
    if (place.editKey !== undefined) q.set("editKey", place.editKey);
    return q;
}

async function send(path: string, method: string, body?: unknown): Promise<Response> {
    const res = await backendFetch(path, { method, bearerToken: optionalSiteToken(), body: body === undefined ? undefined : JSON.stringify(body) });
    if (!res.ok) throw await parseError(res);
    return res;
}

export type ProposalSource = "own" | "sova" | "artem" | "ai" | "old";

/** Write my proposal for the place (one proposal = one place), or rewrite the one I have there. */
export const createProposalFn = createServerFn({ method: "POST" })
    .inputValidator((d: { place: EditPlace; text: string; source: ProposalSource }) => d)
    .handler(async ({ data }): Promise<EditCreated> => {
        const res = await send("/translators/proposals", "POST", { ...data.place, text: data.text, source: data.source });
        return (await res.json()) as EditCreated;
    });

/** «Тот же английский ещё в N местах»: my proposal at the place, written at the places of `keys` too (one edit in the Edits list). */
export const spreadProposalFn = createServerFn({ method: "POST" })
    .inputValidator((d: { place: EditPlace; keys: string[] }) => d)
    .handler(async ({ data }): Promise<SpreadDone> => {
        const res = await send("/translators/proposals/spread", "POST", { ...data.place, keys: data.keys });
        return (await res.json()) as SpreadDone;
    });

/** "Apply to the levels": my proposal for a skill's description template, with each level's numbers put in, as my proposals for the level entries. */
export const applyLevelsFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number }) => d)
    .handler(async ({ data }): Promise<LevelsApplied> => {
        const res = await send(`/translators/proposals/${data.id}/levels`, "POST");
        return (await res.json()) as LevelsApplied;
    });

export const rewriteProposalFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number; text: string }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/proposals/${data.id}`, "PUT", { text: data.text });
        return null;
    });

export const deleteProposalFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/proposals/${data.id}`, "DELETE");
        return null;
    });

export const getProposalVersionsFn = createServerFn({ method: "GET" })
    .inputValidator((d: { id: number }) => d)
    .handler(async ({ data }): Promise<ProposalVersion[]> => {
        const res = await send(`/translators/proposals/${data.id}/versions`, "GET");
        return (await res.json()) as ProposalVersion[];
    });

export function proposalVersionsQueryOptions(id: number) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "edits", "versions", id], queryFn: () => getProposalVersionsFn({ data: { id } }) });
}

/** The history of the translation of the line at a place, newest first, each text with the one before it. */
export const getLineHistoryFn = createServerFn({ method: "GET" })
    .inputValidator((d: { place: EditPlace }) => d)
    .handler(async ({ data }): Promise<LineHistory> => {
        const res = await send(`/translators/history?${placeQuery(data.place)}`, "GET");
        return (await res.json()) as LineHistory;
    });

/** Under the lines' key, so every edit refreshes an open history. */
export function lineHistoryQueryOptions(place: EditPlace) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "lines", "history", place.storyId, place.line, place.part, place.editKey ?? null], queryFn: () => getLineHistoryFn({ data: { place } }) });
}

/** Agree with a variant of the line's entry or take it back; `proposalId` null = keep as in the game. */
export type AgreeVariant = "game" | "sova" | "artem" | "ai" | "old" | "proposal";

export const setAgreementFn = createServerFn({ method: "POST" })
    .inputValidator((d: { place: EditPlace; variant: AgreeVariant; proposalId: number | null; agree: boolean }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send("/translators/agreements", "PUT", { ...data.place, variant: data.variant, proposalId: data.proposalId, agree: data.agree });
        return null;
    });

export interface IApprovalInput {
    place: EditPlace;
    variant: AgreeVariant;
    proposalId: number | null;
    approve: boolean;
}

function approvalBody(a: IApprovalInput) {
    return { ...a.place, variant: a.variant, proposalId: a.proposalId, approve: a.approve };
}

/** Approve a variant of the line's entry, or withdraw it (the lead). */
export const setApprovalFn = createServerFn({ method: "POST" })
    .inputValidator((d: IApprovalInput) => d)
    .handler(async ({ data }): Promise<null> => {
        await send("/translators/approvals", "PUT", approvalBody(data));
        return null;
    });

/** Approve many lines at once (the lead). */
export const approveBatchFn = createServerFn({ method: "POST" })
    .inputValidator((d: { items: IApprovalInput[] }) => d)
    .handler(async ({ data }): Promise<ApprovalBatchResult> => {
        const res = await send("/translators/approvals/batch", "POST", { items: data.items.map(approvalBody) });
        return (await res.json()) as ApprovalBatchResult;
    });

/** The entries whose variants all equal the game's text, in the stories or a game section (a translator). */
export const matchingLinesFn = createServerFn({ method: "POST" })
    .inputValidator((d: { storyIds: string[]; section: string | null }) => d)
    .handler(async ({ data }): Promise<MatchingLines> => {
        const res = await send("/translators/approvals/matching", "POST", data);
        return (await res.json()) as MatchingLines;
    });

/** The lines «Утвердить старый пак…» offers: the textmap has no translation, the old pack had one. */
export const oldPackLinesFn = createServerFn({ method: "POST" })
    .inputValidator((d: { storyIds: string[]; section: string | null }) => d)
    .handler(async ({ data }): Promise<OldPackLines> => {
        const res = await send("/translators/approvals/old-pack", "POST", data);
        return (await res.json()) as OldPackLines;
    });

export type ExportMode = "approved" | "review";
export type ExportFormat = "file" | "patch";

/** The export's report and file list (no contents: each file downloads from `/translators/export`). */
export const exportFn = createServerFn({ method: "GET" })
    .inputValidator((d: { mode: ExportMode; format: ExportFormat }) => d)
    .handler(async ({ data }): Promise<ExportResult> => {
        const res = await send(`/translators/export?mode=${data.mode}&format=${data.format}&only=`, "GET");
        return (await res.json()) as ExportResult;
    });

/** Mark what went out in a pack version (the pack's maintainer). */
export const markReleaseFn = createServerFn({ method: "POST" })
    .inputValidator((d: { version: string; note: string }) => d)
    .handler(async ({ data }): Promise<Release> => {
        const res = await send("/translators/releases", "POST", { version: data.version, note: data.note || null });
        return (await res.json()) as Release;
    });

export const getReleasesFn = createServerFn({ method: "GET" }).handler(async (): Promise<Release[]> => {
    const res = await send("/translators/releases", "GET");
    return (await res.json()) as Release[];
});

/** Every pack version marked, newest first (refreshed with the edits). */
export function releasesQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "edits", "releases"], queryFn: () => getReleasesFn() });
}

/** Mark a story read by me ("I have read this scene"), or not. */
export const setStoryReadFn = createServerFn({ method: "POST" })
    .inputValidator((d: { storyId: string; read: boolean }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/stories/${encodeURIComponent(data.storyId)}/read`, "PUT", { read: data.read });
        return null;
    });

export const getProgressFn = createServerFn({ method: "GET" }).handler(async (): Promise<StoryProgress[]> => {
    const res = await send("/translators/progress", "GET");
    return (await res.json()) as StoryProgress[];
});

/** Every story's progress (refreshed with the edits). */
export function progressQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "edits", "progress"], queryFn: () => getProgressFn(), staleTime: 60_000 });
}

/** A remark (`kind: "remark"`) or a translator's note (`"note"`, maybe about one variant), quoting a fragment of the line. */
export const createCommentFn = createServerFn({ method: "POST" })
    .inputValidator((d: { place: EditPlace; text: string; quote: string | null; kind: "remark" | "note"; variant: string | null; proposalId: number | null }) => d)
    .handler(async ({ data }): Promise<EditCreated> => {
        const res = await send("/translators/comments", "POST", { ...data.place, text: data.text, quote: data.quote, kind: data.kind, variant: data.variant, proposalId: data.proposalId });
        return (await res.json()) as EditCreated;
    });

export const deleteCommentFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/comments/${data.id}`, "DELETE");
        return null;
    });

export const resolveCommentFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number; resolved: boolean }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/comments/${data.id}/resolved`, "PUT", { resolved: data.resolved });
        return null;
    });

export const getPlacesFn = createServerFn({ method: "GET" })
    .inputValidator((d: EditPlace) => d)
    .handler(async ({ data }): Promise<KeyPlaces> => {
        const res = await send(`/translators/places?${placeQuery(data)}`, "GET");
        return (await res.json()) as KeyPlaces;
    });

/** Every place of the entry at a place. */
export function placesQueryOptions(place: EditPlace) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "places", place.storyId, place.line, place.part, place.editKey ?? null], queryFn: () => getPlacesFn({ data: place }), staleTime: 5 * 60_000 });
}

export const getEditsFn = createServerFn({ method: "GET" })
    .inputValidator((d: { all: boolean }) => d)
    .handler(async ({ data }): Promise<EditRows> => {
        const res = await send(`/translators/edits${data.all ? "?all=true" : ""}`, "GET");
        return (await res.json()) as EditRows;
    });

/** My edits, or everyone's for the lead. */
export function editsQueryOptions(all: boolean) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "edits", all ? "all" : "mine"], queryFn: () => getEditsFn({ data: { all } }) });
}

export const getCharactersFn = createServerFn({ method: "GET" }).handler(async (): Promise<CharName[]> => {
    const res = await send("/translators/characters", "GET");
    return (await res.json()) as CharName[];
});

/** Who each story sprite is, for the Service rows. */
export function charactersQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "characters"], queryFn: () => getCharactersFn(), staleTime: 60 * 60_000 });
}

export const getGlossaryLinesFn = createServerFn({ method: "GET" })
    .inputValidator((d: { id: number; missing: boolean }) => d)
    .handler(async ({ data }): Promise<GlossaryLines> => {
        const res = await send(`/translators/glossary/${data.id}/lines${data.missing ? "?missing=true" : ""}`, "GET");
        return (await res.json()) as GlossaryLines;
    });

/** A glossary term's story lines (only those lacking its form with `missing`). */
export function glossaryLinesQueryOptions(id: number, missing: boolean) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "glossary", "lines", id, missing], queryFn: () => getGlossaryLinesFn({ data: { id, missing } }), staleTime: 5 * 60_000 });
}

/** "Replace with the glossary's form" for one of a term's game variants (by its stem): the lines it would change, and with `apply` my proposals written for them. */
export const fixGlossaryVariantFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number; stem: string; apply: boolean; picked?: LinePick[]; from?: string }) => d)
    .handler(async ({ data }): Promise<GlossaryFix> => {
        const res = await send(`/translators/glossary/${data.id}/fix`, "POST", { stem: data.stem, apply: data.apply, picked: data.picked, from: data.from });
        return (await res.json()) as GlossaryFix;
    });

/** "Replace the word in other lines" after a proposal changed one word: the texts holding the old word, and with `apply` my proposals for the ticked ones. */
export const replaceWordFn = createServerFn({ method: "POST" })
    .inputValidator((d: { from: string; to: string; skip: string | null; apply: boolean; picked?: LinePick[] }) => d)
    .handler(async ({ data }): Promise<WordReplace> => {
        const res = await send("/translators/replace-word", "POST", data);
        return (await res.json()) as WordReplace;
    });

/** What "Replace the word in other lines" would do (not written yet). */
export function replaceWordQueryOptions(from: string, to: string, skip: string | null) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "replace-word", from, to, skip], queryFn: () => replaceWordFn({ data: { from, to, skip, apply: false } }), staleTime: 0 });
}

/** What "Replace with the glossary's form" would do for a variant (not written yet). */
export function glossaryFixQueryOptions(id: number, stem: string) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "glossary", "fix", id, stem], queryFn: () => fixGlossaryVariantFn({ data: { id, stem, apply: false } }), staleTime: 0 });
}

export const getNamesFn = createServerFn({ method: "GET" }).handler(async (): Promise<NameRu[]> => {
    const res = await send("/translators/names", "GET");
    return (await res.json()) as NameRu[];
});

/** The library's chapter and story names with the game's Russian. */
export function namesQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "names"], queryFn: () => getNamesFn(), staleTime: 60 * 60_000 });
}

export const getCnOnlyFn = createServerFn({ method: "GET" }).handler(async (): Promise<CnOnlyStory[]> => {
    const res = await send("/translators/cn-only", "GET");
    return (await res.json()) as CnOnlyStory[];
});

/** The stories the textmap has and the site's library lacks (Integrated Strategies, April Fools…). */
export const getTmOnlyFn = createServerFn({ method: "GET" }).handler(async (): Promise<TmOnlyStory[]> => {
    const res = await send("/translators/tm-only", "GET");
    return (await res.json()) as TmOnlyStory[];
});

/** The Story tab's groups after the library's: the textmap's stories the library lacks. */
export function tmOnlyQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "tm-only"], queryFn: () => getTmOnlyFn(), staleTime: 10 * 60_000 });
}

/** The stories only the CN client has (no English yet), for the Story tab's group «Только в китайской версии». */
export function cnOnlyQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "cn-only"], queryFn: () => getCnOnlyFn(), staleTime: 10 * 60_000 });
}

// The same cookies the site's own sign-in sets (`lib/auth/server.ts`), so the
// rest of the site sees the development translator as signed in.
const COOKIE_BASE = { secure: env.NODE_ENV === "production", sameSite: "lax" as const, path: "/", maxAge: 60 * 60 * 24 * 7 };

/**
 * Development only: sign in as the local translator account. The backend
 * answers 404 unless `TRANSLATORS_DEV_LOGIN=1` is set for it.
 */
export const translatorsDevLoginFn = createServerFn({ method: "POST" }).handler(async (): Promise<{ uid: string }> => {
    const res = await backendFetch("/translators/dev-login", { method: "POST" });
    if (!res.ok) throw await parseError(res);
    const { token, uid } = (await res.json()) as LoginResponse;
    setCookie("site_token", token, { ...COOKIE_BASE, httpOnly: true });
    setCookie("auth_indicator", "1", { ...COOKIE_BASE, httpOnly: false });
    return { uid };
});

// ---- The search over every text (the Search tab).

export interface ISearchQuery {
    q: string;
    whole: boolean;
    section: string | null;
    status: string | null;
}

/** How many found texts a page brings. */
export const SEARCH_PAGE = 50;

export const searchLinesFn = createServerFn({ method: "GET" })
    .inputValidator((d: ISearchQuery & { offset: number }) => d)
    .handler(async ({ data }): Promise<SearchLines> => {
        const q = new URLSearchParams({ q: data.q, offset: String(data.offset), limit: String(SEARCH_PAGE) });
        if (data.whole) q.set("whole", "true");
        if (data.section) q.set("section", data.section);
        if (data.status) q.set("status", data.status);
        const res = await send(`/translators/search?${q}`, "GET");
        return (await res.json()) as SearchLines;
    });

/** Under the lines' key, so every edit refreshes the results; 50 at a time. */
export function searchLinesQueryOptions(query: ISearchQuery) {
    return infiniteQueryOptions({
        queryKey: [...TRANSLATORS_QUERY_ROOT, "lines", "search", query],
        queryFn: ({ pageParam }) => searchLinesFn({ data: { ...query, offset: pageParam } }),
        initialPageParam: 0,
        getNextPageParam: (last, pages) => {
            const loaded = pages.reduce((n, p) => n + p.rows.length, 0);
            return last.rows.length > 0 && loaded < last.total ? loaded : undefined;
        },
        staleTime: 60_000,
    });
}

export const textSummaryFn = createServerFn({ method: "GET" })
    .inputValidator((d: ISearchQuery) => d)
    .handler(async ({ data }): Promise<TextSummary> => {
        const q = new URLSearchParams({ q: data.q });
        if (data.whole) q.set("whole", "true");
        if (data.section) q.set("section", data.section);
        if (data.status) q.set("status", data.status);
        const res = await send(`/translators/texts/summary?${q}`, "GET");
        return (await res.json()) as TextSummary;
    });

/** How many texts the filters leave, with Russian, approved, and each problem's count (refreshed with the edits). */
export function textSummaryQueryOptions(query: ISearchQuery) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "lines", "summary", query], queryFn: () => textSummaryFn({ data: query }), staleTime: 60_000 });
}

// ---- The game sections: a section's objects and one object's texts.

export const getObjectsFn = createServerFn({ method: "GET" })
    .inputValidator((d: { section: string }) => d)
    .handler(async ({ data }): Promise<GameObject[]> => {
        const res = await send(`/translators/objects?${new URLSearchParams({ section: data.section })}`, "GET");
        return (await res.json()) as GameObject[];
    });

/** A section's objects with their progress (under the edits' key: refreshed with every edit). */
export function objectsQueryOptions(section: string) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "edits", "objects", section], queryFn: () => getObjectsFn({ data: { section } }), staleTime: 60_000 });
}

export const getObjectLinesFn = createServerFn({ method: "GET" })
    .inputValidator((d: { section: string; object: string }) => d)
    .handler(async ({ data }): Promise<ObjectLines> => {
        const res = await send(`/translators/objects/lines?${new URLSearchParams({ section: data.section, object: data.object })}`, "GET");
        return (await res.json()) as ObjectLines;
    });

/** One object's texts (under the lines' key: refreshed with every edit). */
export function objectLinesQueryOptions(section: string, object: string) {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "lines", "object", section, object], queryFn: () => getObjectLinesFn({ data: { section, object } }), staleTime: 5 * 60_000 });
}

// ---- "Suggest for the glossary": terms noticed while reading, for the lead.

export const getSuggestionsFn = createServerFn({ method: "GET" }).handler(async (): Promise<GlossarySuggestion[]> => {
    const res = await send("/translators/glossary/suggestions", "GET");
    return (await res.json()) as GlossarySuggestion[];
});

/** The suggested terms, open first (under the glossary's key: a new one refreshes the list). */
export function suggestionsQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "glossary", "suggestions"], queryFn: () => getSuggestionsFn(), staleTime: 60_000 });
}

export interface ISuggestionInput {
    en: string;
    ru: string;
    note: string | null;
    /** The story line it was noticed in, if it was one, and that line's English. */
    storyId: string | null;
    line: number | null;
    part: number | null;
    sourceEn: string | null;
}

export const createSuggestionFn = createServerFn({ method: "POST" })
    .inputValidator((d: ISuggestionInput) => d)
    .handler(async ({ data }): Promise<EditCreated> => {
        const res = await send("/translators/glossary/suggestions", "POST", data);
        return (await res.json()) as EditCreated;
    });

/** The lead's decision: `accepted`, `declined`, or `open` to take it back. */
export const decideSuggestionFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number; status: "open" | "accepted" | "declined" }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/glossary/suggestions/${data.id}`, "PUT", { status: data.status });
        return null;
    });

export const deleteSuggestionFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/glossary/suggestions/${data.id}`, "DELETE");
        return null;
    });

// ---- The game's markup tags (names, colours, a term's explanation).

export const getGameTagsFn = createServerFn({ method: "GET" }).handler(async (): Promise<GameTag[]> => {
    const res = await send("/translators/tags", "GET");
    return (await res.json()) as GameTag[];
});

/** Every tag of the game's texts; changes only with an import. */
export function gameTagsQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "tags"], queryFn: () => getGameTagsFn(), staleTime: 60 * 60_000 });
}

// ---- Access and the admin panel.

/** "Request access": a signed-in user outside the team asks to join. */
export const requestAccessFn = createServerFn({ method: "POST" })
    .inputValidator((d: { note: string }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send("/translators/access-request", "POST", { note: data.note || null });
        return null;
    });

/** The admin panel's queries: one root, refreshed together after any change. */
export const ADMIN_QUERY_ROOT = [...TRANSLATORS_QUERY_ROOT, "admin"] as const;

export const getAccessRequestsFn = createServerFn({ method: "GET" }).handler(async (): Promise<AccessRequest[]> => {
    const res = await send("/translators/admin/requests", "GET");
    return (await res.json()) as AccessRequest[];
});

export function accessRequestsQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "requests"], queryFn: () => getAccessRequestsFn() });
}

/** Accept a request with a role, or decline it (an admin). */
export const decideRequestFn = createServerFn({ method: "POST" })
    .inputValidator((d: { userId: string; accept: boolean; role: string }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/admin/requests/${encodeURIComponent(data.userId)}`, "POST", { accept: data.accept, role: data.role });
        return null;
    });

export const getMembersFn = createServerFn({ method: "GET" }).handler(async (): Promise<MemberRow[]> => {
    const res = await send("/translators/admin/members", "GET");
    return (await res.json()) as MemberRow[];
});

export function membersQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "members"], queryFn: () => getMembersFn() });
}

/** Change a member's role (an admin). */
export const setMemberRoleFn = createServerFn({ method: "POST" })
    .inputValidator((d: { userId: string; role: string }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/admin/members/${encodeURIComponent(data.userId)}`, "PUT", { role: data.role });
        return null;
    });

/** Remove a member from the section (an admin); what they wrote stays. */
export const removeMemberFn = createServerFn({ method: "POST" })
    .inputValidator((d: { userId: string }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/admin/members/${encodeURIComponent(data.userId)}`, "DELETE");
        return null;
    });

export const getAdminStatsFn = createServerFn({ method: "GET" }).handler(async (): Promise<AdminStats> => {
    const res = await send("/translators/admin/stats", "GET");
    return (await res.json()) as AdminStats;
});

export function adminStatsQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "stats"], queryFn: () => getAdminStatsFn(), staleTime: 60_000 });
}

export const getTagWordsFn = createServerFn({ method: "GET" }).handler(async (): Promise<TagWord[]> => {
    const res = await send("/translators/admin/tag-words", "GET");
    return (await res.json()) as TagWord[];
});

/** The words of the game's colour tags with the pack's Russian stem (an admin): the list for the plugin's word rules. */
export function tagWordsQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "tag-words"], queryFn: () => getTagWordsFn(), staleTime: 5 * 60_000 });
}

export type ProposalDecision = "approve" | "reject" | "withdraw" | "reopen";

/** A translator's decision on proposals by id (one or many): approve, reject (with an optional reason its author sees), withdraw the approval, or reopen a rejected one. */
export const decideProposalsFn = createServerFn({ method: "POST" })
    .inputValidator((d: { ids: number[]; decision: ProposalDecision; reason: string }) => d)
    .handler(async ({ data }): Promise<ApprovalBatchResult> => {
        const res = await send("/translators/proposals/decisions", "POST", { ids: data.ids, decision: data.decision, reason: data.reason || null });
        return (await res.json()) as ApprovalBatchResult;
    });

// ---- Admin: the import and the site texts.

export const getImportStatusFn = createServerFn({ method: "GET" }).handler(async (): Promise<ImportStatus> => {
    const res = await send("/translators/admin/import", "GET");
    return (await res.json()) as ImportStatus;
});

/** The import's state (polled every 3 s while it runs). */
export function importStatusQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "import"], queryFn: () => getImportStatusFn(), refetchInterval: (q) => (q.state.data?.running ? 3_000 : false) });
}

/** Start the import in the background (an admin). */
export const startImportFn = createServerFn({ method: "POST" }).handler(async (): Promise<ImportStatus> => {
    const res = await send("/translators/admin/import", "POST");
    return (await res.json()) as ImportStatus;
});

/** The textmap in place and its last upload (an admin). */
export const getTextmapInfoFn = createServerFn({ method: "GET" }).handler(async (): Promise<TextmapInfo> => {
    const res = await send("/translators/admin/textmap", "GET");
    return (await res.json()) as TextmapInfo;
});

export function textmapInfoQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "textmap"], queryFn: () => getTextmapInfoFn() });
}

/** Start an upload of a textmap: its id (the parts go through `/translators/textmap-upload`). */
export const startTextmapUploadFn = createServerFn({ method: "POST" })
    .inputValidator((d: { name: string; size: number }) => d)
    .handler(async ({ data }): Promise<UploadState> => {
        const res = await send("/translators/admin/textmap/uploads", "POST", data);
        return (await res.json()) as UploadState;
    });

/** The whole file came: it takes the current textmap's place and the import starts. */
export const finishTextmapUploadFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: string }) => d)
    .handler(async ({ data }): Promise<ImportStatus> => {
        const res = await send(`/translators/admin/textmap/uploads/${encodeURIComponent(data.id)}/finish`, "POST");
        return (await res.json()) as ImportStatus;
    });

/** Load the site's Russian around the section (site-ru.json) into the site's translations again (an admin). */
export const getTestEditsFn = createServerFn({ method: "GET" }).handler(async (): Promise<TestEdits> => {
    const res = await send("/translators/admin/test-edits", "GET");
    return (await res.json()) as TestEdits;
});

/** The development account's edits (Admin tab → Maintenance → Test edits). */
export function testEditsQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "test-edits"], queryFn: () => getTestEditsFn(), staleTime: 0 });
}

/** The move of the edits made before пункт 27 to their places: counts and what was left (an admin). */
export const getMovedEditsFn = createServerFn({ method: "GET" }).handler(async (): Promise<MovedEdits> => {
    const res = await send("/translators/admin/moved", "GET");
    return (await res.json()) as MovedEdits;
});

/** Admin tab → Maintenance → «Перенос правок на места». */
export function movedEditsQueryOptions() {
    return queryOptions({ queryKey: [...ADMIN_QUERY_ROOT, "moved"], queryFn: () => getMovedEditsFn(), staleTime: 0 });
}

export const deleteTestEditsFn = createServerFn({ method: "POST" })
    .inputValidator((d: { proposals: number[]; approvals: string[] }) => d)
    .handler(async ({ data }): Promise<void> => {
        await send("/translators/admin/test-edits/delete", "POST", data);
    });

export const refreshSiteTextsFn = createServerFn({ method: "POST" }).handler(async (): Promise<SiteTextsLoaded> => {
    const res = await send("/translators/admin/site-texts", "POST");
    return (await res.json()) as SiteTextsLoaded;
});

/** The tracker's statuses: «нет перевода» (no row), «в работе», «в игре». */
export type TrackerStatus = "none" | "work" | "game";

/** The public translation tracker («Прогресс перевода»): anyone reads it; `canEdit` for a translator or an admin. */
export const getTrackerFn = createServerFn({ method: "GET" }).handler(async (): Promise<TrackerData> => {
    const res = await backendFetch("/translators/tracker", { bearerToken: optionalSiteToken() });
    if (!res.ok) throw await parseError(res);
    return (await res.json()) as TrackerData;
});

export function trackerQueryOptions() {
    return queryOptions({ queryKey: [...TRANSLATORS_QUERY_ROOT, "tracker"], queryFn: () => getTrackerFn(), staleTime: 60_000 });
}

/** Set a story group's or an operator's column's status (a translator or an admin); `none` clears it. */
export const setTrackerStatusFn = createServerFn({ method: "POST" })
    .inputValidator((d: { kind: "story" | "operator"; objectId: string; columnId: string; status: TrackerStatus }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send("/translators/tracker/status", "PUT", data);
        return null;
    });

/** Add a line to «Последние изменения» (a translator or an admin). */
export const addTrackerChangeFn = createServerFn({ method: "POST" })
    .inputValidator((d: { day: string; text: string }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send("/translators/tracker/changes", "POST", data);
        return null;
    });

/** Delete a line of «Последние изменения» (a translator or an admin). */
export const deleteTrackerChangeFn = createServerFn({ method: "POST" })
    .inputValidator((d: { id: number }) => d)
    .handler(async ({ data }): Promise<null> => {
        await send(`/translators/tracker/changes/${data.id}`, "DELETE");
        return null;
    });
