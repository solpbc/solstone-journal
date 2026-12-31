---
name: entities
description: >
  Tracked entities — people, companies, projects, tools, places — within facets.
  Detect, attach, move, merge/undo, resolve ambiguities, restore versions, update,
  alias, search, network, relationship history, entity history, overview.
  TRIGGER: entity, person, company, relationship, who is, contact, solstone call
  entities detect/attach/merge/search/network/history/overview.
---

# Entities CLI Skill

Maintain facet-scoped entity memory. Invoke via Bash: `solstone call entities <command> [args...]`.

**Environment defaults**: When `SOL_FACET` is set, all commands use it automatically. Same for `SOL_DAY` where DAY is accepted.

Common pattern:

```bash
solstone call entities <command> [args...]
```

## Entity Lifecycle

- **Detected**: day-scoped, ephemeral observations captured for a specific day.
- **Attached**: persistent entities tracked long-term in a facet.
- **Hidden**: entities the owner has hidden (`blocked: true`); do not detect, attach, or reuse. Explicit reads can still return them with their status.
- **Detached**: entities the owner removed; do not re-attach automatically.

Use `detect` for day-specific sightings and `attach` for long-term tracking.

## list

```bash
solstone call entities list [FACET] [-d DAY]
```

List entities for a facet.

- `FACET`: facet name (default: `SOL_FACET` env).
- `-d, --day`: optional day (`YYYYMMDD`).

Behavior notes:

- Without `--day`: lists attached (permanent) entities.
- With `--day`: lists detected entities for that day.

Examples:

```bash
solstone call entities list work
solstone call entities list work -d 20260115
```

## detect

```bash
solstone call entities detect TYPE ENTITY DESCRIPTION [-f FACET] [-d DAY]
```

Record a detected entity for a day.

- `TYPE`: entity type: `Person`, `Company`, `Project`, `Tool`, or `Place`.
- `ENTITY`: entity id, full name, or alias.
- `DESCRIPTION`: day-scoped description.
- `-f, --facet`: facet name (default: `SOL_FACET` env).
- `-d, --day`: day in `YYYYMMDD` (default: `SOL_DAY` env).

Behavior notes:

- If `ENTITY` matches an attached entity, detection uses its canonical name.
- Hidden entities are rejected.
- Duplicate detections for the same day are rejected.

Example:

```bash
solstone call entities detect "Person" "Alicia Chen" "Led architecture review" -f work -d 20260115
```

## attach

```bash
solstone call entities attach TYPE ENTITY DESCRIPTION [-f FACET]
```

Attach an entity permanently to a facet.

- `TYPE`: entity type: `Person`, `Company`, `Project`, `Tool`, or `Place`.
- `ENTITY`: name, or exact id. An alias isn't looked up: it makes a new entity.
- `DESCRIPTION`: persistent description.
- `-f, --facet`: facet name (default: `SOL_FACET` env).

Behavior notes:

- If already attached, command reports existing entity.
- Hidden entities are rejected.
- An entity detached earlier is put back.
- A person and anything else with the same name are two entities. `TYPE` says which is meant.
- When the name still fits several entities, the command fails and lists their ids. Use one of them as `ENTITY`.

Example:

```bash
solstone call entities attach "Company" "Acme Corp" "Primary platform vendor" -f work
```

## update

```bash
solstone call entities update ENTITY DESCRIPTION [-f FACET] [-d DAY] [-t TYPE]
```

Update entity description.

- `ENTITY`: entity id, name, or alias for attached entities; exact name for day-scoped detected updates.
- `DESCRIPTION`: new description.
- `-f, --facet`: facet name (default: `SOL_FACET` env).
- `-d, --day`: optional day (`YYYYMMDD`) to update a detected entity.
- `-t, --type`: with `--day`, the entity's type. Needed only when that day has the name as both a person and a place.

Behavior notes:

- Without `--day`: updates an attached entity.
- With `--day`: updates a detected entity for that day.

Examples:

```bash
solstone call entities update "acme_corp" "Primary vendor for identity services" -f work
solstone call entities update "Alicia Chen" "Discussed migration plan" -f work -d 20260115
```

## move

```bash
solstone call entities move ENTITY --from FACET --to FACET [--merge] [--consent]
```

Move an attached entity from one facet to another.

- `ENTITY`: entity name or partial match.
- `--from`: source facet.
- `--to`: destination facet.
- `--merge`: merge observations and relationship if an entity already exists in the destination.
- `--consent`: assert that explicit owner approval was obtained before the move (agent audit trail).

Behavior notes:

- Without `--merge`: fails if the entity already exists in the destination facet.
- With `--merge`: combines observations (deduplicated by content + observed_at) and preserves an existing relationship record; the source directory is removed afterwards.
- Both facets must exist.

Examples:

```bash
solstone call entities move "Alex Chen" --from personal --to work
solstone call entities move "Alex Chen" --from personal --to work --merge --consent
```

## aka

```bash
solstone call entities aka ENTITY AKA [-f FACET]
```

Add an alias to an attached entity.

- `ENTITY`: entity id, name, or alias reference.
- `AKA`: alias to add.
- `-f, --facet`: facet name (default: `SOL_FACET` env).

Behavior notes:

- Automatically skips aliases that equal the first word of the entity name.
- Automatically deduplicates existing aliases.
- Validates alias uniqueness across entities in the facet.

Example:

```bash
solstone call entities aka "Federal Aviation Administration" "FAA" -f work
```

## observations

```bash
solstone call entities observations ENTITY [-f FACET] [--oldest] [--limit N] [--all] [--json]
```

List durable observations for an attached entity.

- `ENTITY`: entity id, name, or alias.
- `-f, --facet`: facet name (default: `SOL_FACET` env).
- `--oldest`: order oldest first (default: newest first).
- `--limit`: maximum observations to return (default: 50).
- `--all`: show all observations across pagination boundaries.
- `--json`: return the raw JSON payload.

Example:

```bash
solstone call entities observations "Alicia Chen" -f work
```

## observe

```bash
solstone call entities observe ENTITY CONTENT [-f FACET] [--source-day DAY] [--observed-at TS] [--json]
```

Add a durable observation to an attached entity.

- `ENTITY`: entity id, name, or alias.
- `CONTENT`: observation text.
- `-f, --facet`: facet name (default: `SOL_FACET` env).
- `--source-day`: optional day (`YYYYMMDD`) when this was observed.
- `--observed-at`: optional timestamp (RFC 3339) when this was observed.
- `--json`: return the raw JSON payload.

### Observation Quality Guidance

Good observations (durable factoids):

- "Prefers async communication over meetings"
- "Works PST timezone, typically available after 10am"
- "Has deep expertise in distributed systems and Rust"
- "Reports to Sarah Chen on the platform team"

Bad observations (day-specific activity; use `detect` instead):

- "Discussed API migration today"
- "Sent contract for review"

Example:

```bash
solstone call entities observe "Alicia Chen" "Prefers design docs before implementation" -f work --source-day 20260115
```

## search

```bash
solstone call entities search [--query QUERY] [--type TYPE] [--facet FACET] [--since YYYYMMDD] [--limit N]
```

Search entities by text, type, facet, or detected activity since a day.

- `--query`: optional text query.
- `--type`: filter by entity type (e.g., `Person`, `Company`).
- `--facet`: filter by facet.
- `--since`: filter to entities detected on or after `YYYYMMDD`.
- `--limit`: maximum results.

Examples:

```bash
solstone call entities search --query "Chen"
solstone call entities search --type Person --facet work
solstone call entities search --since 20260115
```

## network

```bash
solstone call entities network ENTITY [--kinds KIND] [--facet FACET] [--day-from YYYYMMDD] [--day-to YYYYMMDD] [--limit N] [--evidence-limit N] [--include-principal] [--json]
```

Show one-hop recorded connections for a journal entity.

- `ENTITY`: entity id, name, or alias. Output uses the journal entity id slug.
- `--kinds`: optional edge kind filter; repeat the flag or comma-separate values.
- `--facet`: optional facet filter and resolution scope.
- `--day-from`, `--day-to`: optional evidence day bounds.
- `--limit`: maximum neighbors to show.
- `--evidence-limit`: evidence rows per neighbor.
- `--include-principal`: include the owner/principal entity when it would otherwise be hidden.
- `--json`: return the raw route payload.

Behavior notes:

- Empty output means the edge table exists but this entity has no recorded connections under the filters.
- Ranking counts only evidence dated up to today; with `--json`, each item carries an `evidence_class` of attendance, scheduled (linked by calendar entries only), semantic, mixed, or came-up. The text output marks only came-up. It means one of the two is a place that came up in the same entries, which doesn't mean anyone was there.
- If the edge index has not been built, the command tells the owner to run `solstone journal indexer --rescan`.

Examples:

```bash
solstone call entities network "Alicia Chen" --facet work
solstone call entities network romeo_montague --limit 10 --evidence-limit 2
```

## history

```bash
solstone call entities history ENTITY [PEER] [--kinds KIND] [--facet FACET] [--day-from YYYYMMDD] [--day-to YYYYMMDD] [--limit N] [--offset N] [--json]
```

Show newest-first evidence rows for one entity pair.

- `ENTITY`: entity id, name, or alias.
- `PEER`: optional peer entity. If omitted, defaults to the principal entity.
- `--kinds`: optional edge kind filter; repeat the flag or comma-separate values.
- `--facet`: optional facet filter and resolution scope.
- `--day-from`, `--day-to`: optional evidence day bounds.
- `--limit`: maximum evidence rows.
- `--offset`: pagination offset.
- `--json`: return the raw route payload.

Behavior notes:

- Evidence rows include day, edge kind, available label/anchor, source, and path.
- History is the full honest pair record, including future-dated evidence rows.
- Each response carries the pair's `evidence_class` (`attendance`, `scheduled`, `semantic`, `mixed`, or `came-up`), computed over every matching row, not just the returned page. It is null when no row matches. `with_place` is true when one of the two is a place: sharing entries with it means it came up, never a visit.
- If no principal entity exists and `PEER` is omitted, the command fails and asks for `PEER`.

Examples:

```bash
solstone call entities history "Alicia Chen"
solstone call entities history "Alicia Chen" "Sam Rivera" --day-from 20260601
```

## overview

```bash
solstone call entities overview [--kinds KIND] [--facet FACET] [--day-from YYYYMMDD] [--day-to YYYYMMDD] [--limit N] [--json]
```

Show the global recorded-connections overview.

- `--kinds`: optional edge kind filter; repeat the flag or comma-separate values.
- `--facet`: optional facet filter.
- `--day-from`, `--day-to`: optional evidence day bounds.
- `--limit`: maximum connected entities to show.
- `--json`: return the raw route payload.

Behavior notes:

- Use this before `network` when you need to know which entities are most connected.
- Ranking counts only evidence dated up to today; each item carries an `evidence_class` of attendance, scheduled (linked by calendar entries only), semantic, mixed, or came-up (a place, or something that shared entries only with places, which doesn't mean anyone was there; the row's type says which).
- The header reports total entities and whether the displayed list is truncated.

Example:

```bash
solstone call entities overview --facet work --limit 20
```

## merge

```bash
solstone call entities merge SOURCE_SLUG TARGET_SLUG [--commit/--no-commit] [--yes] [--keep-source-as-aka/--no-keep-source-as-aka]
```

Plan or execute a merge of two journal entities (e.g., collapse duplicate records after review). A merge can't be undone: no new entity can take the source's id. Identity versions from before the merge can't be restored.

- `SOURCE_SLUG`: entity slug to merge from (removed on `--commit`).
- `TARGET_SLUG`: entity slug to merge into (canonical).
- `--commit/--no-commit`: default `--no-commit`. Returns a JSON plan with no mutations. Pass `--commit --yes` to persist.
- `--yes`: required with `--commit`. Without it the command refuses. Show the owner the plan and get their approval first.
- `--keep-source-as-aka/--no-keep-source-as-aka`: default `--keep-source-as-aka`. Preserve the source display name as an alias on the target.

Behavior notes:

- Observations and aliases from source are merged into target with deduplication.
- If any other entity references `SOURCE_SLUG` in its alias list, the merge is rejected and the offenders are listed.
- If both entities have principals assigned, the merge is rejected.

Examples:

```bash
solstone call entities merge raelyn-brooks raylyn-brooks
solstone call entities merge raelyn-brooks raylyn-brooks --commit --yes
```

## ambiguities and resolve-ambiguity

```bash
solstone call entities ambiguities [--status open|resolved] [--json]
solstone call entities resolve-ambiguity AMBIGUITY_ID ENTITY_ID --yes [--json]
```

List persisted low-confidence entity questions and choose an existing scoped
entity. The list includes candidates and origin lanes. A recorded choice sticks
for later mutation runs. Never resolve to a hidden, missing, or out-of-scope
entity. `resolve-ambiguity` requires `--yes`.

## entity-history and restore-version

```bash
solstone call entities entity-history ENTITY_ID [--json]
solstone call entities restore-version ENTITY_ID VERSION_ID --yes [--json]
```

`entity-history` shows durable identity versions (create, update, restore,
merge, and merge undo from earlier versions of the journal). This is distinct
from `history`, which shows relationship evidence between two entities. Restore
only ordinary identity versions made after the entity's latest merge; merges are
permanent. `restore-version` requires `--yes`.

## Gotchas

- **`merge` previews by default.** Default is `--no-commit`: it emits a JSON plan without mutating anything. Pass `--commit --yes` only after the owner has approved the merge; it can't be undone.
- **`history` and `entity-history` are different.** `history` reads relationship evidence; `entity-history` reads restorable identity versions.
- **Undo and restore require explicit confirmation.** Pass `--yes`; the commands make no request without it.
- **TYPE is one of five.** `detect` and `attach` refuse anything but `Person`, `Company`, `Project`, `Tool`, or `Place`.
- **`observe` is for durable traits, `detect` is for day-scoped sightings.** Mixing them skews future entity context.
