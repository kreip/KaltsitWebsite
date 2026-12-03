/**
 * «Утвердить старый пак…» (a translator or an admin): the lines the textmap
 * has with no translation, the old pack's Russian approved as it is — for
 * this story, the whole chapter or a game section. Each line has its tick;
 * the lines with an error (glossary, tags, the player's nickname, line
 * breaks) and those someone proposed a translation of start unticked
 * (`POST /translators/approvals/old-pack`, then the batch with the variant `old`).
 */
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { PackageCheck } from "lucide-react";
import type React from "react";
import { useMemo, useState } from "react";
import { Badge } from "#/components/ui/badge";
import { Button } from "#/components/ui/button";
import { Checkbox } from "#/components/ui/checkbox";
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from "#/components/ui/dialog";
import { LoadFailed } from "#/components/ui/load-failed";
import { Radio, RadioGroup } from "#/components/ui/radio-group";
import { Skeleton } from "#/components/ui/skeleton";
import { Spinner } from "#/components/ui/spinner";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "#/components/ui/table";
import { toastManager } from "#/components/ui/toast";
import type { TypedT } from "#/lib/i18n/messages";
import { approveBatchFn, EDIT_QUERY_ROOTS, oldPackLinesFn, TRANSLATORS_QUERY_ROOT } from "#/lib/translators/api";
import type { OldPackLine } from "#/types/generated/OldPackLine";
import type { IMatchingScope } from "./ApproveMatching";
import { GamePlace } from "./PlaceWords";
import { StoryText } from "./StoryText";
import { useStoryNames } from "./storyNames";
import type { messages } from "./translators.messages";

type T = TypedT<typeof messages>;

/** The batch route takes this many at once. */
const BATCH = 5_000;

const PROSE = "whitespace-normal py-1.5 align-top leading-snug";

function keyOf(l: OldPackLine): string {
    return `${l.place.storyId}:${l.place.line}:${l.place.part}:${l.place.editKey ?? ""}`;
}

/** A story line as «Chapter › Story › №», a link; a text outside the story by its game place. */
function Where({ line, t }: { line: OldPackLine; t: T }): React.ReactElement {
    const nameOf = useStoryNames();
    if (line.at) return <GamePlace section={line.at.section} objectId={line.at.objectId} objectEn={line.at.objectEn} field={line.at.field} idx={line.at.idx} note={line.at.note} editKey={line.en} t={t} />;
    const n = nameOf(line.place.storyId);
    return n ? (
        <Link to="/translators" search={{ group: n.groupId, story: line.place.storyId }} hash={`n-${line.ord + 1}`} className="underline-offset-4 hover:underline" target="_blank" rel="noreferrer">
            {t("places.item", { group: n.group, story: n.story, n: line.ord + 1 })}
        </Link>
    ) : (
        <span>{t("places.itemBare", { story: line.place.storyId, n: line.ord + 1 })}</span>
    );
}

/** Unticked at first: an error, or someone's proposal. */
function leftOut(l: OldPackLine): boolean {
    return l.problems.length > 0 || l.hasProposals;
}

function OldPackDialog({ scopes, nickname, onClose, t }: { scopes: { label: string; scope: IMatchingScope }[]; nickname: string; onClose: () => void; t: T }): React.ReactElement {
    const [at, setAt] = useState(0);
    const scope = scopes[at]?.scope ?? scopes[0].scope;
    const queryClient = useQueryClient();
    const query = useQuery({
        queryKey: [...TRANSLATORS_QUERY_ROOT, "old-pack", scope],
        queryFn: () => oldPackLinesFn({ data: scope }),
    });
    const lines = query.data?.lines ?? [];
    // The ticks the reader changed, by line; the rest stand as they start.
    const [changed, setChanged] = useState<Map<string, boolean>>(new Map());
    const ticked = (l: OldPackLine) => changed.get(keyOf(l)) ?? !leftOut(l);
    const chosen = useMemo(() => lines.filter((l) => changed.get(keyOf(l)) ?? !leftOut(l)), [lines, changed]);
    const withErrors = lines.filter(leftOut).length;
    const approve = useMutation({
        mutationFn: async (list: readonly OldPackLine[]) => {
            let approved = 0;
            let skipped = 0;
            for (let i = 0; i < list.length; i += BATCH) {
                const r = await approveBatchFn({ data: { items: list.slice(i, i + BATCH).map((l) => ({ place: l.place, variant: "old", proposalId: null, approve: true })) } });
                approved += r.approved;
                skipped += r.skipped;
            }
            return { approved, skipped };
        },
        onSuccess: async (r) => {
            toastManager.add({ title: t("bulk.done", r), type: "success" });
            await Promise.all([...EDIT_QUERY_ROOTS, [...TRANSLATORS_QUERY_ROOT, "old-pack"]].map((queryKey) => queryClient.invalidateQueries({ queryKey: [...queryKey] })));
            onClose();
        },
        onError: () => toastManager.add({ title: t("bulk.failed"), type: "error" }),
    });
    const setAll = (on: boolean) => setChanged(new Map(lines.map((l) => [keyOf(l), on])));
    return (
        <Dialog open onOpenChange={(open) => !open && onClose()}>
            <DialogPopup className="max-w-5xl">
                <DialogHeader>
                    <DialogTitle>{query.data ? t("oldPack.title", { count: lines.length }) : t("oldPack.button")}</DialogTitle>
                    <DialogDescription>{t("oldPack.hint")}</DialogDescription>
                </DialogHeader>
                <DialogPanel className="flex flex-col gap-3">
                    {scopes.length > 1 ? (
                        <RadioGroup
                            aria-label={t("matching.scope")}
                            value={String(at)}
                            onValueChange={(v) => {
                                setAt(Number(v));
                                setChanged(new Map());
                            }}
                            className="flex flex-row flex-wrap gap-4"
                        >
                            {scopes.map((s, i) => (
                                // biome-ignore lint/a11y/noLabelWithoutControl: the kit Radio inside is the control
                                <label key={s.label} className="flex items-center gap-2 text-sm">
                                    <Radio value={String(i)} />
                                    {s.label}
                                </label>
                            ))}
                        </RadioGroup>
                    ) : null}
                    {query.isError ? (
                        <LoadFailed layout="inline" message={t("matching.load")} onRetry={() => query.refetch()} />
                    ) : !query.data ? (
                        <Skeleton className="h-40 w-full" />
                    ) : lines.length === 0 ? (
                        <p className="text-muted-foreground text-sm">{t("oldPack.none")}</p>
                    ) : (
                        <>
                            <div className="flex flex-wrap items-center gap-2 text-sm">
                                <span className="text-muted-foreground">{t("oldPack.left", { count: withErrors })}</span>
                                <Button variant="ghost" size="xs" onClick={() => setAll(true)}>
                                    {t("oldPack.tickAll")}
                                </Button>
                                <Button variant="ghost" size="xs" onClick={() => setAll(false)}>
                                    {t("oldPack.untickAll")}
                                </Button>
                            </div>
                            <div className="max-h-[55vh] overflow-y-auto">
                                <Table aria-label={t("oldPack.table")} className="wrap-anywhere text-xs">
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead className="w-8">
                                                <span className="sr-only">{t("oldPack.tick")}</span>
                                            </TableHead>
                                            <TableHead className="w-48">{t("edits.col.where")}</TableHead>
                                            <TableHead>{t("hints.old")}</TableHead>
                                            <TableHead>{t("table.en")}</TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        {lines.map((l) => (
                                            <TableRow key={keyOf(l)}>
                                                <TableCell className="py-1.5 align-top">
                                                    <Checkbox aria-label={t("oldPack.tick")} checked={ticked(l)} onCheckedChange={(v) => setChanged((prev) => new Map(prev).set(keyOf(l), v === true))} />
                                                </TableCell>
                                                <TableCell className={PROSE}>
                                                    <Where line={l} t={t} />
                                                </TableCell>
                                                <TableCell className={PROSE}>
                                                    <StoryText text={l.ru} nickname={nickname} />
                                                    {l.problems.length > 0 || l.hasProposals ? (
                                                        <span className="mt-1 flex flex-wrap gap-1">
                                                            {l.problems.map((p) => (
                                                                <Badge key={p} variant="warning" size="sm">
                                                                    {t(`problem.${p}` as "problem.glossary")}
                                                                </Badge>
                                                            ))}
                                                            {l.hasProposals ? (
                                                                <Badge variant="info" size="sm">
                                                                    {t("oldPack.proposed")}
                                                                </Badge>
                                                            ) : null}
                                                        </span>
                                                    ) : null}
                                                </TableCell>
                                                <TableCell className={`${PROSE} text-muted-foreground`}>
                                                    <StoryText text={l.en} nickname={nickname} />
                                                </TableCell>
                                            </TableRow>
                                        ))}
                                    </TableBody>
                                </Table>
                            </div>
                        </>
                    )}
                </DialogPanel>
                <DialogFooter>
                    <DialogClose render={<Button variant="ghost" />}>{t("editor.cancel")}</DialogClose>
                    <Button onClick={() => approve.mutate(chosen)} disabled={approve.isPending || chosen.length === 0}>
                        {approve.isPending ? <Spinner /> : <PackageCheck aria-hidden="true" />}
                        {t("matching.confirm", { count: chosen.length })}
                    </Button>
                </DialogFooter>
            </DialogPopup>
        </Dialog>
    );
}

/** The button and its dialog (a translator or an admin: the caller checks). The first scope is the default. */
export function ApproveOldPack({ scopes, nickname, t }: { scopes: { label: string; scope: IMatchingScope }[]; nickname: string; t: T }): React.ReactElement {
    const [open, setOpen] = useState(false);
    return (
        <>
            <Button variant="outline" size="sm" onClick={() => setOpen(true)}>
                <PackageCheck aria-hidden="true" />
                {t("oldPack.button")}
            </Button>
            {open ? <OldPackDialog scopes={scopes} nickname={nickname} onClose={() => setOpen(false)} t={t} /> : null}
        </>
    );
}
