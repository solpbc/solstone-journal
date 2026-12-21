# MCP authorization for the journal

Owners give agents access to their journal, on the same computer,
over a private network, through solstone.me, or at an owner-operated hostname.
The remote routes serve internet clients when the owner turns them on. This
reference describes the shipped authorization flow and its limits.

OAuth supports public clients with PKCE, using CIMD or dynamic registration.
It does not support client secrets, confidential clients, arbitrary redirect
destinations, or OAuth scope strings. Only one pairing code can be open at a time.

During consent, the owner chooses whole-journal or facet access and the content
categories the connection may read. These permissions are stored per grant.

Static bearer tokens remain available and independent: `solstone journal mcp token
create|list|revoke`. The local and solstone.me routes accept these keys as well
as OAuth access tokens. The private-network and owner-operated hostname routes
require OAuth.

## Protocol support

The endpoint negotiates MCP `2025-11-25`, `2025-06-18` and `2025-03-26`.
`initialize` answers with the `protocolVersion` the client asks for when it is
one of those, and with `2025-11-25` otherwise. It advertises
`"capabilities": {"tools": {}, "resources": {}}`, with no `subscribe` or
`listChanged`. It accepts JSON-RPC over Streamable HTTP at `/mcp`: `initialize`
returns an `Mcp-Session-Id`, then `tools/list`, `tools/call` and the `resources/*`
methods use that session. `DELETE /mcp` ends it. `ping` gets an empty result. A
notification such as `notifications/initialized` gets HTTP 202 with no body and
changes nothing. The journal returns JSON responses; it has no MCP GET/SSE stream
(GET returns 405), no prompts and no stdio transport.

Send the negotiated version as `MCP-Protocol-Version` on later POST and DELETE
requests. An unsupported value there gets HTTP 400, and so does a repeated
header. A request without the header uses the session's negotiated version, or
`2025-03-26` when it carries no session.

A client that asks for the stateless `2026-07-28` revision gets `2025-11-25`. The
endpoint does not implement that revision's per-request metadata or
`server/discover`.

tools are advertised from the connection's current grant. with transcripts,
entities and facets enabled, the set is `list_facets`, `list_activities`,
`get_activity_sources`, `search`, `fetch`, `list_transcripts`, `get_transcript`,
`list_entities`, `get_entity`, `save_memory`, `recall_memory` and `suggest_correction`.
`list_activities` needs facets; an entity reference on it also needs entities.
`get_activity_sources` needs summaries (stored as `facets`) plus at least one
activity source category (transcripts, messages, screen text, body, notes,
documents or photos).
`get_week` is advertised
only for a whole-journal grant that also has transcripts and facets. chosen
facets do not see it. an absent or narrower read grant exposes fewer tools.
own-memory access is described below.

### Tile access

in builds with `tiles-mcp-dev` (included in released journals), tiles is a single agent permission separate from journal read kinds. it allows `read_tiles` and `edit_tile` without giving access to any journal content. `read_tiles` reads the files in any tile, including tiles you upload; it does not read what a tile saves or any journal entries. `edit_tile` can suggest a new tile, propose an update to one the same connection made, or copy another tile into a new suggestion. you decide which suggestions to add or apply in the tiles view.

tiles is included in the `everyday` and `everything` presets, starts unchecked in `custom` on `/authorize` and when opening a new connection with no permission chosen in the agents view, and is turned off by `solstone journal mcp permission set` unless you use a preset (without `--no-tiles`) or pass `--tiles` (each `set` replaces existing permissions). a new connection with no permission chosen gets neither tool until you allow tiles. existing connections keep their current tile access on upgrade. turning tiles off for a connection stops both tools immediately, even if the agent still holds the old tool list.

### Resources

`resources/list` returns `{"resources": []}`. `resources/templates/list` returns
the `solstone://media/` URI templates the connection's current grant admits, and
none while the connection is paused or its read grant is denied:

- `solstone://media/entry/{reference}{?size}` (`image/jpeg`): an imported photo
  (photos) or imported screenshot (screen text and its include screenshots option).
  `size` is `full` (default, up to 1024 px) or `thumb` (up to 320 px).
- `solstone://media/entity/{reference}` (`image/jpeg`): a profile pic (entities
  and its profile pics option, while the owner's photo suggestions are on).
- `solstone://media/screen/{+reference}{?offset_ms,display}` (`image/jpeg`): one
  moment of a screen segment (screen text and include screenshots).
- `solstone://media/audio/{+reference}{?start_ms,duration_ms,track}` (`audio/wav`):
  a 16 kHz mono clip of up to 60 seconds, 30 seconds by default (transcripts and
  include audio).

`resources/read` takes a `uri` and returns
`{"contents": [{"uri", "mimeType", "blob"}]}` with the bytes in base64. A read goes
through the same grant, pause, content-category and option, facet and source-release checks
as `tools/call`, is audited the same fail-closed way, and shows in the owner's
agents view activity as `read_resource`. A paused connection's read gets error
`-32001` with `"reason": "paused"`; an address that is unknown or no longer
available gets `-32002`. There are no public or unauthenticated media URLs.
`resources/subscribe` is not supported.

`fetch`, `get_entity` and `get_transcript` keep their inline `image` and `audio`
content blocks, `image_content_index`, `audio_content_index` and the
`audio_encoding: "base64"` option. An attached picture or clip also carries
`picture.resource_uri`, `photo.resource_uri` or `audio.resource_uri`. On a session
negotiated at `2025-06-18` or later, the result also appends a `resource_link`
content block for it after the inline media. `2025-03-26` sessions, and audio
returned with `audio_encoding: "base64"`, get no `resource_link`.

<a id="doors"></a>

## Routes

The endpoint has four routes: `local` (`http://127.0.0.1:7659` on this
computer), `lan` (port 7660 on the journal's private addresses), `solstone.me`,
and `hostname` (an owner-operated domain). Where each one listens and how it is
turned on is in [SOLCLI.md](SOLCLI.md#journal-mcp-endpoint).

Each route serves its own OAuth endpoints, and a grant is bound to the route that
issued it. Its access and refresh tokens work only there:

- a `local` grant works only at `http://127.0.0.1:7659/mcp`;
- a `lan` grant works at the LAN route on any of the journal's admitted private
  addresses;
- a `hostname` grant works only at the hostname that issued it, and stops
  working once that hostname is changed or removed, even if it is later set
  back;
- a `solstone.me` grant works only through solstone.me.

A token presented at any other route is refused with 401. Static bearer tokens
are not bound to a route, but the private-network and owner-operated hostname
routes refuse them.

Public protocol metadata does not authorize journal reads. Every tool request
requires an active credential; ordinary reads also require the owner's current
read grant. A callback on the allowlist is a permitted destination, not proof
that the client is trustworthy.

## Local pairing

```
solstone journal mcp pairing generate [--door local|lan|solstone.me|hostname]
solstone journal mcp pairing revoke
```

`generate` prints an 8-character pairing code once. It is valid for 10
minutes and one successful use. The code works only at the route it was made
for; with no `--door`, that route is this computer. A code made by an older
version, which recorded no route, works nowhere. The ledger stores only a
hash. Generate always advances the pairing generation and invalidates any
previous code, replacing a locked code. Revoke clears a live code; revoke
does not clear a code that has already expired.

Registration and authorization answer only while a pairing code is open for
the route being asked. With no live code there (none made, expired, used,
revoked, locked, or made for another route), `POST /register` and
`GET /authorize` return 403 before parsing the request: no client metadata is
fetched and nothing is stored. The 403 does tell a caller whether a code is
open for that route; guessing is still bounded as below. So the owner makes the code first, then starts
the connection from the agent. A transaction belongs to the code that was open
when it started; once that code is used, replaced, revoked or expired, the
transaction is over and finishing it fails as an expired request. Making a new
code while an agent is waiting on the open one means starting again from the
agent. The consent page shows
no journal identity; the pairing code is the proof.

A transaction allows five wrong guesses; a sixth requires restarting
authorization from the client. An attempt to redeem a pairing code at a
different route fails with a pairing error and increments the failure count;
five wrong attempts or route mismatches exhaust the transaction. Twenty wrong
guesses from the same source in the same generation lock the current pairing
code. Locked pairing refuses further guesses without advancing generation.
Recover with `solstone journal mcp pairing generate` and the same `--door` (new code,
new generation) or `solstone journal mcp pairing revoke`.

Downgrade considerations: 2.0.19 still accepts a `local` code at solstone.me;
2.0.18 cannot read the OAuth file while a hostname code is in it; builds before
2.0.18 cannot read it while any code with a route is in it; the record can
outlast its 10 minutes. Before downgrading, make a new code with this version
and then revoke it, which clears it. 2.0.22 and earlier cannot read the OAuth
file while it holds a transaction still waiting on a code; the same make-then-
revoke clears those too. Builds that read only schema 1 refuse a
schema 2 OAuth file, with a schema error.

## OAuth clients

```
solstone journal mcp oauth list
solstone journal mcp oauth revoke --client-id ID
```

`list` prints `client_id`, `client_name` or `-`, and `created_at`.
`revoke` invalidates that client's current access and refresh tokens and
blocks new authorization until the owner pairs again. It does not delete
the client record. There is no token-by-token list. A revoked generation
does not come back on restart.

## Endpoints and lifetimes

- `GET /.well-known/oauth-protected-resource`
- `GET /.well-known/oauth-authorization-server`
- `POST /register`: dynamic client registration (classic DCR or CIMD), only
  while a pairing code is open for this route
- `GET /authorize`: consent form, only while a pairing code is open for this
  route; `POST /authorize`: pairing code
- `POST /token`: `authorization_code` and `refresh_token`

PKCE S256 is mandatory. Lifetimes: authorization code 5 minutes, access
token 1 hour. Refresh tokens rotate on use, and each successful refresh keeps
the grant live for 30 days from then. A grant with no refresh for 30 days
pauses instead of ending: it stays paired and its refresh token still rotates,
but every tool call returns an error that says the connection is paused, and a
refresh does not move a paused grant's deadline. Only the owner ends a pause, by
resuming the connection in the agents view or by making a pairing code for that
agent that the agent then pairs with, and either one starts a fresh 30 days. The owner can
pause any connection the same way, static bearer keys included. A refresh
answered `invalid_grant` means this credential no longer works; pair again. Static bearer keys have no timed expiry and remain
valid until revoked.
Presenting one of the
grant's last 16 rotated-out refresh tokens revokes the grant; an older one is
refused and the grant stays. One exception: the immediately previous token,
presented again within 30 seconds of the rotation that replaced it, gets back
the pair that rotation issued.

Accepted residuals:

- Abandoned grants still count toward the caps: 16 clients from any one network address (1024 across all addresses), 1024 clients through the owner-operated hostname, and 1024 grants. A new pairing gets today's quota error until the owner disconnects one.
- A stolen refresh credential stays refreshable while paused and serves nothing until resume.
- On an older binary, memory tools for an owner-paused connection stay open, idle-paused grants and their permission rows are pruned at the expiry, and notes saved under a freshly derived source show as an earlier agent after re-upgrade.
- A guard an older binary reset stays reset until the next pause, resume, or permission save on that connection, so a second downgrade before then serves its reads.
- A counter bump that loses the lock is a refused call that was not counted.
- Once a takeover swap commits, a lost token response leaves the old instance dead and the new one without tokens, and the owner makes a new code.
- Moving `journal/mcp-endpoint/agent-state.json` aside (see § State corruption) lifts every owner pause, and agents brought back from earlier agents recall none of their earlier notes, which stay in the journal, listed under earlier agents in the agents view.

## Redirects

Only these callback shapes are admitted:

- `http(s)://localhost[:port]/...`
- `http(s)://127.0.0.1[:port]/...` (port-agnostic match, including a
  Codex-style `/callback/<id>` path)
- exactly `https://claude.ai/api/mcp/auth_callback`
- exactly `https://chatgpt.com/connector_platform_oauth_redirect`
- exactly `https://grok.com/connectors-oauth-exchange-code/`
- `https://oauth-redirect.googleusercontent.com/r/user_bound_custom-mcp-<id>`
  for the observed Gemini custom-app callback shape. `<id>` is one nonempty
  segment of at most 160 ASCII letters, digits, underscores or hyphens.
- exactly `https://app.thunderbolt.io/oauth/callback`

Nothing else is accepted.

Hosted callbacks require HTTPS with no explicit port, query or fragment. The
complete registered path must match; another account or server's path is refused.
An admitted Google callback is a destination, not verified client identity.

The journal advertises issuer identification and includes the exact advertised
issuer in both successful and error OAuth redirects.

Use the `resource` URI from Protected Resource Metadata in authorization and
authorization-code token requests. A refresh request may omit `resource`; if
provided, it must match the route's resource. OAuth grants remain bound to the
issuing route even when that parameter is omitted on refresh.

## DCR and CIMD

Classic DCR is a metadata-only `POST /register` with no `client_id`. The
server mints a non-guessable `oauth:dcr:...` identifier. Registration errors
return RFC 7591 JSON (`{"error", "error_description"}`) with `Cache-Control:
no-store`, including HTTP 403 (`access_denied`) when no pairing code is open
for the route.

A CIMD client presents its own `https://` document URL as `client_id`.
The endpoint fetches and validates that document: HTTPS only, no
private/loopback/link-local addresses, no redirects, 5 KB decoded-body cap,
10-second ceiling. HTTP/1.1 chunked bodies are decoded within that cap;
chunk framing and trailers have a separate 8 KB budget. Conflicting
Content-Length / Transfer-Encoding headers and unsupported transfer or
content encodings are refused.

## Browser CORS

On the `solstone.me` route only, the endpoint answers CORS `OPTIONS`
preflights and attaches exact-origin CORS headers
(`Access-Control-Allow-Origin: https://app.thunderbolt.io`,
`Access-Control-Expose-Headers: Mcp-Session-Id, WWW-Authenticate`, and `Vary`,
never `Access-Control-Allow-Credentials`) for the exact `Origin`
`https://app.thunderbolt.io` across `/.well-known/oauth-protected-resource`,
`/.well-known/oauth-authorization-server`, `/register`, `/token`, and exact
target `/mcp`. `/authorize`, `/authorize/assets/*`, and the `local`, `lan`,
and `hostname` routes emit no CORS headers. `OPTIONS /register` answers 204
for that exact origin even while no pairing code is open, storing nothing, so
browser clients reach `POST /register` and receive its 403 JSON error.

## State corruption

`journal/mcp-endpoint/oauth.json` is a single owner-only atomic ledger.
If it is unreadable or corrupt, OAuth issuance and redemption fail closed
(503-class responses). The static-token ledger `tokens.json` is
independent and is not affected. Recover by restoring or removing the
corrupt file. New OAuth state starts empty; existing OAuth grants are
lost, static tokens are not.

`journal/mcp-endpoint/agent-state.json` holds owner pauses, the counts of
attempts made while paused, and which earlier agent a reconnected agent
continues. If it is unreadable or corrupt, every tool list and tool call gets
`Access denied` (`-32001`, reason `no_permission`) and the agents view says it
can't read its agent settings. If that keeps happening, recover by moving the
file aside. The residual list above says what that costs.


## Agent memories

Every active bearer or OAuth connection can call `save_memory` and `recall_memory`,
including when its ordinary read grant is absent, limited or unavailable. Both
methods stay within that connection's own source. Other journal tools keep the
owner's existing read permissions. There is no separate write permission.

`save_memory` accepts `content`, `operation_id` and an optional `key`. Content is
nonempty exact UTF-8, up to 32,768 decoded bytes. The operation id is 1–128 ASCII
letters, digits, periods, underscores, colons or hyphens. Save once per intended note. The id is unique across this agent's whole history, not only the current pairing. If the response is lost or
says `uncertain_retry`, retry with the same operation id, exact content and the same `key`, if any. A
successful retry returns the original coordinate, timestamp and origin rather
than another note. Reusing an id with different bytes or a different key is
refused with `memory_operation_conflict`. A `deleted` receipt means the owner
removed that original; retry cannot recreate it.

A `key` uses the same characters and length as an operation id. It names one note
the agent keeps current: saving a newer note with the same key supersedes earlier live
versions with that key from the same source in default `recall_memory`, while
superseding removes nothing from the journal's history. Write each new version
in full rather than as a change. When present, the key is returned at the top
level and under `origin.key`.

Receipts contain no note body. `own_recall` is `ready`, `pending`, `unavailable`
or `deleted`; it describes the original's verified index readiness.
`ordinary_readable` reports whether the current ordinary grant also admits that
indexed original. When the stored note is not yet searchable, the save briefly
waits for that one note's index update, so a routine save usually returns
`ready`. If the index is busy, the save still succeeds and returns `pending`, and
normal indexing catches up later, even with thinking turned off.

`recall_memory` accepts optional `query`, `key`, `include_superseded`, `limit`,
`day`, `day_from`, `day_to` and `continuation`. By default it returns only active
notes, the latest version for each key. `key` narrows recall to one key's notes.
`include_superseded: true` also returns earlier versions and marks every note with
`superseded` (`true` on earlier versions, `false` on active ones); default recall
omits that field. Ordinary `search` still finds every version the grant admits.
Omit `query` to browse. An explicitly empty query does not browse.
Dates use `YYYYMMDD`. Pages return whole original notes with authenticated origin,
defaulting to five and capped at 20 notes and 65,536 content bytes. Neither
summaries nor other connections' memories are returned. Follow `continuation`
with the same query, `key`, `include_superseded` and date filters. Cursors can expire after an endpoint
restart. `complete: false` with a reason means coverage or execution could not be
confirmed; an empty incomplete page does not prove there are no memories.

A bearer token's durable id and an OAuth consent identify separate sources.
Renaming a connection or refreshing OAuth access preserves its source. Replacing
a bearer token or authorizing a new OAuth consent creates a new source. Ordinary
read-grant changes do not revoke own recall; revoking the credential does.
The owner reads and deletes each source's memories in the agents view, including
memories from a source whose connection has gone.
New originals use the owner's journal day. A retry retains its reserved day even
if the timezone changes.

Owners can inspect original notes and body-free request outcomes in their journal.
Deleting an original does not erase existing derivatives, copies already read by
an agent or backups. Backup restoration preserves retry consumption only when the
matching identity and operation records are restored together. An older backup
can roll consumption back. windows file publication is checked, but this does
not promise directory-entry durability across sudden power loss.

## Agent suggestions

`suggest_correction` queues a correction about whether a recording or video was playing, what happened, who said a line, or a person's name. the target must be visible to the connection. pending suggestions stay under `mcp-endpoint/correction-suggestions/`, outside journal content. only the owner can accept, edit an account or name before accepting, dismiss, or undo. accepting uses the existing owner correction authority and records `suggested_by` in its history. undo refuses when it would overwrite a later owner answer. suggestions are on by default for each agent; switching them off leaves pending suggestions reviewable.

## Activity reads

search and fetch check an activity against the file it was indexed from before
they return its text. an activity is an entry the index recorded as an activity,
including one indexed from a written shape. the read uses that record and does
not open a shape file again. a hidden activity is not indexed, so search and
fetch never return one: search also drops a body record its group hides through
another member, and fetch of a hidden activity's reference answers as for a
missing record. an activity result still carries `hidden`, and it is false.

the check is the whole file. a change to any record in that daily file, including
one the result did not show, leaves every activity from that file out until the
next ordinary index update (`scan` or `rescan_file`). a file the index has not
recorded a match for is left out the same way. definitions in `activities.jsonl`
follow the same rule. search again after that update if a reference no longer resolves.

the read is at most 4 MiB (4,194,304 bytes). it does not follow a symlink or
other redirected file, and it refuses a file that is not a regular file, a path
that leaves the journal, and a file over that budget. any of those, or a file
that cannot be read or is not valid UTF-8, leaves the activity out.

a write that lands after the check can still change the file. the next read leaves the activity out until
the journal indexes it again.
