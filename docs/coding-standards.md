# Coding Standards

## Language & Tools

- **Rust** in `core/`. `cargo fmt` / `make check-rust-fmt`. Clippy is part of
  `make ci`.
- **JavaScript** in convey-shell assets. `//` comments.

## Naming

Rust: modules, functions, and variables `snake_case`; types `PascalCase`;
constants `SCREAMING_SNAKE_CASE`. JavaScript follows the file it lives in.

## File Headers

Every `.rs` file starts with:

```
// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
```

JavaScript uses `//` for the same two lines.

## Development Principles

- **DRY, KISS, YAGNI.** Prefer the simple path.
- **Single responsibility.** One crate or function owns one write.
- **Self-contained.** No backwards-compatibility shims, fallback aliases, or
  deprecated parameter handling. Update every caller. For a journal format
  change, update the owning writer. Handle older data where the owning reader
  or writer encounters it. Leave rewrites to the write path. There is no
  general migration step at startup.
- **Trust journal resolution.** Never set `SOLSTONE_JOURNAL` from application
  code, agent prompts, subprocess environments, or service files. See
  [environment.md](environment.md).
- **Small focused commits.** Run git from the repo root, not `git -C`.

## Choosing a journal writer

Find the [domain owner](../AGENTS.md#l2--domain-write-ownership) first.
Call its writer so validation, indexing and recovery stay together.
For example, [`solstone_core_facets::append_action_log`](../core/crates/solstone-core-facets/src/action_log.rs)
also requests indexing after it writes a facet action.

For one setting in `config/journal.json`, use `mutate_journal_config` from
`solstone-core-journal-config-write`. In the callback, edit the locked map
and [report whether it changed](../core/crates/solstone-core-journal-config-write/src/direct_port.rs).
A missing file can start from defaults. A failed load stops the save.
When the save must stay with a journal root you already hold, use
[`mutate_journal_config_at_root_checked`](../core/crates/solstone-core-settings-web/src/config.rs).

Inside the owning module, choose the `solstone-core-journal-io` operation by
what needs to change.

| Task | Operation |
|---|---|
| Replace a file | Use `atomic_replace` for bytes you already have. `write_json` serializes a value and adds a trailing newline before replacement. |
| Update an existing value | Call `hold_lock` on the data path before reading. Keep the guard through the change and replacement. Atomic replacement alone can lose another writer's update. |
| Create only if absent | Use `write_bytes_exclusive`. Checking for existence before replacing leaves a race. |
| Publish a prepared file | Use `install_file` for a temporary file. `install_retained_file` skips source cleanup on failure. On Windows, a move can succeed before confirmation fails. Check both names before retrying. |
| Publish a directory | Populate it with `publish_staged_dir`. Choose `publish_staged_dir_exclusive` if even an empty directory that appears during staging must survive. |
| Reserve a job | Keep the guard from `acquire_file_lease` for the whole job. `Ok(None)` means the lease was busy. |

**Append one operational log record.** [`append_jsonl`](../core/crates/solstone-core-generate-wire/src/incomplete_answer.rs) takes or reuses the
file lock. If the last line lacks a newline, it finishes a valid JSON value
or saves a damaged tail in a `.wedged-` file before appending. It leaves
complete lines alone. An error can leave part or all of the new record on
disk. Check before retrying. Keep owner transcripts out of this repair path.

**Keep a held parent.** Pass the directory and a single name to the
[bound writer](JOURNAL_FILESYSTEM_CONTRACT.md#bound-publication) instead of
reopening the path. For a path-based replacement that needs confirmation,
inspect `atomic_replace_detailed`'s outcome. For create-only writes,
`write_bytes_exclusive_detailed` reports final name, durability and cleanup
separately. A caller can report an error after publication.

**Inspect without repairing.** CLI read verbs leave journal state alone.
Use `durability::observe_json_durable` for registered JSON or `inspect_jsonl`
to check lines. In writable mode, `durability::read_json_durable` can move
a damaged file aside according to its class, and `durability::read_jsonl_durable`
can rewrite a log under lock. Read-only mode skips those repairs.

## Local IPC

Use a channel inside one process and an owner-checked Unix socket or Windows named pipe between processes.
Use loopback TCP when a browser or external protocol needs it. Prefer an OS-assigned port.
The `local_ipc` repository contract checks direct TCP binds, `convey.port` paths, and Unix socket path limits.

## Dependencies

Workspace crates inherit from `core/Cargo.toml`. Do not add a Python
dependency or a `make install` step. `make install` is retired.

## Layer Hygiene

The L1–L9 invariants (read/write separation, domain write ownership, naming
contracts, CLI verb polarity) live in `AGENTS.md` §7. Read that table's
`core/crates/` rows. Its Python module names are gone.
