/**
 * THE TRANSLATORS' SECTION (`/translators`), for members of the team only
 * (`translators.members`); anyone else sees "No access" and no data.
 *
 * Story tab: pick a chapter and a story, read its lines as Russian as the game
 * shows it now | English | Chinese, with the glossary's terms, the
 * translators' variants (translatorVariants.ts) and the machine's. Search tab: every text of the game (SearchTab.tsx).
 * Game sections tab: the texts outside the story, an object at a time
 * (SectionsTab.tsx).
 * Glossary tab: the team's whole glossary and the terms suggested for it.
 * A word selected in any table opens a small menu (SelectionMenu.tsx). The chapter list
 * is the story library's own index; the lines come from the section's import
 * (`/api/translators`).
 */
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { BookCheck, BookOpen, Eye, Languages, NotebookPen } from "lucide-react";
import type React from "react";
import { useContext, useId, useMemo } from "react";
import { Alert, AlertAction, AlertDescription, AlertTitle } from "#/components/ui/alert";
import { Button } from "#/components/ui/button";
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from "#/components/ui/collapsible";
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from "#/components/ui/combobox";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from "#/components/ui/empty";
import { Label } from "#/components/ui/label";
import { LoadFailed } from "#/components/ui/load-failed";
import { Meter } from "#/components/ui/meter";
import { PageHeader } from "#/components/ui/page-header";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "#/components/ui/select";
import { Skeleton } from "#/components/ui/skeleton";
import { Spinner } from "#/components/ui/spinner";
import { Tabs, TabsList, TabsPanel, TabsTab } from "#/components/ui/tabs";
import { toastManager } from "#/components/ui/toast";
import { Toggle as KitToggle } from "#/components/ui/toggle";
import { storyIndexQueryOptions, storyQueryOptions } from "#/lib/api/story";
import { useFormatters, useLocale, useT } from "#/lib/i18n";
import type { TypedT } from "#/lib/i18n/messages";
import { storyLabel } from "#/lib/story/book/book";
import { charactersQueryOptions, cnOnlyQueryOptions, progressQueryOptions, requestAccessFn, setStoryReadFn, tmOnlyQueryOptions, translatorLinesQueryOptions, translatorsMeQueryOptions } from "#/lib/translators/api";
import type { CnOnlyStory } from "#/types/generated/CnOnlyStory";
import type { StoryRead } from "#/types/generated/StoryRead";
import type { TmOnlyStory } from "#/types/generated/TmOnlyStory";
import type { TranslatorsMe } from "#/types/generated/TranslatorsMe";
import { AdminTab } from "./AdminTab";
import { ApproveMatching } from "./ApproveMatching";
import { ApproveOldPack } from "./ApproveOldPack";
import { GlossaryTab } from "./GlossaryTab";
import { isAdmin, isLead, TONE, Toned, useEditMutation } from "./LineEdits";
import { LinesTable } from "./LinesTable";
import { MyEditsTab } from "./MyEditsTab";
import { OpenAll } from "./openRows";
import { type SearchSection, type SearchStatus, SearchTab } from "./SearchTab";
import { SectionLocale } from "./SectionLocale";
import { type GameSection, SectionsTab } from "./SectionsTab";
import { SelectionMenu } from "./SelectionMenu";
import { charBase } from "./service";
import { entryLabel, groupLabel, useRename } from "./storyNames";
import type { messages } from "./translators.messages";
import { translatorName } from "./translatorVariants";
import { useScrollToRow } from "./useScrollToRow";
import { GameOnly, Guest, ViewMenu, viewOf } from "./ViewMenu";
import { WordReplaceHost } from "./WordReplace";

type T = TypedT<typeof messages>;

export type TranslatorsTab = "story" | "search" | "sections" | "glossary" | "edits" | "admin";

export interface ITranslatorsSearch {
    tab?: TranslatorsTab;
    group?: string;
    story?: string;
    cn?: boolean;
    /** Script line numbers and stage commands between the lines. */
    service?: boolean;
    /** Only `false` is kept: the variants show by default. */
    variants?: false;
    /** Compare: proposals as their changes against the text one step back. */
    diff?: boolean;
    /** Only as in the game: the game's text (and the English), nothing else. */
    game?: boolean;
    /** View: every line opened (openRows.tsx), as before. */
    open?: boolean;
    /** Search: the text looked for, whole words only, the section and the state. */
    q?: string;
    whole?: boolean;
    section?: SearchSection;
    status?: SearchStatus;
    /** Game sections: the section and the object. */
    sec?: GameSection;
    obj?: string;
    /** Glossary: the text looked for. */
    gq?: string;
}

interface IGroupItem {
    id: string;
    /** In the section's language (the game's Russian when there is one). */
    label: string;
    /** In English, shown small and searched too. */
    en: string;
    kind: string;
    progress: IProgress;
}

/** A story only the CN client has, as the picker names it: its code and its Russian name (arktr's), else the Chinese. */
function cnStoryLabel(s: CnOnlyStory): string {
    return [s.code, s.nameRu ?? s.nameCn].filter(Boolean).join(" ");
}

/** Search folding: any case, ё = е. */
function fold(s: string): string {
    return s.toLowerCase().replaceAll("ё", "е");
}

interface ILinesProps {
    storyId: string;
    title: string;
    showCn: boolean;
    showService: boolean;
    showVariants: boolean;
    showDiff: boolean;
    /** A story only the CN client has: no English, no service rows, the Chinese always shown. */
    cnOnly?: boolean;
    t: T;
}

interface IProgress {
    total: number;
    approved: number;
    waiting: number;
    outdated: number;
}

const NO_PROGRESS: IProgress = { total: 0, approved: 0, waiting: 0, outdated: 0 };

function addProgress(a: IProgress, b: IProgress): IProgress {
    return { total: a.total + b.total, approved: a.approved + b.approved, waiting: a.waiting + b.waiting, outdated: a.outdated + b.outdated };
}

/** Every story's progress by id, from one request shared by the pickers and the table. */
function useProgress(): Map<string, IProgress> {
    const query = useQuery(progressQueryOptions());
    return useMemo(() => new Map((query.data ?? []).map((p) => [p.storyId, p])), [query.data]);
}

/** "12 % checked · 3 waiting · 1 outdated", only once something happened. */
function ProgressShort({ p, t }: { p: IProgress; t: T }): React.ReactElement | null {
    const f = useFormatters();
    if (p.approved + p.waiting + p.outdated === 0) return null;
    return <span className="truncate text-subtle-foreground text-xs">{t("progress.short", { checked: f.percent(p.total ? p.approved / p.total : 0), waiting: f.number(p.waiting), outdated: f.number(p.outdated) })}</span>;
}

/** The story's progress and who read it, with my "I have read this scene". */
function StoryStatus({ storyId, reads, me, t }: { storyId: string; reads: readonly StoryRead[]; me: TranslatorsMe; t: T }): React.ReactElement {
    const f = useFormatters();
    const p = useProgress().get(storyId) ?? NO_PROGRESS;
    const mine = reads.some((r) => r.by.id === me.userId);
    const mark = useEditMutation((read: boolean) => setStoryReadFn({ data: { storyId, read } }), t("read.failed"));
    const share = p.total ? p.approved / p.total : 0;
    return (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
            <KitToggle size="sm" variant="outline" pressed={mine} onPressedChange={(read: boolean) => mark.mutate(read)} disabled={mark.isPending}>
                <BookCheck aria-hidden="true" />
                {t("read.button")}
            </KitToggle>
            {reads.length > 0 ? <span className="text-muted-foreground text-xs">{t("read.by", { names: reads.map((r) => t("read.item", { name: r.by.name, date: f.date(r.at * 1000, { dateStyle: "medium" }) })).join(", ") })}</span> : null}
            <span className="flex items-center gap-2">
                <Meter value={share * 100} aria-label={t("progress.label")} className="w-32" />
                <span className="text-subtle-foreground text-xs">{t("progress.summary", { checked: f.percent(share), waiting: f.number(p.waiting), outdated: f.number(p.outdated) })}</span>
            </span>
        </div>
    );
}

/** A translator's footnotes to the chapter (arktr brings Sova's), folded above the table, each under its author's name. */
function TranslatorNotes({ notes, t }: { notes: readonly string[]; t: T }): React.ReactElement | null {
    const locale = useLocale();
    if (notes.length === 0) return null;
    return (
        <Collapsible>
            <CollapsibleTrigger render={<Button variant="ghost" size="sm" />}>
                <NotebookPen aria-hidden="true" />
                {t("translatorNotes.title", { count: notes.length })}
            </CollapsibleTrigger>
            <CollapsiblePanel className="flex flex-col gap-2 pt-2">
                {notes.map((n) => (
                    <Toned key={n} tone={TONE.note} label={t("translatorNotes.author", { name: translatorName("sova", locale) })}>
                        {n}
                    </Toned>
                ))}
            </CollapsiblePanel>
        </Collapsible>
    );
}

function Lines({ storyId, title, showCn, showService, showVariants, showDiff, cnOnly = false, t }: ILinesProps): React.ReactElement {
    const query = useQuery(translatorLinesQueryOptions(storyId));
    const me = useQuery(translatorsMeQueryOptions());
    // The stage commands come from the site's own parse of the EN script; the sprites' names from the import.
    const script = useQuery({ ...storyQueryOptions(storyId, "en"), enabled: showService && !cnOnly });
    const chars = useQuery({ ...charactersQueryOptions(), enabled: showService });
    const locale = useLocale();
    useScrollToRow(Boolean(query.data && me.data));
    const nameOf = useMemo(() => {
        const byId = new Map((chars.data ?? []).map((c) => [c.charId, c]));
        return (id: string) => {
            const c = byId.get(charBase(id));
            if (!c) return charBase(id);
            const name = locale === "ru" ? (c.nameRu ?? c.nameEn) : c.nameEn;
            return c.guessed ? t("service.guessed", { name }) : name;
        };
    }, [chars.data, locale, t]);
    if (query.isError) return <LoadFailed message={t("load.lines")} onRetry={() => query.refetch()} />;
    if (!query.data || !me.data) return <Skeleton className="h-96 w-full rounded-2xl" />;
    const { lines, importedAt, edits, outdated, sovaNotes, reads } = query.data;
    const nickname = me.data.nickname ?? t("nickname.fallback");
    if (importedAt === null)
        return (
            <Empty>
                <EmptyHeader>
                    <EmptyTitle>{t("empty.notImported")}</EmptyTitle>
                </EmptyHeader>
            </Empty>
        );
    if (lines.length === 0)
        return (
            <Empty>
                <EmptyHeader>
                    <EmptyTitle>{t("empty.noLines")}</EmptyTitle>
                </EmptyHeader>
            </Empty>
        );
    const withRu = lines.filter((l) => l.ruGame).length;
    return (
        <div className="flex flex-col gap-2">
            <p className="text-subtle-foreground text-xs">{t("table.summary", { count: lines.length, ru: withRu })}</p>
            {me.data.member ? <StoryStatus storyId={storyId} reads={reads} me={me.data} t={t} /> : null}
            <TranslatorNotes notes={sovaNotes} t={t} />
            {cnOnly ? (
                <Alert variant="info">
                    <Languages aria-hidden="true" />
                    <AlertTitle>{t("cnOnly.title")}</AlertTitle>
                    <AlertDescription>{t("cnOnly.description")}</AlertDescription>
                </Alert>
            ) : null}
            <LinesTable
                storyId={storyId}
                lines={lines}
                edits={edits}
                outdated={outdated}
                me={me.data}
                label={t("table.label", { story: title })}
                showCn={showCn || cnOnly}
                showVariants={showVariants}
                showDiff={showDiff}
                commands={showService && !cnOnly ? (script.data?.commands ?? null) : null}
                nameOf={nameOf}
                nickname={nickname}
            />
        </div>
    );
}

interface ISearchProps {
    search: ITranslatorsSearch;
    onSearch: (next: ITranslatorsSearch) => void;
}

function StoryTab({ search, onSearch }: ISearchProps): React.ReactElement {
    const t: T = useT("translators");
    const me = useQuery(translatorsMeQueryOptions());
    const ids = { chapter: useId(), story: useId() };
    const index = useQuery(storyIndexQueryOptions("en"));

    const groups = index.data?.groups ?? [];
    const rename = useRename();
    const progress = useProgress();
    // The stories only the CN client has: a group of their own after the library's, «Только в китайской версии».
    const cnOnly = useQuery(cnOnlyQueryOptions());
    const cnGroups = useMemo(() => {
        const by = new Map<string, CnOnlyStory[]>();
        for (const st of cnOnly.data ?? []) by.set(st.groupId, [...(by.get(st.groupId) ?? []), st]);
        return by;
    }, [cnOnly.data]);
    // The textmap's stories the library lacks (Integrated Strategies, April Fools…): groups of their own after those.
    const tmOnly = useQuery(tmOnlyQueryOptions());
    const tmGroups = useMemo(() => {
        const by = new Map<string, TmOnlyStory[]>();
        for (const st of tmOnly.data ?? []) by.set(st.groupId, [...(by.get(st.groupId) ?? []), st]);
        return by;
    }, [tmOnly.data]);
    const items: IGroupItem[] = useMemo(
        () => [
            ...groups.map((g) => ({ id: g.id, label: groupLabel(g, rename), en: groupLabel(g), kind: g.category, progress: g.stories.reduce((acc, st) => addProgress(acc, progress.get(st.id) ?? NO_PROGRESS), NO_PROGRESS) })),
            ...[...cnGroups].map(([id, list]) => ({ id, label: list[0].groupRu ?? list[0].groupCn, en: list[0].groupCn, kind: "cnOnly", progress: list.reduce((acc, st) => addProgress(acc, progress.get(st.storyId) ?? NO_PROGRESS), NO_PROGRESS) })),
            ...[...tmGroups].map(([id, list]) => ({ id, label: list[0].groupRu, en: list[0].groupEn, kind: "tmOnly", progress: list.reduce((acc, st) => addProgress(acc, progress.get(st.storyId) ?? NO_PROGRESS), NO_PROGRESS) })),
        ],
        [groups, cnGroups, tmGroups, rename, progress],
    );
    const group = groups.find((g) => g.id === search.group) ?? null;
    const cnGroup = group ? null : (cnGroups.get(search.group ?? "") ?? null);
    const cnStory = cnGroup?.find((s) => s.storyId === search.story) ?? null;
    const tmGroup = group || cnGroup ? null : (tmGroups.get(search.group ?? "") ?? null);
    const tmStory = tmGroup?.find((s) => s.storyId === search.story) ?? null;
    const groupItem = items.find((i) => i.id === search.group) ?? null;
    const stories = useMemo(() => (group ? [...group.stories].sort((a, b) => a.sort - b.sort) : []), [group]);
    const story = stories.find((s) => s.id === search.story) ?? null;
    const view = viewOf(search);
    const showCn = view.cn;
    const showService = view.service;
    const showVariants = view.variants;
    const showDiff = view.diff;

    return (
        <>
            {index.isError ? (
                <LoadFailed message={t("load.index")} onRetry={() => index.refetch()} />
            ) : (
                <div className="flex flex-wrap items-end gap-4">
                    <div className="flex w-full flex-col gap-1.5 sm:w-80">
                        <Label htmlFor={ids.chapter}>{t("picker.chapter")}</Label>
                        <Combobox<IGroupItem, false>
                            items={items}
                            value={groupItem}
                            onValueChange={(v) => v && onSearch({ ...search, group: v.id, story: undefined })}
                            itemToStringLabel={(i) => i.label}
                            itemToStringValue={(i) => i.id}
                            filter={(i: IGroupItem, q: string) => fold(`${i.label} ${i.en}`).includes(fold(q.trim()))}
                        >
                            <ComboboxInput id={ids.chapter} placeholder={t("picker.chapterPlaceholder", { count: items.length })} disabled={!index.data} />
                            <ComboboxPopup>
                                <ComboboxEmpty>{t("picker.chapterEmpty")}</ComboboxEmpty>
                                <ComboboxList>
                                    {(item: IGroupItem) => (
                                        <ComboboxItem key={item.id} value={item}>
                                            <span className="flex min-w-0 flex-col">
                                                <span className="truncate">{item.label}</span>
                                                <span className="truncate text-subtle-foreground text-xs">
                                                    {item.en !== item.label ? `${item.en} · ` : ""}
                                                    {t(`category.${item.kind}` as "category.main")}
                                                </span>
                                                <ProgressShort p={item.progress} t={t} />
                                            </span>
                                        </ComboboxItem>
                                    )}
                                </ComboboxList>
                            </ComboboxPopup>
                        </Combobox>
                    </div>

                    {tmGroup ? (
                        <div className="flex w-full flex-col gap-1.5 sm:w-80">
                            <Label htmlFor={ids.story}>{t("picker.story")}</Label>
                            <Select value={tmStory?.storyId ?? null} onValueChange={(v: string | null) => v && onSearch({ ...search, story: v })}>
                                <SelectTrigger id={ids.story}>
                                    <SelectValue placeholder={t("picker.storyPlaceholder")}>{() => tmStory?.name ?? t("picker.storyPlaceholder")}</SelectValue>
                                </SelectTrigger>
                                <SelectContent>
                                    {tmGroup.map((s) => (
                                        <SelectItem key={s.storyId} value={s.storyId}>
                                            <span className="flex min-w-0 flex-col">
                                                <span className="truncate">{s.name}</span>
                                                <span className="truncate text-subtle-foreground text-xs">{s.path}</span>
                                                <ProgressShort p={progress.get(s.storyId) ?? NO_PROGRESS} t={t} />
                                            </span>
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </div>
                    ) : cnGroup ? (
                        <div className="flex w-full flex-col gap-1.5 sm:w-80">
                            <Label htmlFor={ids.story}>{t("picker.story")}</Label>
                            <Select value={cnStory?.storyId ?? null} onValueChange={(v: string | null) => v && onSearch({ ...search, story: v })}>
                                <SelectTrigger id={ids.story}>
                                    <SelectValue placeholder={t("picker.storyPlaceholder")}>{() => (cnStory ? cnStoryLabel(cnStory) : t("picker.storyPlaceholder"))}</SelectValue>
                                </SelectTrigger>
                                <SelectContent>
                                    {cnGroup.map((s) => (
                                        <SelectItem key={s.storyId} value={s.storyId}>
                                            <span className="flex min-w-0 flex-col">
                                                <span className="truncate">
                                                    {cnStoryLabel(s)}
                                                    {s.avgTag ? <span className="text-subtle-foreground"> · {s.avgTag}</span> : null}
                                                </span>
                                                {s.nameRu ? <span className="truncate text-subtle-foreground text-xs">{s.nameCn}</span> : null}
                                                <ProgressShort p={progress.get(s.storyId) ?? NO_PROGRESS} t={t} />
                                            </span>
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </div>
                    ) : (
                        <div className="flex w-full flex-col gap-1.5 sm:w-80">
                            <Label htmlFor={ids.story}>{t("picker.story")}</Label>
                            <Select value={story?.id ?? null} onValueChange={(v: string | null) => v && onSearch({ ...search, story: v })} disabled={!group}>
                                <SelectTrigger id={ids.story}>
                                    <SelectValue placeholder={t("picker.storyPlaceholder")}>{() => (story ? entryLabel(story, rename) : t("picker.storyPlaceholder"))}</SelectValue>
                                </SelectTrigger>
                                <SelectContent>
                                    {stories.map((s) => (
                                        <SelectItem key={s.id} value={s.id}>
                                            <span className="flex min-w-0 flex-col">
                                                <span className="truncate">
                                                    {entryLabel(s, rename)}
                                                    {s.avgTag ? <span className="text-subtle-foreground"> · {rename(s.avgTag)}</span> : null}
                                                </span>
                                                {rename(s.name) !== s.name ? <span className="truncate text-subtle-foreground text-xs">{storyLabel(s)}</span> : null}
                                                <ProgressShort p={progress.get(s.id) ?? NO_PROGRESS} t={t} />
                                            </span>
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </div>
                    )}

                    <ViewMenu search={search} onSearch={onSearch} story />

                    {group && me.data && isLead(me.data) ? (
                        <ApproveMatching scopes={[...(story ? [{ label: t("matching.story"), scope: { storyIds: [story.id], section: null } }] : []), { label: t("matching.chapter"), scope: { storyIds: group.stories.map((s) => s.id), section: null } }]} nickname={me.data.nickname ?? t("nickname.fallback")} t={t} />
                    ) : null}

                    {/* The old pack where the textmap has no translation: this story or the whole chapter (a library's, or the textmap's own). */}
                    {(group || tmGroup) && me.data && isLead(me.data) ? (
                        <ApproveOldPack
                            scopes={[
                                ...(story || tmStory ? [{ label: t("matching.story"), scope: { storyIds: [story?.id ?? tmStory?.storyId ?? ""], section: null } }] : []),
                                { label: t("matching.chapter"), scope: { storyIds: group ? group.stories.map((s) => s.id) : (tmGroup ?? []).map((s) => s.storyId), section: null } },
                            ]}
                            nickname={me.data.nickname ?? t("nickname.fallback")}
                            t={t}
                        />
                    ) : null}

                    {story && group ? (
                        <Button variant="ghost" size="sm" render={<Link to="/translators/book" search={{ group: group.id, story: story.id }} />}>
                            <BookOpen />
                            {t("book.open")}
                        </Button>
                    ) : null}
                </div>
            )}

            {story ? (
                <Lines storyId={story.id} title={entryLabel(story, rename)} showCn={showCn} showService={showService} showVariants={showVariants} showDiff={showDiff} t={t} />
            ) : tmStory ? (
                <Lines storyId={tmStory.storyId} title={tmStory.name} showCn={showCn} showService={false} showVariants={showVariants} showDiff={showDiff} t={t} />
            ) : cnStory ? (
                <Lines storyId={cnStory.storyId} title={cnStoryLabel(cnStory)} showCn={showCn} showService={false} showVariants={showVariants} showDiff={showDiff} cnOnly t={t} />
            ) : (
                <Empty>
                    <EmptyHeader>
                        <EmptyTitle>{t("empty.choose")}</EmptyTitle>
                    </EmptyHeader>
                </Empty>
            )}
        </>
    );
}

/** "No access" for anyone outside the team: a signed-in user may request access; the development sign-in when it is switched on. */
export function NoAccess({ me }: { me: TranslatorsMe }): React.ReactElement {
    const t: T = useT("translators");
    const queryClient = useQueryClient();
    const ask = useMutation({
        mutationFn: () => requestAccessFn({ data: { note: "" } }),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: translatorsMeQueryOptions().queryKey }),
        onError: () => toastManager.add({ title: t("access.requestFailed"), type: "error" }),
    });
    return (
        <Empty>
            <EmptyHeader>
                <EmptyTitle>{t("access.title")}</EmptyTitle>
                <EmptyDescription>{me.signedIn ? (me.accessRequested ? t("access.requested") : t("access.signedIn")) : t("access.description")}</EmptyDescription>
            </EmptyHeader>
            {(me.signedIn && !me.accessRequested) || me.devLogin ? (
                <EmptyContent>
                    {me.signedIn && !me.accessRequested ? (
                        <Button size="sm" onClick={() => ask.mutate()} disabled={ask.isPending}>
                            {ask.isPending ? <Spinner /> : null}
                            {t("access.request")}
                        </Button>
                    ) : null}
                    {me.devLogin ? (
                        <Button variant="outline" size="sm" render={<Link to="/translators/dev-login" />}>
                            {t("devLogin.link")}
                        </Button>
                    ) : null}
                </EmptyContent>
            ) : null}
        </Empty>
    );
}

/** Renders `children` for a member of the section only: a skeleton while checking, else "No access". */
export function MembersOnly({ children }: { children: React.ReactNode }): React.ReactElement {
    const t: T = useT("translators");
    const me = useQuery(translatorsMeQueryOptions());
    if (me.isError) return <LoadFailed message={t("load.access")} onRetry={() => me.refetch()} />;
    if (!me.data) return <Skeleton className="h-64 w-full rounded-2xl" />;
    if (!me.data.member) return <NoAccess me={me.data} />;
    return <>{children}</>;
}

/**
 * Renders `children` for any signed-in reader: a member, or a user outside the team, who reads the game's texts
 * only (`Guest`, "Only as in the game" always on; the backend leaves the rest out). Signed out: "No access".
 */
export function ReadersOnly({ children }: { children: React.ReactNode }): React.ReactElement {
    const t: T = useT("translators");
    const me = useQuery(translatorsMeQueryOptions());
    if (me.isError) return <LoadFailed message={t("load.access")} onRetry={() => me.refetch()} />;
    if (!me.data) return <Skeleton className="h-64 w-full rounded-2xl" />;
    if (!me.data.member && !me.data.signedIn) return <NoAccess me={me.data} />;
    return <Guest.Provider value={!me.data.member}>{children}</Guest.Provider>;
}

/** Above the section for a reader outside the team: read only, and "Request access" (or that the request waits). */
function GuestBanner({ me }: { me: TranslatorsMe }): React.ReactElement {
    const t: T = useT("translators");
    const queryClient = useQueryClient();
    const ask = useMutation({
        mutationFn: () => requestAccessFn({ data: { note: "" } }),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: translatorsMeQueryOptions().queryKey }),
        onError: () => toastManager.add({ title: t("access.requestFailed"), type: "error" }),
    });
    return (
        <Alert variant="info">
            <Eye aria-hidden="true" />
            <AlertTitle>{t("guest.title")}</AlertTitle>
            <AlertDescription>{me.accessRequested ? t("access.requested") : t("guest.description")}</AlertDescription>
            <AlertAction>
                <Button size="sm" onClick={() => ask.mutate()} disabled={me.accessRequested || ask.isPending}>
                    {ask.isPending ? <Spinner /> : null}
                    {me.accessRequested ? t("guest.requested") : t("access.request")}
                </Button>
            </AlertAction>
        </Alert>
    );
}

export function TranslatorsPage(props: ISearchProps): React.ReactElement {
    return (
        <SectionLocale>
            <Page {...props} />
        </SectionLocale>
    );
}

function Page({ search, onSearch }: ISearchProps): React.ReactElement {
    const t: T = useT("translators");
    return (
        <div className="page-shell flex flex-col gap-6">
            <PageHeader title={t("page.title")} />
            <ReadersOnly>
                <MemberTabs search={search} onSearch={onSearch} />
            </ReadersOnly>
        </div>
    );
}

/** The tabs a reader outside the team sees: the game's texts. */
const GUEST_TABS: readonly TranslatorsTab[] = ["story", "search", "sections"];

function MemberTabs({ search: asked, onSearch }: ISearchProps): React.ReactElement {
    const t: T = useT("translators");
    const me = useQuery(translatorsMeQueryOptions());
    const guest = useContext(Guest);
    // A reader outside the team: "Only as in the game" always.
    const search = guest ? { ...asked, game: true } : asked;
    const admin = me.data ? isAdmin(me.data) : false;
    const wanted = search.tab ?? "story";
    const tab: TranslatorsTab = (wanted === "admin" && !admin) || (guest && !GUEST_TABS.includes(wanted)) ? "story" : wanted;
    return (
        <>
            {guest && me.data ? <GuestBanner me={me.data} /> : null}
            <GameOnly.Provider value={search.game === true}>
                <OpenAll.Provider value={search.open === true}>
                    <WordReplaceHost>
                        <Tabs value={tab} onValueChange={(v: string) => onSearch({ ...search, tab: v === "story" ? undefined : (v as TranslatorsTab) })}>
                            <TabsList aria-label={t("tabs.label")}>
                                <TabsTab value="story">{t("tabs.story")}</TabsTab>
                                <TabsTab value="search">{t("tabs.search")}</TabsTab>
                                <TabsTab value="sections">{t("tabs.sections")}</TabsTab>
                                {guest ? null : <TabsTab value="glossary">{t("tabs.glossary")}</TabsTab>}
                                {guest ? null : <TabsTab value="edits">{t("tabs.edits")}</TabsTab>}
                                {admin ? <TabsTab value="admin">{t("tabs.admin")}</TabsTab> : null}
                            </TabsList>
                            <TabsPanel value="story" className="flex flex-col gap-6 pt-4">
                                <StoryTab search={search} onSearch={onSearch} />
                            </TabsPanel>
                            <TabsPanel value="search" className="flex flex-col gap-6 pt-4">
                                <SearchTab search={search} onSearch={onSearch} />
                            </TabsPanel>
                            <TabsPanel value="sections" className="flex flex-col gap-6 pt-4">
                                <SectionsTab search={search} onSearch={onSearch} />
                            </TabsPanel>
                            {guest ? null : (
                                <>
                                    <TabsPanel value="glossary" className="flex flex-col gap-6 pt-4">
                                        <GlossaryTab query={search.gq ?? ""} onQuery={(gq) => onSearch({ ...search, gq: gq || undefined })} />
                                    </TabsPanel>
                                    <TabsPanel value="edits" className="flex flex-col gap-6 pt-4">
                                        <MyEditsTab />
                                    </TabsPanel>
                                </>
                            )}
                            {admin && me.data ? (
                                <TabsPanel value="admin" className="flex flex-col gap-6 pt-4">
                                    <AdminTab me={me.data} />
                                </TabsPanel>
                            ) : null}
                        </Tabs>
                    </WordReplaceHost>
                </OpenAll.Provider>
            </GameOnly.Provider>
            {/* A word selected in any table: find it everywhere, in the glossary, or suggest it for the glossary. The other tabs keep their place in the address. */}
            <SelectionMenu onFind={(q) => onSearch({ ...search, tab: "search", q, whole: undefined, section: undefined, status: undefined })} onGlossary={guest ? undefined : (gq) => onSearch({ ...search, tab: "glossary", gq })} />
        </>
    );
}
