# solstone CLI Developer Guide

How the `solstone` CLI is organized, how to add new commands, and what files to maintain.

## Architecture

The CLI has two tiers with distinct purposes:

| Tier | Pattern | Framework | Purpose |
|------|---------|-----------|---------|
| **Top-level** | `solstone <cmd>` / `solstone journal <cmd>` | One native Rust program | API-only journal access under `solstone`; same-device services and local authorities under `solstone journal` |
| **Call** | `solstone call <app> <cmd>` | Native authority inventory | Tool-callable functions for data operations invoked by scripts and owners |

### The boundary

**If an owner CLI workflow or in-journal script needs a journal-access data operation → `solstone call`.** Local coding agents (Claude Code, Codex, Gemini CLI, Grok Build) connect through the journal's MCP server (`solstone mcp` / `core/payload/solstone/talent/solstone/SKILL.md`) with owner-controlled permissions instead of bypassing MCP over the owner socket.

**If it's system plumbing or local-only host control → `solstone journal <cmd>`.** Processing pipelines, supervisor, services, capture: things that cron or systemd runs. These commands always act on the journal on this computer and never reach a connected journal.

**Interactive entry points** (`solstone help`) are top-level for discoverability.

### One program, two names

`solstone journal` is canonical. `journal <args>` has moved to `solstone journal <args>`; update any commands or scripts that use the old name. Unix managed work uses `solstone-core-journal`; Windows managed work uses `solstone.exe journal`.

On Linux and macOS, `bin/solstone` execs `solstone-core-sol`, and Unix keeps `bin/solstone-core-journal`. On Windows, `solstone.exe` is the binary. Process commands in the journal family (`think`, `service`, `supervisor`, and the rest) exec sibling native binaries such as `solstone-core`; local commands run in process. There is no CUDA package.

Managed work treats the two spellings as one operation. The supervisor's queue, partition, and caps still treat stored `journal <args>` and stored `solstone journal <args>` as one form via `journal_alias_form`, and launch uses the private or canonical entry.

## Top-Level Commands (`solstone <cmd>`)

### How they work

The public `solstone` API commands are handled by `solstone_core_sol::run`.
Authority declarations live under
`core/native-sol/think/native/<command>/authority.toml`. Rust handlers live under
`core/crates/solstone-core-sol-client/native/think/<command>/command.rs`.

The public API-root commands are `solstone about` (a direct match arm in
`solstone_core_sol::run`), `solstone call`, `solstone import`, `solstone link`,
and `solstone status`. `solstone status` queries journal network status through
the native HTTP boundary; it is distinct from `solstone journal status`, which
reports local journal state.

`solstone import FILE` shows the planned recordings and days before it queues
work. `--dry-run` stages the source and shows that preview without starting
processing. On the computer running your journal,
`solstone journal importer FILE --dry-run` reads the source and destination
without creating journal recordings. Both previews accept `--json`.
`solstone journal importer FILE --facet NAME` files one audio or text file under
that facet, and refuses a muted or missing facet or any other kind of import.
`solstone import FILE --json` keeps its final JSON on stdout and prints the
size notice to stderr before starting. The import page also shows
thinking progress after recordings have been saved, with a link to health for
work that has been set aside.

The `solstone journal` family's command grammar and local operations live in
`solstone-core-journal-cli`. `NATIVE_PROCESS_SPECS` in
`core/crates/solstone-core-journal-cli/src/processes.rs` is the single closed
table that maps forwarded `solstone journal` commands to sibling native
binaries and fixed argument prefixes, and sets the order shown under
`service and pipeline commands:` in `solstone journal --help`:

```rust
NativeProcessSpec {
    token: "spl",
    binary: "solstone-core",
    preset_argv: &["spl", "service"],
}
```

Owner arguments are forwarded only after fixed positions. Same-device root
commands and local command groups (`lock`, `archive`, `facet`, and `recovery`)
run in process in Rust.
On the computer that stores the journal, `solstone journal lock reset` clears a
forgotten dashboard PIN, including while the journal is stopped. This uses the
configured journal directory. Set `SOLSTONE_JOURNAL` to select a different
local journal. The dashboard opens without a PIN on every device afterward.

`solstone journal up` and `solstone journal down` are registered in
`NATIVE_PROCESS_SPECS` alongside `service`. There are no retained Python
services.

on windows, `solstone link join` can pair on the same computer while the
journal's local network is closed and save no direct address. after a request
through the bridge started by `solstone link serve` in direct mode, the bridge
status reports `no-endpoint`. for a direct bridge, open the journal's local
network before pairing and keep it open while the bridge runs.

### hosting an AT Protocol account

The experimental desktop package includes a native Rust personal data server (PDS). Build it with `make dev-package JOURNAL_PDS=1`. The journal starts the helper on demand. It uses a private data directory and authenticates both ends of its local TLS connection. Linux requires Landlock with ABI 3 or later. On Windows, keep the journal in a private user directory.

Use the journal's backup settings to create and confirm the journal recovery key if you haven't already. You can leave backups off. A new account uses a public recovery key derived from that same journal key. Moving an existing account preserves its existing recovery authority.

The commands below start with `solstone journal pds`.

**Testing a solstone.me address** requires an enabled test account and an approved test name. Use disposable identities. The server address, certificate, DID and handle history can stay public even after you stop the server or change your name. Keep credentials out of shell history and logs. Signup and sign-in return session tokens.

1. Run `address` to see the generated hostname. Run `check-name LABEL` locally, then `availability LABEL` to ask the service. `reserve LABEL --confirm` requests a temporary hold. `bindings` shows the attempt ID and deadline. If review is offered, `review LABEL --confirm` sends your explanation from standard input to support. After approval, run `bindings` again for the new attempt ID. To appeal a denial, reply in the same support ticket.
2. Run `init HOST PORT` with the generated hostname and a free local port. For an incoming move, add `--accept-migrations` to this command. `serve --confirm HOST` starts the PDS, publishes the address and requests a certificate. Leave that command running. The journal terminates HTTPS on this computer. Your agent has a separate address.
3. For an incoming move, open `https://HOST/account/migrate` while serving. After the move, run `stop`, `migrations off`, then `serve --confirm HOST` again. Skip signup for that account.
4. For a new account, run `invite`. Pass `signup --confirm HOST` a JSON object on standard input with `email`, `password` and `inviteCode`. The journal supplies the public key. Signup publishes the generated hostname as your first handle, even if you plan to use your own domain. To sign in again, pass `session` a JSON object with `identifier` and `password`.
5. Pass the `accessJwt` alone on standard input to `publish ATTEMPT --confirm`. Retry the same attempt if DNS is still updating. For your own domain, pass the token to `domain DOMAIN` to see the exact TXT record. Add it at your DNS provider, then repeat with `--confirm`. This keeps the last solstone.me name for the same DID. Use its current attempt ID with `reclaim ATTEMPT --confirm` and the token to switch back.
6. `stop` takes the server offline. The name stays assigned. `withdraw ATTEMPT --confirm` gives up the name permanently once published. Switch to another handle first.

**Using your own tunnel.** Choose a stable public hostname and serve HTTPS there. Forward requests to `http://127.0.0.1:INGRESS` on the journal host and preserve the original Host header. Anyone who terminates HTTPS can read this traffic. Use a proxy you trust. Keep the journal and agent ports out of the tunnel.

1. Run `check-tunnel HOST INGRESS`. The journal briefly opens the listener and checks that a request to your public HTTPS address reaches it.
2. Run `init HOST PORT`. Use a different port for the private connection to the server. Start `serve --confirm HOST --tunnel-port INGRESS` and leave it running. The journal checks the route again before serving requests.
3. From another network, check that `https://HOST/xrpc/com.atproto.server.describeServer` shows the expected server DID and requires an invite. Follow the new account steps above with your own hostname. Keep that hostname as your handle or use `domain DOMAIN` to connect another domain. Managed solstone.me names require the managed route.

**Local testing.** Run `init HOST PORT` with a test hostname outside solstone.me. Run `start` in the foreground and `status` or `invite` in another terminal. This listens on loopback. Keep the computer awake and the foreground process running for as long as you need the server. Use `stop` before changing settings. For account mail, run `mail FROM` with the relay's `smtps://` URL on standard input. Use `mail off` to remove it.

**Back up and restore.** Ordinary journal backups exclude the live server database. Stop the PDS and run `backup FILE` to save an encrypted snapshot of account records, blobs and online keys. Keep the snapshot somewhere safe outside the journal. The journal recovery key alone cannot recreate the contents. Keep the original server stopped while you restore. On the replacement computer, first check that `address` shows the original hostname if you use solstone.me. Run `init HOST PORT` with the same hostname. Before the first start, run `restore FILE` if you already restored the journal with its original key. For a fresh journal, use `restore FILE --key-stdin` with the original journal recovery key on standard input. This sets the same key for journal backups after verifying the snapshot. Verify the DID, records, blobs and Spaces after starting. Startup checks the current host and signing key for each writable account.

### Adding a top-level public `solstone` command

1. **Create `core/native-sol/think/native/<command>/authority.toml`** with the command
   path, params, entry type, operation id, and handler name.

2. **Implement `core/crates/solstone-core-sol-client/native/think/<command>/command.rs`**
   and bind the handler declared by the authority.

3. **Regenerate the inventory** with `make build-native-sol-inventory`.

4. **Update parity fixtures and native-sol gates** for the new command.

Use this authority route for top-level commands that read or write journal data
through the native HTTP boundary. For local commands that touch no journal data
and have no `solstone call` oracle path, use a direct match arm in
`solstone_core_sol::run` alongside `root` and `skills`. `update` is a direct match arm in `solstone_core_sol::run`. It does not read or write the journal and it has no native authority.

For host-only commands, use the `solstone journal` family. Register forwarded
native processes in `NATIVE_PROCESS_SPECS` in `processes.rs`; implement
same-device in-process commands in Rust under `local_ops.rs` (and `manifest.rs`)
and the relevant owner crate.

### Files to maintain

| File | What to do |
|------|-----------|
| `core/native-sol/think/native/<command>/authority.toml` | Declare the public native command |
| `core/crates/solstone-core-sol-client/native/think/<command>/command.rs` | Implement the native handler |
| `core/crates/solstone-core-journal-cli/src/processes.rs` | Register a forwarded native journal command in `NATIVE_PROCESS_SPECS` |
| `core/crates/solstone-core-journal-cli/src/local_ops.rs` | Compose a same-device Rust authority |

## Home Assistant

run `solstone journal importer --connect home-assistant` on the computer running
your journal. enter one JSON object per line. use your Home Assistant address without the dashboard path.
if you use a browser on a different device, include `"paste":true` in the first line.

```json
{"action":"connect","address":"https://homeassistant.local:8123"}
```

Home Assistant gives your journal the same access you have, including control
of devices. your journal uses it only to read Home Assistant. for HTTP on a
trusted home network, include `"trusted":true`. someone who can read that
traffic could sign in as you and control your devices.

open `authorize_url` and sign in. only if you included `"paste":true`,
copy the full address of the last page and enter `{"callback":"RETURN_ADDRESS"}`.
do this even if the browser can't open the page. keep that address private.

choose your entry from `people` and enter `{"confirm":true,"person":"KEY"}`
using its `key`. changes between home, away and named zones go into your journal.
for household events alone, enter `{"confirm":true}`. your journal checks
the last ten days, then checks every five minutes while running. Home
Assistant may keep less history.

once you confirm, the command returns account status. if the first check
fails, the connection stays saved and the account’s `error` tells you why
the check failed. if status is unavailable, `saved` gives the account ID,
`error` gives any first check error and `status_error` explains why status
is unavailable.

use `solstone journal importer --sync home-assistant` for status. add
`--save` to check now. to pause, run the connect command again and enter
`{"action":"pause","id":"ID"}` using the account ID from status. use
`resume` to catch up or `disconnect` to stop checks and remove the sign-in.
if `revoked` is false, revoke access in your Home Assistant profile.
saved moments stay in your journal until you move them to the trash.
to sign in again after an address change, include the same `id` in the
first line with the new address.

## Call Commands (`solstone call <app> <cmd>`)

run `solstone call speakers presence CLUSTER_ID` to review the samples and voice code together.
pass that code as `--lines-digest CODE` to `speakers identify` or `speakers dismiss-cluster`.
if the voice has changed, review the samples again. `identify --resolve-only` checks a name without saving and needs no code.


### How they work

Native `solstone call` commands are declared by `authority.toml` files under
`core/native-sol/apps/*/native/` and `core/native-sol/think/tools/native/`.
Rust handlers live under
`core/crates/solstone-core-sol-client/native/{apps,tools}/`.
The production aggregate inventory is generated into
`core/crates/solstone-core-sol-client/src/generated/inventory.rs`.

Local-only service tools such as `solstone journal navigate` are
registered in the native journal process table instead of mounted under `solstone call`.

### Adding a new native app command

This is the happy path for most new commands.

1. **Create or update `core/native-sol/apps/<name>/native/authority.toml`** with the
   path, params, operation id, HTTP method, route, and handler.

2. **Implement `core/crates/solstone-core-sol-client/native/apps/<name>/command.rs`**
   and bind the handler declared by the authority.

3. **Regenerate the inventory** with `make build-native-sol-inventory`. If this
   adds a new top-level `solstone call <app>` group, also add `<app>` to
   `call_groups` in `core/fixtures/native-sol/root-contract-v1.json`.

4. **Update the app command fragment** if it documents the changed behavior.
   These optional references live at `core/payload/solstone/apps/*/talent/*/SKILL.md`:

```markdown
# core/payload/solstone/apps/myapp/talent/myapp/SKILL.md
---
name: myapp
description: >
  What this command fragment covers. When to trigger it.
  TRIGGER: keyword1, keyword2, keyword3.
---

# MyApp CLI Fragment

Common pattern:
\`\`\`bash
solstone call myapp <command> [args...]
\`\`\`

## list

\`\`\`bash
solstone call myapp list [-d DAY] [-f FACET]
\`\`\`

List items for a day.

- `-d, --day`: day in `YYYYMMDD` (default: `SOL_DAY` env).
- `-f, --facet`: facet name (default: `SOL_FACET` env).
```

5. **Run `make skills`** if you changed a router skill to refresh the installed
   `solstone` + `journal` router skill symlinks.

### Local-only think tools

Use a `solstone journal <cmd>` entry when the command is meaningful only on
the journal host.

1. **Implement the owner crate** and wire its command into the native sibling binary.
2. **Register a `NativeProcessSpec`** in `core/crates/solstone-core-journal-cli/src/processes.rs`, and keep `JOURNAL_HOST_COMMANDS` (`solstone-core-cli-boundary`) and the probes in `core/crates/solstone-core-journal-bin/tests/journal_native_process_contract.rs` in sync.
3. **Optionally update a router skill** if agents need additional guidance.

### Files to maintain for a new call command

| File | What to do | Required? |
|------|-----------|-----------|
| `core/native-sol/apps/<name>/native/authority.toml` | Native command path, params, and route contract | Yes |
| `core/crates/solstone-core-sol-client/native/apps/<name>/command.rs` | Native handler implementation | Yes |
| `core/fixtures/native-sol/root-contract-v1.json` | Add `<name>` to `call_groups` | When adding a new `solstone call` app group |
| `core/payload/solstone/apps/<name>/talent/<name>/SKILL.md` | Optional app reference guidance | If it documents the changed behavior |
| `core/payload/solstone/talent/solstone/SKILL.md` | MCP connect guide (points explicit owner CLI requests to `--help`) | Only if MCP or CLI guidance changes |

## Conventions

### Environment defaults

Commands that take `--day` or `--facet` should respect `SOL_DAY` and `SOL_FACET`
as defaults.

### Action logging

Mutating `solstone call` commands log to `facets/{facet}/logs/{day}.jsonl`
(or `config/actions/{day}.jsonl` when there is no facet).

### The `--consent` flag

Commands agents invoke proactively accept `--consent` as an audit trail that
the owner approved the call.

### Output patterns

- `--json` for machine-readable output. Default to human-friendly text.
- Errors on stderr, non-zero exit.
- `--yes` skips confirmation on destructive operations.
- `--limit` / `--cursor` for lists.

Command names are lowercase single words, or hyphenated multi-word
(`list-nudges-due`, `list-candidates`).

## Journal MCP Endpoint

the journal MCP endpoint serves `save_memory`, `recall_memory` and
`suggest_correction` alongside ten
read-only journal tools:
`list_facets`, `list_activities`, `get_activity_sources`, `search`, `fetch`,
`list_transcripts`, `get_transcript`, `list_entities`, `get_entity`, and `get_week`.
a connection with [tile access](MCP_OAUTH.md#tile-access) also gets `read_tiles`
and `edit_tile`.
`list_activities` needs facets; `get_activity_sources` needs summaries (stored as
`facets`) plus at least one activity source category (transcripts, messages, social media, glows,
screen text, body, notes, documents, transactions or photos);
`get_week` still needs the whole journal plus transcripts and facets. the endpoint exists only in builds compiled with the
`journal-mcp-endpoint` Cargo feature. Every released journal is built with it
(`core/distribution/shipped-core-features.txt`); a build without it starts none
of the doors below. The [agent memory contract](MCP_OAUTH.md#agent-memories)
describes saving, retries and recall. [agent suggestions](MCP_OAUTH.md#agent-suggestions)
describes owner-reviewed corrections.

`transactions` lets an agent read transaction summaries. To read individual
purchases or earlier transaction transcripts, the agent also needs
`transaction_rows`. Merchant coordinates follow the connection’s places
precision and stay out of search.

An agent reaches the endpoint through one of four doors. Each door has its own
listener, and `solstone journal mcp pairing generate --door` names the door a pairing
code is for.

| Door | Where the agent connects | Default |
|------|--------------------------|---------|
| `local` | `http://127.0.0.1:7659/mcp`, loopback only | on |
| `lan` | `https://<address>:7660/mcp` on each private address the journal holds: 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 100.64.0.0/10 on a VPN interface, and fc00::/7 | off |
| `solstone.me` | the owner-authorized bridge, which carries remote agent traffic to a private loopback listener | off |
| `hostname` | `https://<hostname>/mcp` on an owner-operated domain (`mcp_endpoint.byo_hostname`) | off |

The supervisor runs the `mcp_local_door` service, which hosts the local, LAN
and hostname doors.

### Local and LAN doors

The agents view turns each door on or off by writing `mcp_endpoint.local_door`
or `mcp_endpoint.lan_door` in `config/journal.json`. An absent `local_door`
means on; an absent `lan_door` means off. Both doors re-read the setting every
second, so a change needs no restart.

The local door speaks plain HTTP and binds only to `127.0.0.1`. The LAN door
serves TLS with a certificate from a CA the journal generates for itself. The
agents view shows the certificate fingerprint and offers the CA certificate for
download, so an agent can trust the door. The LAN door refuses connections from
addresses outside the private ranges above.

### Enable or disable the solstone.me endpoint

The `solstone.me` door needs a runtime capability, stored in the journal's
`config/journal.json` as:

```json
{
  "mcp_endpoint": {
    "enabled": true
  }
}
```

Use the journal-config transactional surface to preserve the file's locking and
compare-and-swap protection: read the current object with `solstone-core
journal-config read [--journal PATH]`, make the change to its `config` object,
then send the complete replacement object on standard input to `solstone-core
journal-config commit [--journal PATH] --expect sha256:<value returned by
read>`. Use `--expect absent` when creating an absent configuration file. Set
`mcp_endpoint.enabled` to `false` (or remove the block) to disable the runtime
capability. A build that omits `journal-mcp-endpoint` also cannot start the
endpoint. The hosted endpoint process monitors this setting while it runs.

When the endpoint starts, the OS assigns its listener a port on `127.0.0.1`.
The bridge forwards to that port for the lifetime of the listener. The local, LAN and hostname doors do not
read this capability.

### Tokens and status

Create an agent credential with `solstone journal mcp token create --label <label>`.
The command displays the bearer secret once only; it cannot be recovered later.
Use `solstone journal mcp token list` to view labels and creation times, and `solstone journal
mcp token revoke --label <label>` to disable a credential immediately.
Local pairing and OAuth client registration are documented in
[MCP OAuth](MCP_OAUTH.md) (`solstone journal mcp pairing` and `solstone journal mcp oauth`).
`solstone journal mcp permission {show,set,clear}` manages connection permissions for bearer tokens (`--token LABEL`) and OAuth clients (`--oauth CLIENT_ID`). a new token has no journal read access and no [tile access](MCP_OAUTH.md#tile-access) until you allow it: an agent using it sees only `save_memory` and `recall_memory`. set permissions before the agent connects, using `--preset everyday` or `--preset everything` (both include tiles in builds with `tiles-mcp-dev`, which released journals include; add `--no-tiles` to set tiles off), passing `--category` flags (turns tiles off unless you also pass `--tiles`), or passing `--tiles` alone for tiles-only access. each `set` replaces the connection's existing permissions; use `clear` to remove all permissions. for example, `solstone journal mcp permission set --token LABEL --preset everyday` (add `--facet NAME` to limit journal reads to that facet). an agent that connected first keeps its old tool list until it calls `tools/list` again or reconnects.
`solstone journal mcp probe` runs one permissioned tool call locally without starting a listener.
`solstone mcp` (and `solstone journal mcp connect [--json]`) performs a read-only check of local MCP configuration, `local-door-state.json` ownership and loopback protected-resource metadata reachability, local pairing-window status (never emitting raw codes or bearer tokens), active remote routes (LAN, `solstone.me`, your own domain), and prints the client commands to connect a local coding agent. Top-level `solstone mcp <subcommand>` forwards to `solstone journal mcp <subcommand>`.
`solstone journal mcp status` reports the compiled capability, the current journal
configuration result, whether the local and LAN doors are set on, and the token
count. It is capability/configuration status,
not a listener-liveness check.

### MCP client connection

The Streamable HTTP target is `/mcp` at every door. An agent on the same
computer uses the local door, `http://127.0.0.1:7659/mcp`. An agent on the
same private network uses the LAN door.

Remote agents use the public `solstone.me` URL.
TLS there requires the owner-authorized hostname as both the TLS server name
(SNI) and the certificate-validation name, and a client that sends `127.0.0.1`,
`localhost`, or no SNI will not complete the handshake. `solstone journal mcp status`
does not expose that hostname; `solstone mcp` (`solstone journal mcp connect`)
reports the active `solstone.me` URL when that route is running, and remote
agents reach this listener through the owner-authorized bridge.

At every door, send `Authorization: Bearer <token>` on every request, where
`<token>` is a static MCP token or an OAuth access token ([MCP OAuth](MCP_OAUTH.md)). The normal flow is `initialize`, retain the returned
`Mcp-Session-Id` response header, then call `tools/list` or `tools/call` with
that header. Advertised tools are the closed registry intersected with the
connection's current enforceable permission.

For an owner-operated custom domain (`mcp_endpoint.byo_hostname`), TLS
terminates directly inside the journal process using automated ACME issuance
over the `tls-alpn-01` challenge. Raw public TCP forwarding targets
`<journal>/mcp-endpoint/byo/ingress.sock` on macOS and Linux, and the loopback
address `127.0.0.1:7661` on Windows. The process that
copies those bytes can read them. On Windows the agents view applies a hostname
change through the door's next state update rather than a cutover socket.
Clients connect to `https://<hostname>/mcp`.

The Journal MCP endpoint is listed in the [current command inventory](#current-command-inventory).

## Journal Doctor

`solstone journal doctor` diagnoses journal-host health. It is role-aware: on a machine
without a local journal directory or installed journal service, folder and
service checks emit `skip` (`no local journal` / `no local journal service`)
instead of false failures. Key checks in its battery include (run
`solstone journal doctor --json` or see [DOCTOR.md](DOCTOR.md) for the complete
list):

- `disk_space`: advisory.
- `config_dir_readable`, `journal_dir_writable`, `service_identity`,
  `service_running`, `journal_sync`: blockers.
- `supervisor_conflict`: blocker; macOS only; fails when a foreign persistent
  (`KeepAlive`) LaunchAgent in `~/Library/LaunchAgents` outside
  `org.solpbc.solstone` and `org.solpbc.solstone.*` targets
  `/Applications/solstone.app`. Proven-conflict actions emit one-line removal
  commands for those foreign launcher plists while replacing other diagnoses'
  actions with that conflict guidance until the topology is resolved.
- `launchd_stale_plist`: advisory on macOS; skipped on Linux and Windows. See
  [DOCTOR.md](DOCTOR.md) for the legacy-service remedy.

Journal-host blocker failures include invalid service config, service identity
mismatch, crash loops, systemd failed state, and journal-sync conflicts. An
installed service with no supervisor socket is a warning when the OS unit is not
failed.

Use `solstone journal doctor` for “why is this journal host unhealthy?” and `solstone journal
health` for the live supervisor status view. `make preflight` checks a source
checkout's build environment; see [DOCTOR.md](DOCTOR.md).

## Structured output: `solstone journal setup --jsonl` and doctor `--jsonl`

Use `--jsonl` when another process needs progress events as they happen. The
contract is one JSON object per stdout line, flushed immediately; doctor
`--jsonl` is mutually exclusive with doctor `--json`, and the existing doctor
`--json` payload keeps its short statuses (`ok`, `warn`, `fail`, `skip`). A
per-check `execution_error` field is always present in doctor and preflight JSON:
`null` when the check completed normally, or `{"type": "...", "message": "..."}`
when the check runner raised an ordinary exception.

| Event | Emitted by | When |
|-------|------------|------|
| `setup.started` | `solstone journal setup --jsonl` | Setup arguments are resolved and the run starts. |
| `setup.completed` | `solstone journal setup --jsonl` | Setup reaches a terminal `ok` or `failed` state. |
| `step.started` | `solstone journal setup --jsonl` | A setup step starts. |
| `step.completed` | `solstone journal setup --jsonl` | A setup step finishes with `outcome: "ok"` or `outcome: "skipped"`. |
| `step.failed` | `solstone journal setup --jsonl` | A setup step fails or reaches a dead end. |
| `step.warning` | `solstone journal setup --jsonl` | Setup translates advisory diagnostics, dropped doctor lines, or non-fatal step warnings (such as brain warnings, legacy-launcher cleanup failures, or a retained legacy `journal` wrapper). |
| `doctor.started` | doctor `--jsonl` | Doctor diagnostics begin. |
| `check.completed` | doctor `--jsonl` | One diagnostic check finishes. Status is long form: `ok`, `warning`, `failed`, or `skipped`. |
| `doctor.completed` | doctor `--jsonl` | Doctor diagnostics finish with `status: "ok"`, `"warning"`, or `"failed"`. |

An execution error fails the doctor or preflight aggregate independently of the
check's severity. Summary `errors` are a subset of `failed`, so a consumer that
wants completed health failures should compute `failed - errors`.

| Code | When |
|------|------|
| `doctor_failed` | Doctor reports a blocking failure or cannot start. |
| `doctor_jsonl_incomplete` | Doctor exits without a `doctor.completed` event. |
| `doctor_timeout` | Doctor exceeds its timeout. |
| `journal_dir_invalid` | The requested journal path is a regular file. |
| `journal_existing_blocked` | Non-interactive setup refuses to auto-claim an existing journal. |
| `installation_identity_refused` | Setup refuses an invalid or conflicting installation identity binding. |
| `installation_identity_unavailable` | Setup cannot read or write the installation identity binding due to an I/O error. |
| `legacy_supervisor_lock_refused` | Setup found a legacy supervisor lock but could not confirm it was inactive and safe to upgrade. |
| `service_up_failed` | Service installation succeeded but service startup failed. |
| `setup_unhandled_exception` | A setup step raised an unexpected exception. |
| `step_subprocess_failed` | A setup subprocess exited non-zero. |
| `step_subprocess_timeout` | A setup subprocess exceeded its timeout. |
| `wrapper_provision_failed` | Provisioning `~/.local/bin/solstone` failed on Linux. |

Authoritative setup event, error-code, and skip-reason enums live in `core/crates/solstone-core-setup/src/events.rs`.

Setup exits 80 when `install_models` is its only failed step, including under
`--installer-transaction`. Other failed steps keep their generic failure
handling. The default 30-minute step limit does not apply to `install_models`;
an explicit `--step-timeout-seconds` still does.

Step names are fixed and ordered: `doctor`, `journal`, `install_models`, `skills_user`, `skills_journal`, `wrapper`, `service`, `brain`.

Skipped, warning, or resumed reasons are fixed: `--skip-models`, `--skip-brain`, `--skip-models implies --skip-brain`, `--skip-skills`, `--skip-service`, `--skip-wrapper`, `Windows packages expose the commands directly; POSIX wrappers are not applicable`, `the journal app's admin terminal provides the commands on a mac; no wrappers are written`, `agent skills are not installed on windows yet`, `a provider is already configured`, `provider config is not in the expected shape`, `local provider unavailable on this host`, `local bootstrap did not start`, `choose "install local model" on the thinking page once you've created your journal`, `the journal already lives on this mac`, `prior_run_ok`, `resumed_after_restart`, `unattended_update`.

The `wrapper` setup step provisions `~/.local/bin/solstone` in-process on Linux
for source and packaged installs (skipped on macOS and Windows). It backs up a
replaced alias under `~/.local/share/solstone/setup-backups/` before overwriting
it. When `--skip-wrapper` is passed, no wrapper is written. Provisioning
failures emit `step.failed` with `wrapper_provision_failed` and exit non-zero.
Where setup is replacing a previous-version install, the launchers it positively
recognizes as that install's (`sol`, `journal`, `solstone`, `mlx-vlm-server`)
are backed up there and removed; anything else at those paths is left alone. If
that legacy-launcher cleanup cannot complete (or if a legacy `journal` wrapper
must stay for an existing service unit), setup emits `step.warning` and still
exits successfully.

### Doctor pass-through

`solstone journal setup --jsonl` runs `solstone journal doctor --readiness --jsonl` for the doctor step and forwards `doctor.started`, `check.completed`, and `doctor.completed` lines verbatim. [DOCTOR.md](DOCTOR.md) describes the native readiness battery. It does not run runtime service, sync, config-dir, or launchd checks. Advisory doctor checks are also translated into setup-level `step.warning` events so consumers can handle setup warnings uniformly. Execution-error doctor failures remain `doctor_failed` step failures, not warnings.

Example stream excerpt for setup readiness:

```jsonl
{"event":"setup.started","ts":"2026-05-11T20:00:00Z","started_at":"2026-05-11T20:00:00Z","version":"0.0.0+source","mode":"non_interactive"}
{"event":"step.started","ts":"2026-05-11T20:00:00Z","step":"doctor","index":1,"total":8}
{"event":"doctor.started","ts":"2026-05-11T20:00:00Z","started_at":"2026-05-11T20:00:00Z","version":"0.0.0+source","port":5015}
{"event":"check.completed","ts":"2026-05-11T20:00:01Z","name":"disk_space","severity":"advisory","status":"ok","detail":"Free space is sufficient","fix":"","execution_error":null}
{"event":"doctor.completed","ts":"2026-05-11T20:00:01Z","started_at":"2026-05-11T20:00:00Z","status":"ok","duration_ms":120,"summary":{"total":7,"failed":0,"warnings":0,"skipped":0,"errors":0}}
{"event":"step.completed","ts":"2026-05-11T20:00:01Z","step":"doctor","outcome":"ok","duration_ms":121}
{"event":"step.completed","ts":"2026-05-11T20:00:04Z","step":"service","outcome":"ok","duration_ms":900}
{"event":"setup.completed","ts":"2026-05-11T20:00:04Z","status":"ok","duration_ms":4000}
```

### Consumer snippet

```python
import json
import subprocess

proc = subprocess.Popen(
    ["solstone", "journal", "setup", "--jsonl", "--yes"],
    stdout=subprocess.PIPE,
    text=True,
    bufsize=1,
)
for line in proc.stdout:
    event = json.loads(line)
    print(event["event"], event)
proc.wait()
```

## Journal Folders (Linux)

On Linux, check, move, start beside, or switch between journal folders with the CLI. Every command below leaves any unselected folder untouched.

- **Inspect the active folder:** `solstone journal path` prints the resolved folder path; `solstone journal status` reports the path, source, and day count; `solstone journal config show` prints the resolved path, source, and managed wrapper status (`~/.local/bin/solstone`).
- **Move the current folder** (same filesystem, target must not exist):
  ```bash
  solstone journal config journal ~/journal-moved --move --dry-run
  solstone journal config journal ~/journal-moved --move --yes
  ```
- **Start a new journal beside the current one** (for a fresh setup or a setup-time restore; if the service was stopped, run `solstone journal service start` before `init` or `backup restore`):
  ```bash
  solstone journal config journal ~/journal-2 --switch --yes
  solstone journal init
  # or non-interactively:
  solstone journal init --name "Ada" --accept-mark --thinking later
  # or step by step: solstone journal init name "Ada", mark, lock <id>, thinking <choice>, finalize [--name "Ada"]
  # or restore an encrypted backup operated by sol pbc into the empty folder:
  solstone journal backup restore --hosted
  ```
  Switching stops a running systemd user service, creates the new folder if it does not exist, updates the installation binding, `~/.config/solstone/config.toml`, `~/.local/bin/solstone`, and the systemd user unit if installed, leaves the earlier folder intact, and restarts the service if it was running.
- **Switch back to an earlier folder:**
  ```bash
  solstone journal config journal ~/journal --switch --yes
  ```
- **Overlap guard:** `solstone journal config journal` refuses any target folder that is inside or encloses the current journal folder (including under `--move`, `--switch`, `--force`, and `--dry-run`) before stopping the service or touching disk. Sibling folders with a shared name prefix (such as `~/journal` and `~/journal-2`) are allowed.
- **Backup and mark notes:** Only one journal can hold a given encrypted backup operated by sol pbc at a time; if a restored journal takes over that backup, the earlier journal stops backing up until you turn backup on again there. Two copies with the same mark are reached by paired devices whichever one is running.
- **Wrapper prerequisite:** `solstone journal config journal` manages the `~/.local/bin/solstone` wrapper written by `solstone journal setup` (including installs from `.deb` and `.rpm` packages). Setups run with `--skip-wrapper` have no managed wrapper and are refused until setup writes one.

## Directory Structure

```
core/native-sol/apps/<name>/native/   # solstone call authority
core/native-sol/think/native/<cmd>/   # top-level solstone command authority
core/native-sol/think/tools/native/   # journal-side tool authority
core/crates/solstone-core-sol-client/native/  # handlers
core/payload/solstone/talent/         # prompts + solstone/journal router skills
core/payload/solstone/apps/<name>/talent/  # app command fragments
```

Journal-side `solstone/apps/<name>/` is per-app *data* in a running journal,
not the codebase. See [APPS.md](APPS.md).

## Current Command Inventory

### Local journal (`solstone journal <cmd>`)

Run `solstone journal --help` for the live command list.

| Group | Commands |
|-------|----------|
| Service & host lifecycle | `service` (+ aliases `up`, `down`), `start`, `supervisor`, `open`, `setup`, `doctor`, `check`, `contract`, `config`, `heartbeat`, `convey`, `spl` |
| Processing & storage | `backup`, `importer`, `think`, `schedule`, `maintenance`, `top`, `health`, `install-models`, `install-provider`, `thinking` (`set-lane`, `chatgpt {sign-in,sign-out,status,models}`), `settings`, `streams`, `segment`, `journal-stats`, `reprocess`, `backfill-processing-records`, `backfill-facet-ids` |
| Observe (capture) | `transcribe`, `describe`, `depict`, `sense`, `grab` |
| Brain, talent & agent access | `brain`, `facet-candidates`, `cortex`, `talent`, `share` (`{match,package}` read-only linked-share preview), `experiences`, `mcp` ([endpoint](#journal-mcp-endpoint)), `navigate` |
| Local root commands (in-process) | `--path`, `path`, `status`, `root`, `init`, `notify`, `indexer`, `about`, `setup-copy`, `pds` (when built with `journal-pds`) |
| Local maintenance groups (in-process) | `lock reset`, `archive {export,merge}`, `facet {doctor,merge}`, `recovery {status,retry,stop}` |
| Help & version | `help` (`-h`, `--help`), `--version` (`-V`) |

`solstone journal install-provider local` and `solstone journal install-provider parakeet` are native.

`reprocess DAY` saves a request to prioritize a past day after today's work. Requests survive a supervisor restart. `--from-scratch` permits one full re-run of the day, including results it would otherwise keep; with `--through`, it requests an inclusive past-day range. `--owed` only reports daily-output coverage; it does not submit work or describe segment publication. Health and doctor report progress across the whole journal and any spending confirmation.

`reprocess DAY --unit TALENT [--facet FACET]` saves one retry request for a failed daily processing step. It also accepts a facet's entity review that stopped on a conflict found before writing, once no change it started is left unconfirmed; the retry prepares the review again from the journal as it stands, keeping what the stopped attempt already changed. It preserves accepted outputs and unresolved writes. Health's set-aside work list offers the same request for individual failed steps. Retries require changed input, your request, or a shipped fix for that failure; an upgrade alone does not retry them.

`solstone journal maintenance list|sync|run <name>` runs native maintenance (`solstone-core-maintenance`). The supervisor performs the same `sync` at every start, so an upgrade that adds or retires a routine takes effect on the next boot; the verb remains for inspection and for applying a change without restarting.

`solstone journal experiences list` suppresses the full result if facet listing or any queried facet's experience read returns an error, leaving stdout empty, writing the diagnostic to stderr, and exiting nonzero in both human and `--json` modes. Absent `facets/` or `experiences/` directories, missing day files, malformed JSONL lines, non-file entries during range scans, and facet directories whose `facet.json` is missing, invalid, or unreadable do not fail the command (they are treated as empty or skipped).

### Call (`solstone call <app> <cmd>`)

Run `solstone call --help` and `solstone call <app> --help` for the live command list and flags. Top-level `solstone import` imports files or archives; `solstone call journal import <id>` inspects metadata for one existing import (there is no `solstone call import` group).

| App | Source | Commands |
|-----|--------|----------|
| `activities` | `core/native-sol/apps/activities/native/authority.toml` | list, get, create, update, mute, unmute |
| `awareness` | `core/native-sol/apps/awareness/native/authority.toml` | status, imports, log, log-read |
| `body` | `core/native-sol/apps/body/native/authority.toml` | status, day, window |
| `entities` | `core/native-sol/apps/entities/native/authority.toml` | list, move, delete, detect, attach, update, aka, record-merge-candidate, merge-candidates, accept-merge-candidate, dismiss-merge-candidate, merge, ambiguities, resolve-ambiguity, resolve-ambiguity-group, entity-history, restore-version, network, history, overview, observations, observe, search, review, restore-review, sweep-review |
| `facets` | `core/native-sol/apps/facets/native/authority.toml` | list-candidates, accept, dismiss |
| `link` | `core/native-sol/apps/network/native/authority.toml` | authorized-clients, list, local-network (close/open/status), observer-pause, pair, private-link (cancel/disable/setup/status), set-label, status, unpair |
| `settings` | `core/native-sol/apps/settings/native/authority.toml` | show, keys (show/set/clear/validate), identity (show/set), processing (show/set), transcribe (show/set-backend), convey status. Thinking provider selection lives under `thinking` (`solstone call thinking providers`) and in the Thinking view; local provider install lives at `solstone journal install-provider local`. |
| `speakers` | `core/native-sol/apps/speakers/native/authority.toml` | status, owner-ready, detect, tag-owner, confirm-owner, reject-owner, rebuild-owner, identify, identify-operation, identify-operations, identify-undo, suggest, discover, presence, sentences, day-segments, attribute-segment, correct, propagate-correction, merge-names, resolve-names, keep-separate-list, dismiss-cluster, dismissals, bootstrap, build-from-tags, seed-from-imports, link-import, backfill, backfill-status, backfill-resume, backfill-last-seen, repair, repair-status, repair-resume, wipe |
| `thinking` | `core/native-sol/apps/thinking/native/authority.toml` | clear-local-endpoint, confidential (disable/enable/recheck/status), keys (clear/set/show/validate), local (availability/bootstrap/bootstrap-cancel/bootstrap-status/models/readiness/status), providers (set-active/show), set-local-endpoint |
| `transcripts` | `core/native-sol/apps/transcripts/native/authority.toml` | scan, read, segments, speakers, stats |
| `health` | `core/native-sol/think/tools/native/health/authority.toml` | summary, full, for-range, pipeline |
| `journal` | `core/native-sol/think/tools/native/journal/authority.toml` | agents, facet (create/delete/mute/rename/show/unmute/update), facets, import, imports, read, retention (config/list), search, storage-summary |
| `navigate` | `core/native-sol/think/native/moved/authority.toml` | compatibility redirect to `solstone journal navigate` (exits 2) |
| `profile` | `core/native-sol/think/tools/native/profile/authority.toml` | brief, cadence, full, list-active |

`solstone call link set-label <cid> [--label <label>] [--clear]` sets or clears the journal owner override label for a paired device. Native `solstone link` publishes the caller device's description on usable bridge startup and reconnect transitions (`set_bound_port`, `carrier_open_succeeded`) without a continuous hostname watcher.

`solstone skills` manages coding-agent skill installation with `install`, `uninstall`, and `list`. The former `build` verb is gone; `make skills` invokes `solstone skills install`.

## Skill System

Home-directory skill installation (`solstone skills install`) copies the bundled `solstone` skill into `~/.claude/skills/solstone`, `~/.codex/skills/solstone`, `~/.gemini/skills/solstone`, and `~/.agents/skills/solstone` only when the respective agent configuration folder already exists. This also applies to explicit `--agent` selections. On mac, linux, and windows, journal startup refreshes existing home-directory skills from the current bundled payload and backfills any newly configured agent directory that has not been seeded or opted out. Per-owner seed and opt-out state is stored under a lock at `~/.config/solstone/user-skills.json`, so manual deletion or `solstone skills uninstall` stays absent until you explicitly run `solstone skills install` again. Home-directory installation, backfill, and refresh preserve locations that overlap your selected or registered journals.

Project skill installation installs exactly two router skills into both `journal/.claude/skills/` and `journal/.agents/skills/`: `solstone` and `journal`. `solstone skills install --project` does not install per-app fragments or every `SKILL.md` as a top-level skill.

**Skill locations:**
- Installed router skills: `core/payload/solstone/talent/solstone/SKILL.md`, `core/payload/solstone/talent/journal/SKILL.md`
- App command fragments: `core/payload/solstone/apps/<name>/talent/<name>/SKILL.md`
There is no in-repo `vit` skill. App fragments document behavior beyond what
`--help` shows (e.g., checking entity context before attaching a new
relationship). `solstone/SKILL.md` is the MCP connect guide (pointing explicit
owner CLI requests to `solstone --help`, `solstone journal --help`, and
`solstone call <app> --help`), and `journal/SKILL.md` covers `solstone journal`
and `solstone call journal`.

### Project skill conflicts

On mac and linux, `solstone skills install --project <dir>` and `solstone skills uninstall --project <dir>` leave existing files or directories and foreign or uncertain symlinks named `solstone` or `journal` in place under `<dir>/.claude/skills/` and `<dir>/.agents/skills/`. Existing symlinks are updated or removed only when they match the current payload or point to a recognized earlier solstone installation or checkout; other links are preserved with a warning (on `uninstall --project`, a non-symlink entry is preserved with an error and exits `1`), and remaining router skills are still installed or removed.

When automatic setup (`solstone journal setup`) encounters a preserved entry on mac or linux, it completes and shows a warning naming the kept path. `solstone skills list --project <dir>` marks those slots `conflict` (and recognized earlier links `outdated`), and `solstone journal doctor` reports the same conflict paths for your journal with recovery advice.

To replace a conflicting entry with the bundled skill:
1. Move the reported path aside so you keep your own skill or link.
2. Run `solstone skills install --project <dir>` (quoting `<dir>` if it contains spaces).

### Keeping skills in sync

When you add or change a `solstone call` command, update the native authority,
handler, and any app fragment that describes its behavior. Include:
- Full command syntax with all flags
- Behavior notes (edge cases, defaults, validation)
- Examples showing common usage patterns

Run `make build-native-sol-inventory` after an authority change. `make ci`
checks that the committed compiled inventory tracks every authority file.
Run `make skills` after changing a router skill to refresh project symlinks.
