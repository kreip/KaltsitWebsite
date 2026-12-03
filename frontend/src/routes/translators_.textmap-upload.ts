/**
 * `PUT /translators/textmap-upload?id=…&offset=…`: one part (up to 8 MiB) of a
 * textmap an admin uploads on the Admin tab, passed on to the backend as raw
 * bytes with the site's sign-in cookie. A server route rather than a server
 * function: the bytes stay bytes, never a JSON string. The backend answers an
 * admin only.
 */
import { createFileRoute } from "@tanstack/react-router";
import { backendFetch } from "#/lib/fetch";

function cookie(request: Request, name: string): string | undefined {
    for (const part of (request.headers.get("cookie") ?? "").split(";")) {
        const [k, ...v] = part.trim().split("=");
        if (k === name) return decodeURIComponent(v.join("="));
    }
    return undefined;
}

export const Route = createFileRoute("/translators_/textmap-upload")({
    server: {
        handlers: {
            PUT: async ({ request }) => {
                const url = new URL(request.url);
                const id = (url.searchParams.get("id") ?? "").replace(/[^0-9a-f]/g, "");
                const offset = Number(url.searchParams.get("offset") ?? "");
                if (!id || !Number.isSafeInteger(offset) || offset < 0) return new Response("Bad upload", { status: 400 });
                const res = await backendFetch(`/translators/admin/textmap/uploads/${id}?offset=${offset}`, {
                    method: "PUT",
                    body: await request.arrayBuffer(),
                    headers: { "Content-Type": "application/octet-stream" },
                    bearerToken: cookie(request, "site_token"),
                });
                return new Response(await res.text(), { status: res.status, headers: { "Content-Type": res.headers.get("content-type") ?? "text/plain", "Cache-Control": "no-store" } });
            },
        },
    },
});
