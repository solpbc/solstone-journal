# Think

Home-side processing after capture. The process is `solstone journal think`. There is
no Python think package and `make install` does not install one.

## Commands

| Command | Purpose |
|---------|---------|
| `solstone journal think` | Run generators and talents for a day via Cortex |
| `solstone journal supervisor` | Start the local services that feed Convey, Cortex, and background work |
| `solstone journal cortex` | Talent orchestrator |
| `solstone journal talent list` / `solstone journal talent show <name>` | List or inspect talent configs; `--prompt` prints the composed prompt |
| `solstone journal talent passages <name>` | Copy exact passages from an activity's source units ([`SOURCE_PASSAGES.md`](SOURCE_PASSAGES.md)) |
| `solstone journal brain status` / `solstone journal brain refresh` | Active-brain status and one bounded check |
| `solstone journal indexer` | Rebuild the search index |
| `solstone call transcripts read` | Read audio and screen transcripts for a day |

```bash
solstone journal think [--day YYYYMMDD] [--segment HHMMSS_LEN] [--stream NAME] [--refresh] [--flush]
solstone journal supervisor [--no-daily] [--no-cortex] [--no-spl] [--no-convey] [--no-schedule]
solstone journal talent list [--schedule daily|segment|activity] [--json]
solstone journal talent show <name> [--prompt] [--day YYYYMMDD] [--segment HHMMSS_LEN] [--full]
solstone journal talent passages <name> --day YYYYMMDD --facet NAME --activity ID [--json]
```

`--refresh` overwrites existing generator output.

## Talent schedule

Each talent's frontmatter `schedule` decides when it runs. Within one trigger, lower
`priority` runs first and equal priorities run together. `solstone journal talent list
--json` prints every talent's frontmatter.

| `schedule` | when it runs | talents, in priority order | what the owner sees |
|---|---|---|---|
| `segment` | each segment, after its media is processed | `sense`; `screen`, `documents`; `detection`, `possible_names`; `speaker_attribution` | Sense's activity line, possible-name labels beside the transcript, voice labels |
| `activity` | when an activity ends | `participation`; `work` or `conversation`, whichever the activity record selects | the story (its first sentence becomes the title), topics, participation |
| `cadence` | every `cadence_minutes` (5), only if a segment or activity finished since its last run | `pulse` | Home's pulse, including `needs_you` |
| `daily` | once a day at the scheduler's daily time (02:00 in the journal’s time zone by default) | `morning_briefing`; `entities_review`; `entity_suggest`; `entity_observer` | the daily summary (`morning_briefing`) and entity notes |
| `weekly` | once a week, for the week that just ended | `weekly_reflection` | the weekly reflection on Home, a weekly notification, and in search |
| none | when a feature asks | `entity_describe`; `linked_presence`, `linked_share`, `linked_share_activity` | entity descriptions, the sharing flow |

The `cadence` entry in `config/schedules.json` runs `solstone journal think --cadence` every
five minutes. Pulse skips a run, logging `talent.skip`, when its interval has not elapsed
(`interval_not_elapsed`) or nothing finished since its last run (`no_new_work`). Otherwise its
pre-hook gathers the segments and activities completed since then, and its output carries
`title`, `one_sentence`, `full_details` and `needs_you`.
An account whose first sentence names the owner, or calls them "he" or "she", is asked for
once more. If that one does too, the day's last account stays.

Pulse, the daily summary and the weekly reflection are written to be read. Stories, entity
notes and labels are records kept current in place. `entities_review` promotes recurring
entities to attached by itself, and `entity_observer` adds or corrects notes from
`entity_suggest`'s candidates without asking the owner.

Sense picks each segment's facets ([CORTEX.md](CORTEX.md) § Segment Talents and Facets), and
activities are tracked per facet from them, so a Sense error reaches every talent that reads a
segment's facets or its activities. When a story is written, its opening sentence replaces the
activity's title and description, unless the owner wrote the activity or edited that field. An
opening longer than 320 characters leaves both as they were. So a story that gets the activity
wrong also overwrites a description that had it right, and everything that reads either field
afterwards gets the story's line until a later story, an owner edit, or removing one of its
segments replaces it. Every talent runs on the one active brain, so changing it changes them
all ([PROVIDERS.md](PROVIDERS.md) § One Active Brain).

To test a talent's behavior, render its prompt with `solstone journal talent show <name>
--prompt` for a real `--day` and `--segment`, and set `debug.log_talent_requests` to `true` in
`config/journal.json` to keep the exact request each run sent ([CORTEX.md](CORTEX.md) § `generate_input`). Outputs land at
`chronicle/<day>/<stream>/<segment>/talents/<name>.<ext>` for segment talents and
`chronicle/<day>/talents/<name>.<ext>` for daily ones (see [CORTEX.md](CORTEX.md) § Talent Output).

## Talent inputs

Two principles decide what a talent reads. New talents and new segment sources
follow them.

**Segment talents sample to fit.** When a segment source can hold more than a
segment talent's context window, the journal samples it rather than clipping it:
it chooses what to read and how deeply, so the most important parts of the
segment are always indexed. Describe is the model. It categorizes every frame,
then gives detailed extraction to a bounded selection of frames in the
categories worth extracting ([SCREEN_CATEGORIES.md](SCREEN_CATEGORIES.md) § How
It Works, [OBSERVE.md](OBSERVE.md) § Vision input sizing). Sampling is enough
because an agent that finds a segment through what was indexed can still open
its original media where that is kept, and what matters in a segment usually
recurs often enough to be picked up. Speech transcripts are exempt: a segment's
transcript is small and spoken words always matter, so it is read whole.
Terminal, browsing and every new source need a sampling step, designed with the
source ([Terminal segments](#terminal-segments), [Browser segments](#browser-segments),
[Documents](#documents)). Fitting that trims an input is a last-resort guard that records how
much it left out as `partial_input`. It is never the design.

**Later talents build on segment results.** Activity, daily and cadence talents
read what segment talents produced, plus excerpts and quotes that code copies
verbatim from the sources, rather than reading raw segment data again. Small
segment data can go in directly, such as segment metadata, locations and short
transcripts. Work's literal screen notes are the pattern for copied excerpts
([STORY_INPUTS.md](STORY_INPUTS.md)).

Participation reads speech and Sense whole, up to three quarters of the floor,
and everything else sampled to the floor. This is a deliberate exception to
"later talents build on segment results", because segment results cannot yet tell
a person from an agent or an office title. Work and Conversation read their
original input only when it fits the floor, and otherwise saved segment results
with as much of Conversation's own speech as fits, on every backend ([STORY_INPUTS.md](STORY_INPUTS.md)). The Generate
boundary does the fitting ([GENERATE.md](GENERATE.md) § `overflow_text`) as the
last-resort guard.

The daily entity review reads at most 20 recurring candidates and 60 name pairs,
with each candidate's latest seven notes shortened to 480 characters. Candidates
rank by how often they recur, and pairs that touch a candidate or were already
proposed rank ahead of the rest; whatever is past those bounds is left for a later
day's review, if it still recurs, and the lowest-ranked pairs, then candidates,
are dropped until the packet fits the floor.

## Daily date coordinates

`--day` selects the analysis day. Daily artifacts, including `morning_briefing.json`,
remain under that day. A daily summary (`morning_briefing`) presents the following local calendar
morning: its sources use the analysis day, and it does not forecast the
presentation day or anything after it. Home reads exactly the preceding analysis day's briefing and links that generating run.
Late execution and retries do not change either coordinate.

Terminal work identity includes the source day from its event payload. The local
oplog partition records execution time; it does not replace an activity's source
day when completion crosses midnight.

### Daily completion and recovery

Daily completion records the evidence revision and effective talent contract that
each analysis consumed. New source text, derived evidence, or a relevant contract
change makes earlier results historical. A contract-only change re-owes today
and the seven preceding closed days; older accepted results stay kept unless
their evidence changes or the owner requests `--from-scratch`. A morning
briefing stays frozen from noon on the morning it is presented. Coverage and
execution use the same `accepted_reuse` decision, and the same
`unrecorded_briefing_kept` for a past briefing with no accepted result. The
raw-input marker still guards whole-day publication, but cannot prove that a daily
analysis consumed new evidence.

The daily unit record in `chronicle/<day>/health/daily-units/` retains the prepared
input, model result, owner actions, and publication receipts. A retry resumes that
plan under the unit's publication lock. A replaced worker cannot publish with its
old attempt token. Completed domain actions remain historical receipts after an
owner edits or deletes their results. If an interrupted action cannot be distinguished
from an owner change, recovery reports a conflict and preserves the current files.
Missing or changed required output files make coverage outstanding without replaying
already committed domain actions.

On ios, a day rebuild can continue after process loss once its segment and
activity work has completed and its input and receipts are verified. The request
retains its applicable daily units and their reset identities. Continuation keeps
accepted results, resumes retained publication work, and starts untouched units
even if they were current before the rebuild. Work lost before that boundary,
uncertain model outcomes and older claims without this provenance remain held
for owner review. Explicit Stop persists a hold before acknowledgement.

Publication also checks the admitted facet identity and entity attachment. Daily
write admission assigns missing facet IDs through the facet owner before capturing
evidence; read-only coverage checks do not migrate declarations.

First adoption covers the latest seven closed local calendar days. New days,
known dirty older days, and explicitly requested days also become eligible. Bounded
reconciliation finds later evidence changes on adopted days; untouched older history
remains unverified. Coverage distinguishes current, current-degraded, outstanding,
historical-unverified, and unreadable results. Unsupported daily hook contracts stay
unverified. Current bounded analyses retain their selection and exclusion information;
they do not assert that every entity was processed.

## Possible names

After Sense, every segment with a speech transcript (`audio.jsonl`, or its only
speech transcript) runs `entities:possible_names`. A published glow counts when
it has exactly one voice transcript (`glow-N.gtext`, or `glow-run-N.gtext` once a
run of joined parts is accepted), chosen by
`solstone_core_segment::glow::voice_transcript`, the same selection the owner's
glow view labels; its frame descriptions and typed words are never read. A glow
with no voice transcript is skipped as `no_transcript`, and one with several
separate voice clips as `glow_voice_clips`. Its pre-step finds
facet-attached registry entities whose name, alias or close spelling matches a
span of the speech (first-name and sound matches are found but, as evaluated, not
offered; an alias only for an entity filed under one of the segment's facets),
keeps capitalized words mid-sentence and, at the start of a sentence, only a
person's alias that no other entity matches and that is not an everyday word,
keeps at most twelve, and asks the
owner's active brain at temperature 0, with the prompt as the system instruction
and the packet as the only text, to answer `yes` or `no` for each against a schema
built for that request. Accepted spans are written to
`talents/possible_names.json` by `solstone-core-possible-names` and queued for
search; readers show an entry only while it still holds. On a glow, an agent
sees a possible name only when its grant also includes glows, and only as a
search hit: the agent's glow page shows no labels. Retrieval thresholds and
route switches are constants in
`solstone-core-talent-runtime/src/possible_names/policy.rs`.

Work and Conversation read an entry whose name is spelled differently from its
words in place of those words, through the same source-bound view as product
spellings (`solstone-core-talent-runtime/src/product_names.rs`); a quote with that
name must trace to the labelled words. Words that are a product name, or already
the name of another attached entity, stay as heard: they were right, and the
entity they name is the evidence. No other talent reads possible names. An
entry whose name only repeats its words is kept for search and shown to no
transcript reader.

A sidecar with the same transcript digest, registry revision and talent version
is fresh, and Generate is skipped. The registry revision also covers the segment's
own facet list, so a re-filed segment regenerates. No candidates skips Generate too and replaces
an older list with an empty one. A malformed answer fails the talent and writes
nothing. The talent never gates publication (`SEGMENT_NONGATING_TALENTS`).
`solstone-core __possible-names-packet <segment-dir>` prints, for evaluation, the
exact prompt, packet, schema and candidates a run would send, without calling
Generate or writing anything.

## Terminal segments

A terminal-only segment is sampled to fit the floor window, the way Describe samples frames ([Talent inputs](#talent-inputs)), for Sense and Screen, and Work also uses the same sampled reading whenever an activity stays under the floor or falls back to raw percepts because Screen is unavailable. Eligibility depends only on the segment's inputs: no transcripts, no talent outputs (for Sense/Screen), and every percept a tmux capture or the capture's desktop activity, each bound to the producer bytes it was rendered from. It never depends on the provider, model, endpoint or context window. Desktop-activity talent rendering omits internal storage coordinates (`stream`, `path`), and tmux screen headers omit the capture filename's session token so internal names are not read as networks or apps. Any other segment keeps the ordinary request.

Each tmux workspace's reading opens with its captured windows (not unrelated inactive background windows), then what was typed at the keyboard in order, then its entries in time order:

- **Already on screen:** a pane's whole screen at its first capture in the segment, labelled as earlier work: it shows what was there before the segment's own activity. When every non-empty line on a pane was already shown on that pane in the stream's previous segment (matching across grouped session aliases by tmux pane id) and the pane had no typed input or new output, the pane collapses to an unchanged notice instead of repeating earlier work. When no pane in the segment had typed input or new output, the reading states so explicitly.
- **New text:** the lines that appeared on a pane since its previous capture. A line is shown once, at its first appearance, so a screen redrawn every few seconds costs only what changed. A line the same pane showed in the stream's segment before is not new either when it comes back into view, as when an agent redraws its conversation or the owner scrolls back. A line rewritten in place (a spinner, a timer, a progress count, an input being typed) keeps one entry showing its latest version.
- **Typed:** keyboard input read from the terminal capture's cursor, not from any application's screen layout. An active pane with a visible cursor, outside a tmux pane mode, takes input on the cursor's row; dim text after the cursor is a placeholder or suggestion and is left out. A row counts as typed once its text changes under the cursor, so an unchanged prompt does not, and when the cursor leaves a row, what that row now shows is taken as what was sent. Frames captured without cursor fields have no typed input. The pane's echo of a typed line is dropped from its new text, so the owner's words are not repeated as the pane's output. Typed input is kept newest first, up to a fixed byte budget shared evenly across the segment's tmux sessions.

A session the owner lists in `output_sessions` shows it by the producer's `output_session` mark, which every frame of the session carries whether or not someone is using it; frames from producers before the mark show it only by at least one capture taken in on its output alone (the producer leaves the cursor out and keeps the pane mode). Unlisted sessions omit their session name from the workspace header and desktop-activity context, and Sense receives its listed-agent rule only when at least one session in the segment is listed, so ordinary attached or ephemeral sessions do not prime "The agent in …" output or read as apps. When a listed session has nothing typed at its keyboard in the segment, it gets a line under its header: nobody was at its keyboard, what appears is the work of the agent in that session, not the owner's, and a message written to the agent in its transcript is the owner's request to it (as when the owner drives the agent from another device). Each of its new-text entries is labelled as new text from the agent in that session. Sense then opens that session's summary with "The agent in" and the session name the line gives, rather than the bare past-tense verb it uses for the owner's own actions, so readers downstream don't credit the owner with it. A capture with the cursor means a client used the session; typing at it, not the cursor, decides which line it gets. When something was typed there, the line says instead that the owner typed requests to the agent in that session: what was typed, and a message written to the agent in its transcript, is the owner's request, and everything else is the agent's work. Its new-text entries carry the same label, and sense keeps the owner's request as theirs ("Asked the agent in qa to …") and writes what the agent then did with the agent as its subject. Captures from before the cursor fields carry neither and get no line.

Styling is dropped except strikethrough, which agent task lists use for finished steps. The capture's desktop activity (the focused pane's title, working directory, program and window) is listed once per distinct context, with how often it was seen, up to the most frequent 30. A short reading guide says what each kind of entry is, and that an assistant's or agent's text is that program's work.

The entries are then fitted to a budget fixed by design: the floor window's input budget for the talent (`compute_input_budget` of its `max_output_tokens` at `LOCAL_MIN_CONTEXT_TOKENS`) less everything else in the request, counted with the journal's tokenizer. Typed input is always kept. If the entries do not fit whole, one line cap applies to every other entry, the largest that fits: short entries stay whole, and a long one keeps its start and end with the number of lines left out (a first-seen screen keeps its end). Below the smallest cap, new-text entries are chosen by time spread (the last, the first, then each the farthest in time from those kept), and each run left out is named with its time span and size. The reading takes the place of the screen captures in the talent's ordinary request, which runs, validates and publishes like any output of that talent; a `terminal_reading` event records what was read and left out. For Screen it replaces batching: a terminal-only segment is one request with Screen's whole output budget. Generic fitting stays behind it as the disclosed last-resort guard.

A terminal-only segment also gets the screen-text record (`talents/screen_text.md`) that Describe builds from a screen's frames, written after Sense with the segment's other saved outputs. It holds each line a pane showed, at its first appearance, under a `MM:SS · terminal` heading: the new-text reading above without the separate typed entries, so typed input appears only as the pane echoed it. Lines are masked by the same best-effort credential masking as recognized text. Search and an agent holding the screen-text permission read it like any screen text. A segment with any other screen capture, or with recognition state, stays Describe's.

## Browser segments

Sense and Screen read a browser segment as what was in front of the owner. A page the browser marks as not in front of a focused window (a background tab, or a window behind another app) contributes no text: what such a page shows by itself, such as a live clock, a video's captions or an ad, is not what the owner read. Those pages are listed once per state, after the pages that were in front, under "Open, not in front of a focused window"; when no page in front sent anything, the reading says so first. Pausing the solstone app does not change what counts as in front, and pages from earlier extension versions, which carry no tab state, read as before. Work and Conversation read a browser activity through those reports, so a background page reaches them as the open-page list, not its text. The transcript viewer and agents see every page in full, each with its `context:` line.

A browser segment reads whole whenever the window holds it with the talent's whole reply. Past that, Sense and Screen read a smaller version the Generate boundary selects ([GENERATE.md](GENERATE.md) § `overflow_text`), so a window that holds the whole segment still reads it whole. It is built for the floor window. The app sends a new capture of every open page each period and when a page reloads, so a page's first capture stands whole and a later one adds only what is not part of a run of three lines the page already showed; cells repeat within a table or a feed ("talk", "14:20"), and dropping them alone runs one row into the next. If that fits, nothing else is left out and the result is not partial. Otherwise every page in front keeps its title, site and tab state, and the pages share one cap, so a short page stays whole. A long page shows its opening, its newest text, which is what later captures and changes added, and the start of sections spread evenly across it, with sentences before stand-alone links unless the page reads as a table or a feed, whose links are its content. A note at the top says so, a marker stands in each gap, and the result records what was left out as `partial_input`. Whenever a browser segment exceeds the floor budget, a `floor_reading` event records whether that reading was built (or why not), its size, and what it left out. Generic fitting, which keeps the newest entries, would lose page titles and the earlier pages. Sense's schema holds its reply to 40 entities and 12 topics, so a page that is one long list of names still leaves room to finish. A provider that cannot hold those bounds while generating keeps each list's first items (`x-truncate`), not a refusal.

## Documents

A segment's documents and notes read whole whenever the window holds them with the talent's whole reply. That covers an imported document, the files a watched folder brings in, notes, and files attached to an email. Past that, Sense reads a smaller version the Generate boundary selects ([GENERATE.md](GENERATE.md) § `overflow_text`), so a larger window still reads every page. Documents reads an imported document the same way.

The smaller version is built for the floor window, file by file. Documents or notes that arrived in one window are told apart by the headers their writer gives them. In a watched folder's segment, pictures' descriptions and transcripts are files too. One cap applies to every file, the largest that fits, so a short file stays whole beside a long one. Anything else in the segment stays whole.

A file over the cap keeps its header, its first pages up to half its room, where parties, dates and definitions are, its last pages up to an eighth, where signatures and schedules are, and the rest shared among the opening lines of pages spread evenly between them. A file without `## Page N` headings, such as a Word file, a text file or a long note, is read the same way over consecutive passages, each ending at a natural break. A file whose room is too small for that shows its opening. A line at the top of a sampled file says what is complete. Transcripts from a watched folder that share a window are read as one file, because nothing on disk marks where one ends.

The result records what was left out as `partial_input`. Whenever such a segment exceeds the floor budget, a `floor_reading` event records whether that reading was built (or why not), how many files and numbered pages it covered, its size, and how many pages or passages it left incomplete. Generic fitting, which keeps the newest entries, would keep only the last pages of the last file.

## Architecture

```
solstone journal sense (observe) → chronicle/YYYYMMDD/{stream}/HHMMSS_LEN/
       ↓
solstone journal think
   ├── solstone-core-indexer
   ├── solstone-core-thinking (generators)
   └── solstone-core-cortex → solstone-core __talent-worker
```

Owners:

| Concern | Crate |
|---------|--------|
| `solstone journal think` CLI | `solstone-core-think-cli` |
| generator scheduling and `load` | `solstone-core-thinking` |
| Cortex service | `solstone-core-cortex` |
| talent worker | `solstone-core-talent-runtime` |
| talent configs | `core/payload/solstone/talent/*.md` |
| import | `solstone-core-import` / `solstone-core-import-sources` |
| indexer | `solstone-core-indexer` |
| providers | [PROVIDERS.md](PROVIDERS.md) |
| Cortex events | [CORTEX.md](CORTEX.md) |
| Callosum | [CALLOSUM.md](CALLOSUM.md) |

Agents invoke journal data operations through `solstone call <app> <verb>`. See
[SOLCLI.md](SOLCLI.md).

### Search publication

Saving or removing journal content adds a durable path hint through
`solstone_core_indexer_store::todo::enqueue_path(journal, path)`. Producers do not
open SQLite or acquire its writer lease. Entity changes enqueue `EntitySearch`;
facet declaration changes enqueue `Reclassify`. Existing corpus-wide import and
restore operations enqueue `ScanFull`.

`solstone journal indexer drain` consumes due hints. It reconciles each path with
the current filesystem, including deleted children of a queued directory. One
persistent drain lock protects claims and crash recovery, while the SQLite writer
lease is released between bounded batches. The drain reads the list in snapshots
of up to 256 paths, newest day first, and reads it again before the next, so a
save made during a long backlog waits for at most one snapshot. Each snapshot
also serves at most one due corpus token, so a path backlog cannot hold one back;
the connections refresh (`Edges`) runs only once nothing else is left. Each key is
served at most once per drain, and a drain that has run two minutes yields when a
key it served has been saved again, so the next drain serves that save first. A
failed present path is retried three times, then left to the daily catch-all.
Failed removals and corpus tokens remain queued and retry hourly after that
limit, and Health reads failing while a token does. A stop by the drain's own
budget does not count as a try. Unknown entry kinds and fields are preserved for
newer versions.

The supervisor checks due hints every 30 seconds without relying on Callosum.
The same check queues a full pass (`@scan-full`) when the index file is absent
and the journal has something to index, so a missing index is rebuilt without a
save or a command. It queues a guarded one (`@scan-guarded`) when an older version
built the index. That pass changes nothing while so many days are missing from
disk that a light scan would keep their rows: it leaves the list, and the check
may queue it again an hour later. An older version queued an upgrade's pass as
`@scan-full`, so one from before this version first wrote the index is guarded
too, and so is the pass that builds an index anew. The owner's request to clear
removed days is `@clear-removed`, which never is. These questions can take
minutes on a large journal, so they run on a thread beside the supervisor's loop,
one at a time, and what they queue is found by a later check. Daily thinking first
runs a forced drain with its own ten-minute budget, then continues its talents
even if the wait expires, recording pending paths. Its later indexer phase drains hints too. The enabled
`search-catch-all` schedule runs a light `indexer --rescan` daily with a two-hour
cap, separately from daily thinking.

A light scan removes the search and connection rows of a day with no file left
on disk, as a full pass does, unless so many days went at once that a disk going
away is the likelier cause: every indexed day gone, or at least two days and a
quarter of the days indexed. A guarded scan keeps those rows (index status lists
them as `retained`) and records `retained_prune_guarded`, with `gone_days` and
`indexed_days`, on its receipt (`last_scan` in `indexer status --json`). The next
light scan that finds fewer days gone prunes and clears it; a scan that stops keeps
the last finding; `indexer --rescan-full` prunes regardless.
Mobile hosts supply the same drain capability in process, after thinking and from
their scheduled loop. Health reports queued work and how long the oldest has
waited, failed removals and tokens, and the age and repair counts of the last
finished light check. It reads behind when that check is over two days old and
the schedule has run it since without it finishing; a journal that was off has
no such run and does not read behind for it. A segment publication receipt
means its saved outputs were queued successfully; search visibility follows later.

### Calendar listing

Ingest queues each kept calendar note file on the search work list, and the
single index writer indexes it like any other path. Each note becomes a hit on
the day it was stored. The writer also keeps a listing: for every event identity,
rows under each day the event happens, built from the latest note received for
it (latest `changed_at` as an instant, then `removed` over `changed` over
`added`, then by file name). A removal lists nothing. A timed event belongs to
each local day it overlaps in the journal's zone, end exclusive; an all-day event
to its own dates; an event lists at most 366 days. The rows are filed under the
latest note's file, and replacing them happens in the same index transaction
that indexes the newer note.

The listing is derived from stored notes alone, so a rebuild yields the same
listing, and nothing outside the index writer writes it. Removing a segment
drops its notes and falls each affected event back to its latest surviving note.
Timed events are listed in the journal's zone as it is when they are indexed.
The zone is part of the mark the listing was written under, so when it changes
the next scan lists every calendar file again; a zone change made in Settings
queues a full pass so that happens at the next drain. The journal's usual
fallback zone applies when none is configured. While the settings file cannot be read, existing listing rows stay
as they are, the scan reports the failure once, and a note that arrives meanwhile
is listed once the file reads again.

A calendar file imported from an `.ics` export or a zip of them also joins the
listing. The importer writes calendar note files in the same format beside each
import window's transcript in the `import.ics` stream, one line per event or
expanded occurrence, and queues them for search alone: they ask for no
processing and mark no day as changed. The importer reads each event's `UID` as
its `event` (or derives a stable one from its content when there is none) and
its `RECURRENCE-ID` as its `occurrence`. It expands a repeating event's rule
up to a year past the import, keeping a series' most recent 5,000 dates, and
keeps each start's local wall time across daylight-saving changes, whatever the
machine's own zone; lines expanded from a rule carry `"expanded": true`. A
repeating event's lines keep the rule as `recurrence`, beside the English
`repeats` that search indexes, so a note opened in another language says the
rule in it; a line without `recurrence` shows its `repeats` as stored. An
override stands for its date only when it writes a line of its own. Each line's
`changed_at` is the instant that placed its event's transcript, `LAST-MODIFIED`
or else `CREATED`, in the journal zone's offset, and it must fall inside that
segment's own span rather than the 300-second grid; an import window closes
where the zone's offset changes, so a daylight-saving change never splits one
file's times between two offsets. Each line also names its `import` and when
that import happened (`imported_at`, the upload time from the import's record,
or for a record with none the time its first save recorded there). An event
whose change time is missing or unreadable, or whose `TZID` matches no zone,
directly or through the Windows zone names Outlook exports, writes no line, and
the import's summary counts it. One import writes at most 200,000 lines; the
summary counts the events past that limit.

Imported lines are listed only: the import's transcript stays the record of the
day each event was stored, so they add no stored-day hit, and like phone notes
they carry no facet. An imported calendar file that fails the note contract or
its segment's span is skipped and reported once.
Among imported lines, each import of an event defines it across the dates it
covers, for every older import: from its earliest written occurrence to its
latest, or, when it expanded the event's rule, to a year past that import.
Imports are ordered by `imported_at`, with the import id breaking ties, and an
import's line counts only where no newer import covers its date. So dates a
newer export dropped stay out of the listing even after a still newer import
that holds a single changed date, and an older import's dates outside every
newer span still count. Phone notes are never set aside by this rule, and
between them and the imported lines that count the latest `changed_at` still
wins. Re-saving an import replaces only that import's calendar files in its
segments. Spans are read from surviving lines, so removing every segment of an
import that holds an event lets the older imports' dates it covered count
again. A repeating event that a later export holds as a single event keeps the
older imports' dates outside that one date, since the newer import covers only
the date it holds. Calendars imported before this change wrote no calendar note
files, and nothing backfills them.

### Interrupted activity work

`think-cli::activity_work` persists unfinished talent names and accepted Cortex use
IDs under `health/activity-work/` before waiting for results. A per-activity claim
serializes dispatch and completion. Successful siblings are removed from the pending
set; final success publishes the existing input provenance before removing the work
record. A retry reattaches a running use or folds its durable finish before considering
a new dispatch. A changed input fingerprint starts a new unit set after previous uses
have stopped.

The supervisor checks due work once per minute and submits at most eight identities
through its existing task queue. Connection failures retry indefinitely, with delays
from one minute to one hour; explicit non-retryable worker errors remain pending for
repair or an explicit refresh. Retry discovery includes older pending records,
independently of segment or daily completion. On startup and date rollover, existing
connection failures from the current and previous source days are adopted without
replaying historical segments. Remote and deferred-processing modes do not drain this
queue. Activity failure counts propagate through the segment replay outcome.

## Prompt Context Configuration

Generators and talents accept an optional `load` key in frontmatter:

```json
{
  "load": {"transcripts": true, "percepts": false, "talents": {"screen": true}}
}
```

- `false` — do not load this source
- `true` — load if available
- `"required"` — load, and skip generation if nothing is there
- For `agents` only: a dict of agent names, e.g. `{"entities": true, "meetings": "required"}`. `{}` means no agents.

Inline template variables in the `.md` body:

- `$facets` — focused facet context or all facets
- `$activity_context` — activity metadata, segment state, analysis focus

Priority is required on every scheduled prompt. See [CORTEX.md](CORTEX.md).

## Schedules

`config/schedules.json` stores scheduler metadata and named entries. Daily maintenance defaults to 02:00 in the journal’s time zone. Settings → storage saves the owner's choice in `maintenance_time`. Earlier versions stored a model-selected time in `daily_time`, which the scheduler ignores. On new installations the weekly reflection runs at 03:15 on the first day of the week in the journal’s country. Other weekly jobs default to Sunday. Set `weekly_day` and `weekly_time` to change when weekly jobs run. This leaves the dates on the page unchanged. Named entries contain `cmd` and `every`, plus optional `enabled` and `max_runtime`. Writes go through `solstone-core-system`.

`solstone journal think --weekly --day YYYYMMDD` uses the date as a reference. It chooses the last completed week that ended on or before that date. Without `--day`, the reference is yesterday in the journal’s time zone. For example, with Spain selected, January 4, 2027 gives December 28 through January 3.

A direct `weekly_reflection` request takes the **first** date of a completed week. The writer checks that date again before saving. A pending correction can update its original page after a country change. Saved links still open the original dates. If the change leaves a gap in the last completed week, the journal fills it without another notification.

At every start, before the scheduler loads, the supervisor brings the file up
to date with what the journal ships: the built-in entries (`heartbeat`,
`weekly-agents`, `cadence`, `brain`, `facet-candidates`, `rebuild-edges`) are
added when absent, and the `maintenance:<routine>` entries generated from the
maintenance routine registry are reconciled, retired names removed and missing
routines added with their default cadence. Schedule sync also removes entries
that invoke retired commands. Other entries an operator edited or added
stay as they are, and an entry first added at a start waits for its next
cadence mark rather than running in the boot catch-up. `solstone journal maintenance
sync` performs the maintenance half on demand.

## Related

- [PROVIDERS.md](PROVIDERS.md) — one active brain, no fallback
- [CORTEX.md](CORTEX.md) — talent spawn and events
- [CALLOSUM.md](CALLOSUM.md) — message bus
- [PROMPT_TEMPLATES.md](PROMPT_TEMPLATES.md) — `$name` and related variables
- [GENERATE.md](GENERATE.md) — generate contract
