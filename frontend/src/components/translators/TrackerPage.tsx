/**
 * The public translation tracker («Прогресс перевода», `/translators/progress`): the
 * story groups (the library's chapter cards) and the operators (portrait, name, the
 * columns of the team's sheet «Трекер личных дел») with a status each — «нет
 * перевода», «в работе», «в игре» — and «Последние изменения». The statuses are set
 * by hand and tied to nothing else in the section; the groups and operators come
 * from the site's data, so a new one shows with «нет перевода».
 */
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { ChevronDown, Trash2 } from "lucide-react";
import type React from "react";
import { createContext, useCallback, useContext, useId, useMemo, useState } from "react";
import { ClassIcon } from "#/components/operators/list/impl/components/Icons";
import { CLASSES } from "#/components/operators/list/impl/constants";
import { chapterNumberOf } from "#/components/story/library/impl/chapters";
import type { IReadFraction, LibGroup, LibIndex } from "#/components/story/library/impl/derive";
import { GroupCard } from "#/components/story/library/impl/GroupCard";
import { Badge } from "#/components/ui/badge";
import { Button } from "#/components/ui/button";
import { Card } from "#/components/ui/card";
import { Input } from "#/components/ui/input";
import { Label } from "#/components/ui/label";
import { LoadFailed } from "#/components/ui/load-failed";
import { Menu, MenuGroup, MenuGroupLabel, MenuPopup, MenuRadioGroup, MenuRadioItem, MenuTrigger } from "#/components/ui/menu";
import { OperatorAvatar } from "#/components/ui/operator-avatar";
import { PageHeader } from "#/components/ui/page-header";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "#/components/ui/select";
import { Skeleton } from "#/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "#/components/ui/table";
import { Tabs, TabsList, TabsPanel, TabsTab } from "#/components/ui/tabs";
import { toastManager } from "#/components/ui/toast";
import { storyIndexQueryOptions } from "#/lib/api/story";
import { useFormatters, useGamedataServer, useT } from "#/lib/i18n";
import type { TypedT } from "#/lib/i18n/messages";
import { addTrackerChangeFn, deleteTrackerChangeFn, setTrackerStatusFn, type TrackerStatus, trackerQueryOptions } from "#/lib/translators/api";
import { professionLabel } from "#/lib/utils";
import type { TrackerChange } from "#/types/generated/TrackerChange";
import type { TrackerData } from "#/types/generated/TrackerData";
import type { TrackerOperator } from "#/types/generated/TrackerOperator";
import { Hint } from "./Hint";
import { SectionLocale } from "./SectionLocale";
import { dayOf, filterOperators, type ITrackerSearch, isoDay, markKey, marksOf, subOf, TRACKER_COLUMNS, TRACKER_STATUSES, TRACKER_SUBS, type TrackerColumn, type TrackerSub, type TrackerTab, tabStatuses, tally } from "./tracker";
import type { messages } from "./translators.messages";

type T = TypedT<typeof messages>;

/** How many operators a page of the table shows before «Показать ещё». */
const OPERATORS_PAGE = 100;
/** How many lines of «Последние изменения» show before «Показать все». */
const CHANGES_SHOWN = 8;

/** A translator or an admin: the statuses are drop-downs, «Последние изменения» has its form. */
const CanEdit = createContext(false);

export function TrackerPage({ search, onSearch }: { search: ITrackerSearch; onSearch: (next: ITrackerSearch) => void }): React.ReactElement {
    return (
        <SectionLocale>
            <TrackerBody search={search} onSearch={onSearch} />
        </SectionLocale>
    );
}

function TrackerBody({ search, onSearch }: { search: ITrackerSearch; onSearch: (next: ITrackerSearch) => void }): React.ReactElement {
    const t: T = useT("translators");
    const tracker = useQuery(trackerQueryOptions());
    const index = useQuery(storyIndexQueryOptions(useGamedataServer()));
    const marks = useMemo(() => marksOf(tracker.data), [tracker.data]);
    const tab: TrackerTab = search.tab ?? "stories";
    const groupIds = useMemo(() => ((index.data as LibIndex | undefined)?.groups ?? []).filter((g) => subOf(g) !== null).map((g) => g.id), [index.data]);
    const counts = useMemo(() => (tracker.data && (tab === "operators" || index.data) ? tally(tabStatuses(tab, groupIds, tracker.data.operators, marks)) : null), [tab, groupIds, tracker.data, index.data, marks]);

    return (
        <div className="page-shell [--page-max:1800px]">
            <PageHeader className="mb-4" title={t("tracker.title")} description={t("tracker.description")} />
            {tracker.isError ? (
                <LoadFailed message={t("tracker.failed")} onRetry={() => void tracker.refetch()} />
            ) : (
                <CanEdit.Provider value={tracker.data?.canEdit ?? false}>
                    <div className="flex flex-col gap-6">
                        <Changes changes={tracker.data?.changes} t={t} />
                        {counts ? <Summary counts={counts} t={t} /> : null}
                        <Tabs value={tab} onValueChange={(v: string) => onSearch({ ...search, tab: v === "operators" ? "operators" : undefined })}>
                            <TabsList aria-label={t("tracker.tabs.label")}>
                                <TabsTab value="stories">{t("tracker.tabs.stories")}</TabsTab>
                                <TabsTab value="operators">{t("tracker.tabs.operators")}</TabsTab>
                            </TabsList>
                            <TabsPanel value="stories" className="pt-4">
                                {index.isError ? (
                                    <LoadFailed message={t("tracker.failed")} onRetry={() => void index.refetch()} />
                                ) : (
                                    <Stories index={index.data as LibIndex | undefined} data={tracker.data} marks={marks} sub={search.sub ?? "main"} onSub={(sub) => onSearch({ ...search, sub: sub === "main" ? undefined : sub })} t={t} />
                                )}
                            </TabsPanel>
                            <TabsPanel value="operators" className="pt-4">
                                <Operators data={tracker.data} marks={marks} t={t} />
                            </TabsPanel>
                        </Tabs>
                    </div>
                </CanEdit.Provider>
            )}
        </div>
    );
}

/** The badge tone of a status: «нет перевода» grey, «в работе» the warning tone, «в игре» the success tone. */
const TONE = { none: "secondary", work: "warning", game: "success" } as const;
/** The same tones as text, for the line over the tabs. */
const TEXT_TONE = { none: "text-muted-foreground", work: "text-warning-foreground", game: "text-success-foreground" } as const;
/** The line's order: what is done first. */
const SUMMARY_ORDER = ["game", "work", "none"] as const;

export function StatusBadge({ status, t }: { status: TrackerStatus; t: T }): React.ReactElement {
    return <Badge variant={TONE[status]}>{t(`tracker.status.${status}`)}</Badge>;
}

/** «В игре: N · В работе: M · Нет перевода: K» over the tabs, for the open tab, each in its status's tone. */
function Summary({ counts, t }: { counts: Record<TrackerStatus, number>; t: T }): React.ReactElement {
    return (
        <p className="flex flex-wrap items-center gap-x-2 font-medium text-sm tabular-nums">
            {SUMMARY_ORDER.map((s, i) => (
                <span key={s} className="inline-flex items-center gap-2">
                    {i > 0 ? (
                        <span aria-hidden="true" className="text-subtle-foreground">
                            ·
                        </span>
                    ) : null}
                    <span className={TEXT_TONE[s]}>{t("tracker.summary", { status: t(`tracker.status.${s}`), count: counts[s] })}</span>
                </span>
            ))}
        </p>
    );
}

/** Set a status at once on the page, then on the server; a failure puts the server's back. */
function useSetStatus(t: T) {
    const queryClient = useQueryClient();
    const key = trackerQueryOptions().queryKey;
    return useMutation({
        mutationFn: (d: { kind: "story" | "operator"; objectId: string; columnId: string; status: TrackerStatus }) => setTrackerStatusFn({ data: d }),
        onMutate: async (d) => {
            await queryClient.cancelQueries({ queryKey: key });
            queryClient.setQueryData(key, (old: TrackerData | undefined) => {
                if (!old) return old;
                const marks = old.marks.filter((m) => !(m.kind === d.kind && m.objectId === d.objectId && m.columnId === d.columnId));
                if (d.status !== "none") marks.push({ kind: d.kind, objectId: d.objectId, columnId: d.columnId, status: d.status });
                return { ...old, marks };
            });
        },
        onError: () => {
            toastManager.add({ title: t("tracker.saveFailed"), type: "error" });
            void queryClient.invalidateQueries({ queryKey: key });
        },
    });
}

/** The status: a badge; for a translator the badge is a button that opens the three. `label` names what it is the status of. */
function Status({ kind, objectId, columnId = "", status, label, t }: { kind: "story" | "operator"; objectId: string; columnId?: string; status: TrackerStatus; label: string; t: T }): React.ReactElement {
    const canEdit = useContext(CanEdit);
    const set = useSetStatus(t);
    if (!canEdit) return <StatusBadge status={status} t={t} />;
    return (
        <Menu>
            <MenuTrigger
                render={(p) => (
                    <Badge {...p} variant={TONE[status]} render={<button type="button" />} aria-label={t("tracker.statusOf", { name: label, status: t(`tracker.status.${status}`) })}>
                        {t(`tracker.status.${status}`)}
                        <ChevronDown aria-hidden="true" />
                    </Badge>
                )}
            />
            <MenuPopup align="start">
                <MenuGroup>
                    <MenuGroupLabel>{label}</MenuGroupLabel>
                    <MenuRadioGroup value={status} onValueChange={(v: string) => v !== status && set.mutate({ kind, objectId, columnId, status: v as TrackerStatus })}>
                        {TRACKER_STATUSES.map((s) => (
                            <MenuRadioItem key={s} value={s}>
                                <StatusBadge status={s} t={t} />
                            </MenuRadioItem>
                        ))}
                    </MenuRadioGroup>
                </MenuGroup>
            </MenuPopup>
        </Menu>
    );
}

/** «Последние изменения»: the date and the line, the latest first. */
function Changes({ changes, t }: { changes: readonly TrackerChange[] | undefined; t: T }): React.ReactElement {
    const f = useFormatters();
    const [all, setAll] = useState(false);
    const canEdit = useContext(CanEdit);
    const queryClient = useQueryClient();
    const refresh = () => queryClient.invalidateQueries({ queryKey: trackerQueryOptions().queryKey });
    const remove = useMutation({
        mutationFn: (id: number) => deleteTrackerChangeFn({ data: { id } }),
        onSuccess: refresh,
        onError: () => toastManager.add({ title: t("tracker.saveFailed"), type: "error" }),
    });
    const shown = all ? (changes ?? []) : (changes ?? []).slice(0, CHANGES_SHOWN);
    return (
        <section aria-labelledby="tracker-changes" className="flex flex-col gap-2">
            <h2 id="tracker-changes" className="font-semibold text-base">
                {t("tracker.changes.title")}
            </h2>
            {changes === undefined ? (
                <Skeleton className="h-16 w-full" />
            ) : changes.length === 0 ? (
                <p className="text-muted-foreground text-sm">{t("tracker.changes.empty")}</p>
            ) : (
                <ul className="flex flex-col gap-1 text-sm">
                    {shown.map((c) => (
                        <li key={c.id} className="flex gap-3">
                            <span className="w-28 shrink-0 text-muted-foreground tabular-nums">{f.calendarDay(dayOf(c.day))}</span>
                            <span className="min-w-0 flex-1 whitespace-pre-line">{c.text}</span>
                            {canEdit ? (
                                <Button variant="ghost" size="icon-xs" aria-label={t("tracker.changes.delete")} disabled={remove.isPending} onClick={() => remove.mutate(c.id)}>
                                    <Trash2 aria-hidden="true" />
                                </Button>
                            ) : null}
                        </li>
                    ))}
                </ul>
            )}
            {changes && changes.length > CHANGES_SHOWN ? (
                <Button variant="link" size="sm" className="self-start px-0" onClick={() => setAll(!all)}>
                    {all ? t("tracker.changes.fewer") : t("tracker.changes.all", { count: changes.length })}
                </Button>
            ) : null}
            {canEdit ? <AddChange onAdded={refresh} t={t} /> : null}
        </section>
    );
}

/** «Добавить запись в изменения»: a date (today by default) and a line. */
function AddChange({ onAdded, t }: { onAdded: () => Promise<unknown>; t: T }): React.ReactElement {
    const ids = { day: useId(), text: useId() };
    const [day, setDay] = useState(() => isoDay(new Date()));
    const [text, setText] = useState("");
    const add = useMutation({
        mutationFn: () => addTrackerChangeFn({ data: { day, text: text.trim() } }),
        onSuccess: async () => {
            setText("");
            await onAdded();
        },
        onError: () => toastManager.add({ title: t("tracker.saveFailed"), type: "error" }),
    });
    return (
        <form
            className="mt-1 flex flex-wrap items-end gap-3"
            onSubmit={(e) => {
                e.preventDefault();
                if (text.trim() && day) add.mutate();
            }}
        >
            <div className="flex flex-col gap-1.5">
                <Label htmlFor={ids.day}>{t("tracker.changes.day")}</Label>
                <Input id={ids.day} type="date" size="sm" value={day} required onChange={(e: React.ChangeEvent<HTMLInputElement>) => setDay(e.target.value)} />
            </div>
            <div className="flex min-w-64 flex-1 flex-col gap-1.5">
                <Label htmlFor={ids.text}>{t("tracker.changes.text")}</Label>
                <Input id={ids.text} size="sm" value={text} maxLength={500} placeholder={t("tracker.changes.placeholder")} onChange={(e: React.ChangeEvent<HTMLInputElement>) => setText(e.target.value)} />
            </div>
            <Button type="submit" size="sm" loading={add.isPending} disabled={!text.trim() || !day}>
                {t("tracker.changes.add")}
            </Button>
        </form>
    );
}

/** The Stories tab: the library's chapter cards of the sub-tab, each with its Russian name and status. */
function Stories({ index, data, marks, sub, onSub, t }: { index: LibIndex | undefined; data: TrackerData | undefined; marks: ReadonlyMap<string, TrackerStatus>; sub: TrackerSub; onSub: (sub: TrackerSub) => void; t: T }): React.ReactElement {
    const names = useMemo(() => new Map((data?.names ?? []).map((n) => [n.en, n.ru])), [data]);
    const navigate = useNavigate();
    const groups = useMemo(() => (index?.groups ?? []).filter((g) => subOf(g) !== null), [index]);
    // A card opens the chapter's first story in the site's reader.
    const open = useCallback(
        (groupId: string) => {
            const group = groups.find((g) => g.id === groupId);
            const story = group?.stories.find((s) => s.hasScript) ?? group?.stories[0];
            if (story) void navigate({ to: "/stories/$storyId", params: { storyId: story.id } });
        },
        [groups, navigate],
    );
    return (
        <Tabs value={sub} onValueChange={(v: string) => onSub(TRACKER_SUBS.find((s) => s === v) ?? "main")}>
            <TabsList variant="underline" aria-label={t("tracker.subs.label")}>
                {TRACKER_SUBS.map((s) => (
                    <TabsTab key={s} value={s}>
                        {t(`tracker.subs.${s}`)}
                    </TabsTab>
                ))}
            </TabsList>
            {TRACKER_SUBS.map((s) => (
                <TabsPanel key={s} value={s} className="pt-4">
                    {index === undefined ? (
                        <Skeleton className="h-48 w-full" />
                    ) : (
                        <div className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,26rem),1fr))] gap-4">
                            {groups
                                .filter((g) => subOf(g) === s)
                                .map((g) => (
                                    <StoryCard key={g.id} group={g} ru={names.get(g.name)} status={marks.get(markKey("story", g.id)) ?? "none"} onOpen={open} t={t} />
                                ))}
                        </div>
                    )}
                </TabsPanel>
            ))}
        </Tabs>
    );
}

/** No reading progress on the tracker's cards: the bar and the bookmark stay empty. */
function noFraction(group: LibGroup): IReadFraction {
    const total = group.stories.filter((s) => s.hasScript).length;
    return { read: 0, total, listed: group.stories.length, done: false };
}

/**
 * A wide card, 2–4 to a row by the screen's width: the chapter's picture (the library's
 * ticket, without its line of counts) on the left; on the right «Глава N: русское
 * название» (an event: the name alone), the English under it smaller, and the status.
 */
function StoryCard({ group, ru, status, onOpen, t }: { group: LibGroup; ru: string | undefined; status: TrackerStatus; onOpen: (groupId: string) => void; t: T }): React.ReactElement {
    const fraction = useMemo(() => noFraction(group), [group]);
    const chapter = chapterNumberOf(group);
    const name = ru ?? group.name;
    const caption = chapter === null ? name : t("tracker.chapterName", { n: chapter, name });
    return (
        <Card className="flex-row items-start gap-4 p-3">
            <div className="w-40 shrink-0 sm:w-56">
                <GroupCard group={group} fraction={fraction} onOpen={onOpen} hideKind drawnName={ru} noSpec />
            </div>
            <div className="flex min-w-0 flex-1 flex-col items-start gap-2 py-1">
                <span className="min-w-0">
                    <span className="block text-pretty break-words font-medium text-sm leading-snug">{caption}</span>
                    {ru && ru !== group.name ? <span className="mt-0.5 block break-words text-muted-foreground text-xs">{group.name}</span> : null}
                </span>
                <Status kind="story" objectId={group.id} status={status} label={caption} t={t} />
            </div>
        </Card>
    );
}

/** The Operators tab: the search, the status and class filters, and the table. */
function Operators({ data, marks, t }: { data: TrackerData | undefined; marks: ReadonlyMap<string, TrackerStatus>; t: T }): React.ReactElement {
    const ids = { q: useId(), status: useId(), cls: useId() };
    const [query, setQuery] = useState("");
    const [status, setStatus] = useState<TrackerStatus | "all">("all");
    const [profession, setProfession] = useState("all");
    const [shown, setShown] = useState(OPERATORS_PAGE);
    const rows = useMemo(() => filterOperators(data?.operators ?? [], marks, query, status, profession), [data, marks, query, status, profession]);
    const statusWord = (s: TrackerStatus | "all") => (s === "all" ? t("tracker.filter.anyStatus") : t(`tracker.status.${s}`));
    const classWord = (c: string) => (c === "all" ? t("tracker.filter.anyClass") : professionLabel({ profession: c }));

    return (
        <div className="flex flex-col gap-3">
            <div className="flex flex-wrap items-end gap-3">
                <div className="flex w-full flex-col gap-1.5 sm:w-64">
                    <Label htmlFor={ids.q}>{t("tracker.filter.search")}</Label>
                    <Input
                        id={ids.q}
                        type="search"
                        size="sm"
                        value={query}
                        placeholder={t("tracker.filter.searchPlaceholder")}
                        onChange={(e: React.ChangeEvent<HTMLInputElement>) => {
                            setQuery(e.target.value);
                            setShown(OPERATORS_PAGE);
                        }}
                    />
                </div>
                <div className="flex w-full flex-col gap-1.5 sm:w-48">
                    <Label htmlFor={ids.status}>{t("tracker.filter.status")}</Label>
                    <Select value={status} onValueChange={(v: string | null) => setStatus((v as TrackerStatus | "all" | null) ?? "all")}>
                        <SelectTrigger id={ids.status} size="sm">
                            <SelectValue>{() => statusWord(status)}</SelectValue>
                        </SelectTrigger>
                        <SelectContent alignItemWithTrigger={false}>
                            {(["all", ...TRACKER_STATUSES] as const).map((s) => (
                                <SelectItem key={s} value={s}>
                                    {statusWord(s)}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </div>
                <div className="flex w-full flex-col gap-1.5 sm:w-48">
                    <Label htmlFor={ids.cls}>{t("tracker.filter.class")}</Label>
                    <Select value={profession} onValueChange={(v: string | null) => setProfession(v ?? "all")}>
                        <SelectTrigger id={ids.cls} size="sm">
                            <SelectValue>{() => classWord(profession)}</SelectValue>
                        </SelectTrigger>
                        <SelectContent alignItemWithTrigger={false}>
                            <SelectItem value="all">{classWord("all")}</SelectItem>
                            {CLASSES.map((c) => (
                                <SelectItem key={c} value={c}>
                                    <span className="inline-flex items-center gap-2">
                                        <ClassIcon profession={c} size={16} />
                                        {classWord(c)}
                                    </span>
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </div>
                {data ? <span className="pb-1 text-muted-foreground text-sm">{t("tracker.filter.count", { count: rows.length })}</span> : null}
            </div>
            {data === undefined ? (
                <Skeleton className="h-96 w-full" />
            ) : (
                <>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>{t("tracker.col.operator")}</TableHead>
                                {TRACKER_COLUMNS.map((c) => (
                                    <TableHead key={c} className="text-center">
                                        {t(`tracker.col.${c}`)}
                                    </TableHead>
                                ))}
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {rows.slice(0, shown).map((op) => (
                                <OperatorRow key={op.id} op={op} marks={marks} t={t} />
                            ))}
                        </TableBody>
                    </Table>
                    {rows.length === 0 ? <p className="text-muted-foreground text-sm">{t("tracker.filter.none")}</p> : null}
                    {rows.length > shown ? (
                        <Button variant="outline" size="sm" className="self-start" onClick={() => setShown(shown + OPERATORS_PAGE)}>
                            {t("tracker.more", { count: rows.length - shown })}
                        </Button>
                    ) : null}
                </>
            )}
        </div>
    );
}

function OperatorRow({ op, marks, t }: { op: TrackerOperator; marks: ReadonlyMap<string, TrackerStatus>; t: T }): React.ReactElement {
    const name = op.nameRu ?? op.name;
    return (
        <TableRow>
            <TableCell className="py-1.5">
                <div className="flex min-w-48 items-center gap-3">
                    <div className="relative size-10 shrink-0 overflow-hidden rounded-md border border-border/50 bg-background">
                        <OperatorAvatar charId={op.id} name={name} />
                    </div>
                    <div className="flex min-w-0 flex-col">
                        <span className="truncate font-medium text-sm">{name}</span>
                        <span className="flex items-center gap-1.5 text-muted-foreground text-xs">
                            <ClassIcon profession={op.profession} size={14} className="opacity-60" />
                            <span role="img" aria-label={t("tracker.rarity", { rarity: op.rarity })}>
                                {"★".repeat(op.rarity)}
                            </span>
                            {op.nameRu && op.nameRu !== op.name ? <span className="truncate">{op.name}</span> : null}
                        </span>
                    </div>
                </div>
            </TableCell>
            {TRACKER_COLUMNS.map((c) => (
                <TableCell key={c} className="py-1.5 text-center">
                    {op.columns.includes(c) ? <Status kind="operator" objectId={op.id} columnId={c} status={marks.get(markKey("operator", op.id, c)) ?? "none"} label={`${name} · ${t(`tracker.col.${c}`)}`} t={t} /> : <Absent column={c} t={t} />}
                </TableCell>
            ))}
        </TableRow>
    );
}

/** A column the operator has nothing for: no such module, no such record. */
function Absent({ column, t }: { column: TrackerColumn; t: T }): React.ReactElement {
    const text = column.startsWith("record") ? t("tracker.absent.record") : t("tracker.absent.module");
    return (
        <Hint text={text}>
            <span className="text-subtle-foreground">
                <span aria-hidden="true">—</span>
                <span className="sr-only">{text}</span>
            </span>
        </Hint>
    );
}
