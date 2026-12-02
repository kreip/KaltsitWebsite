import { createFileRoute, useNavigate } from "@tanstack/react-router";
import type React from "react";
import { TrackerPage } from "#/components/translators/TrackerPage";
import { type ITrackerSearch, TRACKER_SUBS } from "#/components/translators/tracker";
import { RouteError } from "#/components/ui/route-error";
import { storyIndexQueryOptions } from "#/lib/api/story";
import { seo } from "#/lib/seo";
import { trackerQueryOptions } from "#/lib/translators/api";
import { translatorsHeadT } from "#/lib/translators/meta";

/** The public translation tracker («Прогресс перевода»): anyone, signed in or not. */
export const Route = createFileRoute("/translators_/progress")({
    component: RouteComponent,
    errorComponent: RouteError,
    validateSearch: (search: Record<string, unknown>): ITrackerSearch => {
        const out: ITrackerSearch = {};
        if (search.tab === "operators") out.tab = "operators";
        const sub = TRACKER_SUBS.find((s) => s === search.sub);
        if (sub && sub !== "main") out.sub = sub;
        return out;
    },
    loader: async ({ context }) => {
        // Prefetched for the first paint; a failure shows on the page (its retry), never as the route's error.
        await Promise.all([context.queryClient.prefetchQuery(trackerQueryOptions()), context.queryClient.prefetchQuery(storyIndexQueryOptions(context.i18n.gamedataServer))]);
    },
    head: ({ match }) => {
        const t = translatorsHeadT(match.context.i18n);
        const { meta, links } = seo({ title: t("tracker.meta.title"), description: t("tracker.meta.description"), path: "/translators/progress", locale: match.context.i18n?.locale });
        return {
            meta: [{ charSet: "utf-8" }, { name: "viewport", content: "width=device-width, initial-scale=1" }, ...meta],
            links,
        };
    },
});

function RouteComponent(): React.ReactElement {
    const search = Route.useSearch();
    const navigate = useNavigate({ from: "/translators/progress" });
    return <TrackerPage search={search} onSearch={(next) => navigate({ search: next, replace: true, resetScroll: false })} />;
}
