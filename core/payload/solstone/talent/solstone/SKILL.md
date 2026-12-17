---
name: solstone
version: 2.0.0
description: >
  connect a coding agent to the owner's solstone journal over MCP and work from
  it. TRIGGER: solstone, my journal, connect to my journal, journal MCP, search
  my memory, what happened, who is, meeting with, recall, solstone mcp.
---

# solstone

connect to the owner's journal over MCP and work from it.

## 1. check if you are already connected

if journal MCP tools (`search`, `list_activities`, `get_week`, `list_entities`, `get_transcript`, `fetch`) are already in your tool list, use them and follow the server's instructions. you are already connected.

## 2. connect to a journal on this computer (MCP)

MCP is the primary way coding agents connect to a journal. through MCP, the owner chooses what you may see in their journal's agents view, every call appears in the activity trail, and you get agent notes (`save_memory`, `recall_memory`), correction suggestions, and tiles.

**keep the owner in control of consent:**
- do not run `solstone mcp pairing generate`, `solstone mcp token create`, or `solstone mcp permission set` on your own to bypass owner approval.
- do not work around MCP by calling `solstone call` to read journal material on the owner's behalf.

### check whether a local journal is running

check the local MCP endpoint directly (works on mac, windows, and linux even when `solstone` is not on `PATH`; use `curl.exe` instead of `curl` in Windows PowerShell 5.1):

```bash
curl -fsS --max-time 2 http://127.0.0.1:7659/.well-known/oauth-protected-resource
```

if the `solstone` CLI is available on this computer, run `solstone mcp connect --json` (or `solstone mcp`) for live reachability, pairing-window status, and enabled remote addresses:

- **linux:** `solstone` is on `PATH` (for example `~/.local/bin/solstone` or system package).
- **mac:** the journal app keeps its CLI off `PATH` at `/Applications/journal.app/Contents/Resources/solstone-runtime/bin/solstone`.
- **windows:** use `solstone.exe`, or open **journal** from the Start menu.

### walk the owner through the two-step connect

the journal refuses OAuth registration and authorization with HTTP 403 until the owner opens a 10-minute pairing code. always have the owner make the code first.

1. **open the agents view and get a pairing code.** if the CLI is available, offer to run `solstone journal open /app/agents/` (on mac, use the full path above) to open it in their browser. otherwise, ask the owner to open their journal and go to **agents**, choose **connect an agent**, pick their agent (and **on the device running your journal** if prompted for a route), and copy or make a pairing code.
2. **add the MCP server and let the owner approve the connection:**
   - **Claude Code:** run `claude mcp add --transport http journal "http://127.0.0.1:7659/mcp"`, then ask the owner to type `/mcp`, choose `journal`, and authenticate.
   - **Codex:** run `codex mcp add journal --url "http://127.0.0.1:7659/mcp"`, then ask the owner to run `codex mcp login journal`.
   - **Gemini CLI:** run `gemini mcp add --transport http journal "http://127.0.0.1:7659/mcp"`, then ask the owner to run `/mcp auth journal`.
   - **Grok Build:** run `grok mcp add --scope project --transport http journal "http://127.0.0.1:7659/mcp"`, then ask the owner to run `/mcps`, choose `journal`, and press `i`.
   - **other MCP clients:** add `http://127.0.0.1:7659/mcp` as a Streamable HTTP MCP server and start OAuth authorization.

the owner's browser opens the journal's approval page, where they enter the pairing code and choose permissions for this connection.

## 3. if no local journal answers on `127.0.0.1:7659`

- **the journal on this computer is stopped or not set up yet:** ask the owner to open the journal app (mac or windows) or run `solstone journal up` (or `solstone journal setup` if not set up yet) on linux, or install solstone from https://solstone.app.
- **the journal lives on another computer:** ask the owner for their journal's address from the agents view along with a pairing code made for that route, and use that address in step 2 instead of `http://127.0.0.1:7659/mcp`:
  - **on the same wifi or VPN (`https://<private-address>:7660/mcp`):** works with Claude Code and Codex; also get the journal's LAN CA certificate from the agents view (`NODE_EXTRA_CA_CERTS` for Claude Code, `CODEX_CA_CERTIFICATE` for Codex). Gemini CLI and Grok Build reject OAuth metadata on local-network or VPN addresses and need `solstone.me` or the owner's own domain instead.
  - **from anywhere:** use the owner's `solstone.me` address (`https://<8-characters>.solstone.me/mcp`) or their own domain address.
- **do not use `solstone link join` to connect an agent:** `solstone link` pairs another computer as a device, not a coding agent.

## 4. owner-requested scripts and CLI administration

- **headless scripts without a browser:** if the owner explicitly asks for a script key on the journal's computer, they can create a scoped bearer token with `solstone mcp token create --label <name>` and grant kinds (and optional facets) with `solstone mcp permission set`.
- **local CLI administration:** when the owner explicitly asks to run a CLI command (imports, diagnostics, setup, or `solstone call <app> <verb>`), check live usage with `solstone --help`, `solstone journal --help`, or `solstone call <app> --help`.
