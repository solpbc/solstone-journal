# Convey

The journal's web UI. The process is `solstone-core convey`. There is no
Flask app, and `make install` does not install it.

## Architecture

`solstone-core-convey-shell` owns the shell, session gate, and app registry.
Per-app HTTP lives in `solstone-core-*-web` crates or in
`convey-shell/assets/<app>/`. See [APPS.md](APPS.md).

`/` redirects to `/app/home/` (displayed as `today`; `/app/today` and `/app/today/` permanently redirect to `/app/home/`). App surfaces live at `/app/{name}/`.

### Frontend conventions

The client-side architecture (static shell + per-app workspace fragments, the
`/api/shell` contract, initial-state endpoint conventions, rendering and
loading/error-state rules) is specified in [`CONVEY-FRONTEND.md`](CONVEY-FRONTEND.md).
Read it before touching any workspace, shell chrome, or shared client helper.

### Shell chrome

The canonical static shell has dedicated `#app-rail` and `#app-dock` slots.
`shell_boot.js` renders the grouped rail and four-slot dock from the app table
in the shell's script bundle and the served `app_names` on `/api/shell`. The
rail groups `home` (displayed as `today`) and pinned `keeps` views under `your journal`, pinned
`shape` views and `more` (`/app/more/`) under `shaping`, and pinned `runs`
views plus `rail_group` `management` (`sources`, `import`, `agents`, `network`,
`settings` by `rail_rank`) under `running`. `/app/more/` lists every served
view except more. Pins (`convey.pinned_views`, defaulting to `memories`,
`entities`, `activities`, `curation`) and seen one-time pin offers
(`convey.pin_offers_seen`) live in `config/journal.json` and are inserted on
each `/api/shell` request the same way `clock` is. `PUT /api/shell/pins`
returns `{"pinned":[...]}`, `PUT /api/shell/pin-offers` returns
`{"pin_offers_seen":[...]}`, and `GET /api/shell/badges` returns counts for
`home`, `curation`, and `import`. Facet selection belongs to the workspace that
owns it.

The badge count is kept in memory for every open page. A request takes one up to
a minute old with `Cache-Control: max-age=<seconds>`, and without it gets a new
one. Any request that changes something drops the kept count when it is over,
whether it came by the local port, the socket or a paired device. What the
command line or the journal's own work changes doesn't. A page asks again when
its count is a minute old, and sooner only for the events listed in
`static/status_pane.js`: add one there when it can change a count.

### HTTP API conventions

These conventions apply to every native app router. The browser client
`core/crates/solstone-core-convey-shell/assets/static/api.js` (`apiJson`,
`saveControl`) is the consumer side.

**Namespacing.** JSON APIs live under `/api/`: `/app/{name}/api/<resource>` for an
app, `/api/<domain>` for a core blueprint (`/api/shell`, `/api/system/status`,
…). HTML pages live at `/app/{name}/<view>` with no `/api/` infix. The
unauthenticated setup wizard lives under `/init/...`. The `/api/` infix is the
JSON-vs-HTML discriminator: never put JSON at a non-`/api/` path, never put a page
under `/api/`.

**Resources and verbs.** Model nouns; the HTTP method is the verb. `GET` is safe and
never mutates server state. `POST` creates or runs a non-idempotent action; `PUT`
replaces, `PATCH` partial-updates, `DELETE` removes. Use them rather than
overloading `POST`. Address a resource the same way on read and write (by URL id,
not by a name in the body). Reserve a verb in the path (`/pair`, `/reprocess`,
`/accept`) for genuine RPC transitions that have no clean resource mapping.

**Responses.** The HTTP status code is the success signal. The body carries the
resource, not a `{"success": true}` flag. Return the resource object on a read; a
`{"items": [...], "total": N, "next_cursor"|"offset": ...}` envelope for a
collection, never a bare top-level array; `201` plus the created resource
(including its server-assigned id) on create; `202` plus a status handle for async
work.

**Errors.** Every JSON route returns `{error, reason_code, detail}`. The HTTP
status is the success signal; `reason_code` is the machine-readable contract.
Never return a bare `"", 404`, an in-band `{"error": ...}` at HTTP 200, or raw
exception text on a JSON route. HTML page routes may render a 404 page or
plain text.

**Identity.** The actor is derived from connection access state, never from a
client-supplied field. Paired-device ingest derives `AccessBasis::LinkedDevice`
from the paired-device TLS client certificate and takes its CID from that basis,
rather than from a bearer key, header, URL, or request body. Linked-device
self-description (`GET`/`PUT` `/app/network/api/clients/self` and its `/app/link` twin)
admits only `AccessBasis::LinkedDevice` and derives the target CID from the connection.
Owner label overrides (`PATCH` `/app/network/api/clients/{cid}/label` and the `/app/link` twin)
admit `AccessBasis::Localhost` and `AccessBasis::LinkedDevice`.

**Loopback provenance.** Every loopback request is the owner
(`AccessBasis::Localhost`), so the loopback listener also checks where a request
came from. A request whose `Host` (or absolute-form target) is not `localhost`,
`127.0.0.1` or `[::1]`, with an optional numeric port, is refused with 403
`host_not_allowed`. A request that is not GET, HEAD, OPTIONS or TRACE is refused
with 403 `cross_origin_blocked` when its `Sec-Fetch-Site` is not `same-origin`,
`same-site` or `none`, or its `Origin` host is not one of those three names. A
request with neither header, such as one from the `solstone` CLI, passes. The
guard is layered in `serve_loopback` only (`loopback_guard.rs`), and acts on
`AccessBasis::Localhost` alone: the paired-device door serves the same routes
under `Host: spl.local` and is not subject to it. Anything that reaches the
loopback port through a proxy or tunnel under another name is refused.

**Pagination.** Offset/limit (max 100) or a cursor; no list endpoint returns
an unbounded full array.

**Composed reads.** Aggregate related data server-side in one named endpoint (the
shape behind `/app/home/api/pulse`, `settings` `/api/providers`, `speakers`
`/api/review`) rather than making the client fan out across many calls.

### Owner-facing errors

`reason_code` is the machine-readable contract. The owner-facing message is a
plain statement to the owner: lowercase first letter, never "I" or "we", and no
exception class names or paths. Put those specifics in `detail`.

### Adding a New App

See [APPS.md](APPS.md).
