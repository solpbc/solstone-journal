# Environment

## Journal Path

`solstone-core-journal::resolve_journal_path` is the resolver. Do not set
`SOLSTONE_JOURNAL` from application code.

Order:

1. `SOLSTONE_JOURNAL` when set and non-empty → `env`
2. `~/.config/solstone/config.toml` `journal = "..."` → `config`
3. checkout root `journal/` when the process knows it is in a source tree → `source`
4. `~/journal` → `default`

Who may set `SOLSTONE_JOURNAL`:

- the installed `~/.local/bin/solstone` / `journal` wrapper
- a test, explicitly
- `make sandbox` / `make dev`, explicitly

Who must not: application code, service files, agent prompts, ad hoc
subprocesses spawned by app code.

Use:

- `solstone journal config show` — resolved path and source
- `solstone journal config journal <path>` — rewrite the wrapper's embedded path
- `solstone journal service <install|start|stop|restart|status|logs>` — service lifecycle

## Service Installation

On Linux, `solstone journal setup` installs the `solstone` and `journal` wrappers
and the systemd user service. Convey listens on port 5015.
Service units do not write
`SOLSTONE_JOURNAL` into the service env block; the wrapper exports it.

On macOS, the journal app owns the runtime and starts the supervisor. It does
not install PATH wrappers or a separate launchd service.

See [INSTALL.md](../INSTALL.md).

## API Keys

Owner cloud keys live in `config/journal.json` under `env`. Do not commit
keys. There is no required `.env` file for the native journal.

## Desktop local HTTP endpoint

On macOS and Linux, the configured journal serves an owner-only pathname socket
beside its existing TCP listener. The default is the account temporary directory
plus `solstone/journal.sock` on macOS, and the OS account home directory plus
`.local/run/solstone/journal.sock` on Linux. `SOLSTONE_JOURNAL_SOCKET` selects an
explicit socket and its sibling `journal.json` runtime record. Give each journal
its own directory when overriding this path. New directories use mode `0700`; an
existing directory must already have that mode. Other journal roots run TCP-only
unless they have an explicit socket override.

On Windows, the configured journal serves an owner-only named pipe instead, named
`\\.\pipe\solstone-journal-<account SID>`. Its DACL admits only that account.
`SOLSTONE_JOURNAL_SOCKET` names a different pipe, and an empty value turns it off.
The browser port admits a connection when Windows reports that the owner's account
holds its far end, so the owner's own programs stay on TCP.

on desktop, local CLI commands use the account socket or pipe by default. set
`SOLSTONE_JOURNAL` to the journal directory and `SOLSTONE_JOURNAL_SOCKET` to
that journal's socket or pipe when it runs outside the default namespace.
when you select a journal directory, the CLI checks which journal answers
before sending the command.

for a TCP-only journal, set `SOLSTONE_CONVEY_PORT` to its port. in a POSIX shell,
`SOLSTONE_CONVEY_PORT=5015 solstone about` selects port 5015 explicitly.
with `SOLSTONE_JOURNAL` set, the TCP listener must confirm the selected
directory. for an older listener without the runtime endpoint, use the
native client binary directly with the port set and `SOLSTONE_JOURNAL` unset.

Callosum uses `callosum.sock` beside the selected `journal.sock` on desktop
Unix. Its clients resolve the logical `<journal>/health/callosum.sock` address
through `solstone_core_callosum::endpoint_path`. A root without a runtime
namespace keeps its journal-local socket, which requires a filesystem that
supports Unix sockets. On Linux, give a development root on FAT/exFAT its own
private runtime directory with `SOLSTONE_JOURNAL_SOCKET`.
