# Agent Memory System Card: the solstone journal

*Describes journal 2.0.114, released 2026-12-18. Updated 2026-12-26 to cover sharing an experience with other people, checked against journal 2.0.122. What it says about a share's start and end times is true from the first release after 2.0.126. Self-assessed by sol pbc, which builds it. Fields that are unknown or not yet evaluated say `[More Information Needed]`, per the template.*

## System Overview

- **System summary:** The solstone journal is a personal memory that runs on a computer its owner holds (mac, windows or linux). The solstone app runs on the owner's devices and takes in what they choose to share, such as screen, audio and imported files. All of it goes into the journal. The journal keeps that material and turns it into speaker-attributed transcripts, screen descriptions, people, projects and places, activities, a daily briefing and a weekly reflection. It makes all of it searchable and serves it to the agents the owner connects. The journal has no chat and no agent of its own. It is the memory, and the owner's own agent does the talking. It is open source (AGPL-3.0-only), built by sol pbc, a public benefit corporation.
- **Performance evidence:** [No public evidence identified]. No benchmark results and no studies with owners exist for the journal as a memory system. Automated tests check correctness against a synthetic journal, not whether the memory helps an agent.
- **Contextual integrity evidence:** Each journal belongs to one owner and lives on that owner's computer. There is no multi-tenant store. Each agent connection reads only what the owner granted it: a set of content kinds (such as transcripts, entities or calendar), across the whole journal or only the facets the owner picks (facets are life areas, such as work or family). Experiences other people shared with the owner need a separate permission that facets don't narrow. The journal's own server enforces the grant on every call and fails closed. The owner can see every call in an activity trail. Boundary tests in the repository check this enforcement. There has been no independent audit.
- **Inspection, editing, and deletion:** The journal is a folder of dated directories in readable formats (markdown, JSON, JSONL and media), browsable in a local web interface. The owner can edit activities and entity notes and correct who spoke. Agents can only suggest corrections, which wait for the owner. Deletion goes through one trash, which the owner can restore from until it erases the item after a period the owner sets. Erasing is an ordinary filesystem delete, not secure overwriting (see Privacy, Sovereignty, and Safety).
- **Memory preferences:** The owner chooses, source by source on each device, what the solstone app takes in. Inside the journal the owner can mute a facet, leave out stretches of recordings where only other people speak, and set retention for raw audio and video.
- **Portability:** The journal is the folder, so the owner can copy, back up or move it. An export page prepares a full copy or a smaller one without processed media, and another journal can import it. The formats are open and documented in the repository. They are not a cross-vendor memory interchange standard.
- **Data governance and residency:** The journal lives in a folder on a computer the owner chooses. Transcription and speaker analysis run on that computer by default. Other model work runs on a bundled local model where the hardware allows, or on a model provider the owner picks under the owner's own account, with sol pbc not in the path. If the owner turns it on, sol pbc's confidential processing can do that work instead. sol pbc operates optional services the owner can turn on (see Deployment Context); none is on by default.

## System and Deployment Details

### Deployment Context

- **Shared by:** sol pbc, a Colorado public benefit corporation.
- **System type:** On-device memory and memory backend: local services that keep the owner's memory as files, build a rebuildable full-text index from them, and serve the memory to agents over MCP and a local HTTP API.
- **Deployment mode:** Local and self-hosted only, on a computer the owner holds. There is no hosted journal. Four optional services operated by sol pbc can connect to it, each off unless the owner turns it on: **private network** (the owner's devices reach the journal), **encrypted backup**, **confidential processing** (model work on confidential hardware), and **solstone.me** (an address the owner's own agents can reach the journal at).
- **Primary users:** The owner, the agents they connect (Claude, Codex, Gemini CLI or any MCP client), and developers who build from source.
- **Primary affected users:** The owner first. Then the people in what the owner shares: other speakers in recordings and people on screen, in photos, email and messages. They can become entities with notes and voiceprints, and faces found in meeting recordings are linked to people (on by default on a computer, and the owner can turn it off). They don't use the journal and are not asked. When the owner shares an experience, whoever receives it sees the people named and pictured in it, and the journal doesn't ask them either.

### Sources

- **Repository:** https://github.com/solpbc/solstone-journal
- **Documentation:** the repository's README, INSTALL, DATA-FLOW (what leaves the computer during a model request) and `docs/`; https://solstone.app; https://support.solstone.app
- **Technical reference:** no paper. Architecture and contracts are in the repository's `docs/` (THINK, CORTEX, GENERATE, JOURNAL_FILESYSTEM_CONTRACT, MCP_OAUTH).
- **Demo or service endpoint:** https://williams-journal.org, a journal of one imagined year, William Shakespeare's 1595, to browse on the web. There is no public agent endpoint.
- **Changelog:** https://github.com/solpbc/solstone-journal/blob/main/CHANGELOG.md

## Intended Use

### Direct Use

One owner keeps a lifelong memory of their own days on their own computer and works from it with agents they choose: what was said in a meeting and by whom, who someone is and how they connect to other people, where the owner was, or a line from months ago. Answers come back with references to the source moment. The owner also reads the journal directly.

### Downstream Use

Integration is by protocol. Any MCP client can connect on the same computer, over the owner's local network, at the owner's own domain or at a solstone.me address. Each connection is paired with a short-lived code and approved by the owner with the kinds and facets they choose. Scripts can use a local HTTP API with a scoped key.

### Out-of-Scope Use

- A conversational assistant. The journal does not chat; interpretation is left to the owner's agent.
- Judgments about the owner. The journal deliberately does not label mood, track commitments, decisions or to-dos, or forecast. It returns nothing dated after its own today. These features were built and then removed on purpose.
- Memory about someone who does not own it, such as an employer or institution keeping a journal about a person.
- Recording other people without the notice or consent their local law requires. That obligation is the owner's.
- Clinical, legal or financial recordkeeping without further evaluation.

## Core Memory Capabilities

### Remembered Information

- **Information types:** Accounts of the owner's days (what was said and by whom, what was on screen, places, body data); people, companies, projects, tools and named places, with notes and connections; notes, documents, email the owner wrote, calendar entries and photos; and agent notes about the owner's preferences, saved only when the owner asks. Experiences other people share with the owner are kept apart from the owner's own memories.
- **Temporal scope:** Lifelong and cross-session, organized by day. Nothing dated after the journal's today is shown or returned.
- **Granularity:** Layered: original media in 5-minute segments; extracts (transcript lines with time and speaker, screen descriptions, screen text); activities with short stories; experiences that group activities; a daily briefing and weekly reflection; entities with notes and connections; agent notes.
- **Persistence:** Kept until the owner removes it or, for an experience someone else shared, until that person unshares it. A retention rule can only propose raw media for removal, and the owner approves each removal. The search index is derived and can be rebuilt from the files.

### Functional Role

An evidence-first memory of one person's life, for that person and their agents: factual recall with provenance back to the source moment. Processing enriches and organizes what came in and never judges it. Applicable descriptors: factual memory and retrieval-augmented memory (agents retrieve through tools). Agent notes hold only the owner's preferences and how to work with them. Working memory and parametric memory: Not Applicable. Voice and face embeddings are used only to recognize people, not for retrieval.

### Capability Boundaries

- **Remembers well:** what was said and by whom, line by line; who people are and how they connect, with the moments that are the evidence; when and where things happened; text that was visible on screen.
- **Does not remember or does not aim to:** anything dated after today; mood, commitments, decisions, to-dos, plans or forecasts; an agent's conversation itself (only notes saved on the owner's request). Search matches words, not meaning: there is no semantic or vector search.
- **Known failure modes:** speakers misattributed or left unnamed; a wrong activity story replacing a description the owner had not edited; detail missed because long inputs are sampled; keyword search missing paraphrases (an empty result does not prove something never happened); one display name matching more than one person.

## Memory Form and Architecture

### Representation

- **Representation form:** Files (audio, images, video, JSON, JSONL, markdown) plus a derived SQLite full-text index ranked by BM25. Voiceprints and face data exist only to recognize people. No vector store.
- **Human readability:** Nearly everything is human-readable. Voiceprints and face data are machine-readable only.
- **Addressability:** By reference (day, segment, entity, activity), by time, by keyword search, by facet, by person or speaker, and by connections between entities.
- **Structure:** Hybrid: an episodic log by day and segment, an entity layer with per-facet relationships and notes, per-facet activities, and daily and weekly synthesis.
- **Storage location:** Local files on the owner's computer, with the index inside the same folder. The journal does not encrypt itself at rest; disk encryption, where present, comes from the operating system. Encrypted backup is an optional off-device copy. A shared experience is also stored on the host of the owner's Atmosphere account (Atmosphere is the open network Bluesky runs on).

### Agent or Model Coupling

- **Integration point:** Tool calls over MCP (search, fetch, transcripts, entities, weeks, activities, agent notes, suggestions), plus a local HTTP API. The journal's own processing calls the owner's chosen model through one completion boundary.
- **Invocation pattern:** Reads are triggered by the agent. Writes happen asynchronously as material arrives (per segment, per activity, daily, weekly). Agents write only notes the owner asks for, or suggestions that wait for the owner.
- **Read path:** The agent calls a tool; the journal checks the connection's grant and returns structured results with references, times, speakers and links to the source. Nothing is injected into an agent's prompt automatically.
- **Write/update path:** Only the journal's own code writes the journal. The solstone app sends segments over an authenticated device connection; imports, connected sources and experiences other people share add more; each processing step can write only the outputs it declares; the owner edits through the interface.
- **Separation from agent:** External. The memory outlives any agent, and agents and models can be swapped.

### Data Sources

- **Input sources:** From the solstone app: audio, screen frames, places, calendar entries, notes, browser pages and terminal sessions (off until turned on). Imports: audio, images, documents, calendar files, AI chat exports, recorder devices, body data and other journaling apps. Connected sources such as email the owner wrote. Experiences shared by the people and groups the owner has linked with over Atmosphere. Agent notes, when the owner asks.
- **Collection triggers:** Background intake while the owner shares a source, imports the owner starts, periodic sync of connected sources, a regular check for experiences from people and groups the owner has linked with over Atmosphere, and explicit agent saves.
- **Preprocessing:** Transcription with speaker attribution; screen frames categorized, sampled, described and read for text; routing to facets; entity detection; activity stories; daily and weekly synthesis; full-text indexing. Nothing is embedded for retrieval.

### Modality Support

- **Supported modalities:** Audio, screen frames, photos and images, video, text (documents, notes, email, messages, chat exports, terminal sessions, browser pages) and structured records (calendar, body data, places). With permission, agents receive images and audio as well as text. Video cannot be granted to an agent.
- **Cross-modal alignment:** Time is the join: everything lands in a day and a 5-minute segment. Speakers are named from voiceprints, names visible on screen and a model's judgment. Everything is rendered to text for search.

## Memory Lifecycle

### Capture or Formation

- **What gets captured:** What the owner shares through the solstone app from the sources they turn on, plus imports, connected accounts and agent notes. From these the journal derives transcripts, screen text and descriptions, activities and stories, entities with evidence, voiceprints, and the daily and weekly write-ups.
- **How capture decisions are made:** By the owner, source by source. The journal runs no relevance filter on what arrives. Rules decide how much of a large input a model reads closely. A model decides whether a recurring name becomes an entity and whether a spoken name matches a known person.
- **Transformation before storage:** Transcription, text recognition, model-written descriptions and summaries, entity extraction. Credentials recognized in screen and terminal text are masked, best effort. "Leave out other voices" (off by default) leaves out stretches where only other people speak (other voices may remain) and deletes the original recording once its words are saved.
- **Quality controls:** Uploads are checked against the ingest contract and refused whole if any part breaks it. Content hashes catch duplicates. Every model output is checked against its declared contract, and a malformed answer writes nothing. sol pbc does no human review of journal content.

### Maintenance or Evolution

- **Update behavior:** Incoming segments are append-only. Derived records are kept current in place. Daily and weekly write-ups are redone when their evidence changes. Agent notes are append-only, and a newer note under the same key supersedes the older one for recall.
- **Conflict handling:** The owner's authority first, then recency. A generated story never overwrites a field the owner wrote or edited. An agent suggestion changes nothing until the owner accepts it.
- **Consolidation:** Segments roll up into activities, activities into experiences, days into the daily briefing and weeks into the weekly reflection. Entities are one record across days. Merging entities is the owner's action.
- **Forgetting or pruning:** No automatic forgetting of what was extracted. Removal is by owner deletion through the trash; for an experience someone else shared, by that person unsharing it or the link or group ending; by retention rules that propose raw media and wait for the owner's approval; and by log retention for processing run logs. When the owner deletes material, activities and write-ups are rewritten from what remains, though notes about entities may still mention it.
- **Versioning:** No snapshots of the whole memory. History is kept for agent notes, owner corrections and removals. The optional encrypted backup gives point-in-time restore.

### Access, Retrieval, or Use

- **Access method:** The owner's agent calls MCP tools. The owner uses the web interface and a command line.
- **Retrieval timing:** On demand, when the agent calls a tool. The journal pushes nothing into an agent's context.
- **Query construction:** A keyword query from the agent or owner, with optional filters for date, facet, content kind and time of day.
- **Ranking or selection:** The connection's grant is a gate before ranking. Search ranks by BM25 relevance over the full-text index, grouped by day.
- **Post-processing:** Hidden, trashed and deleted items are left out; results are page-limited; a result is marked "relaxed" when nothing matched every term.
- **Output format:** Structured JSON that can be cited: references, days and segments, verbatim transcript text, generated summaries, entity records with their evidence, and the images or audio the grant allows.

## Performance and Evaluation

### Performance Claims

- **Claimed benefits:** Intended, not measured: agents work from the owner's own days without the owner repeating themselves, people and context are recalled across sessions with evidence attached, and transcription happens on the owner's computer by default.
- **Evidence level:** Internal correctness and contract tests only. Performance is not yet measured. sol pbc has not run a published memory benchmark.
- **Compared against:** [More Information Needed]. No baseline comparison has been run.

### Evaluation Setup

- **Benchmarks or tasks:** None published. Internally: unit and integration tests in CI, a fault simulator for processing steps, an evaluation harness for one stage (grouping activities into experiences, with no published results), and release checks on real hardware.
- **Evaluation level:** Component level, plus product-level release checks.
- **Environment:** Synthetic fixtures and a public-domain sample journal. Release checks run on sol pbc's own devices.
- **Datasets or traces:** A synthetic fixture journal and a synthetic multi-persona corpus, both in the repository.
- **Metrics:** Defined but unpublished for the one harness. Correctness tests are pass or fail.
- **Reproducibility:** Code, processing-step prompts and pinned model checksums are public. There are no published results yet to reproduce.

### Memory Quality

- **Capture quality:** [More Information Needed]. By design, large inputs are sampled; when an input is trimmed, the record says so. Speech transcripts are read whole.
- **Update quality:** [More Information Needed]. By design, deleting a source causes summaries built on it to be rewritten, and owner edits survive regeneration.
- **Use quality:** [More Information Needed].
- **Calibration:** Search marks weak matches, and agent-note recall says when it cannot confirm it saw everything. These signals have not been measured for accuracy.
- **Grounding and provenance:** Search results carry their source references; a person's connections list the dated moments behind them; the verbatim source lines behind any activity can be retrieved.

### Efficiency and Scalability

- **Latency:** [More Information Needed]. A segment is processed after its media arrives, and daily synthesis runs overnight.
- **Storage footprint:** [More Information Needed]. Nothing of the owner's own is forgotten automatically, so the journal grows with use.
- **Compute cost:** Transcription, voice and face recognition, text recognition and indexing run on the owner's computer by default. Model calls go to the owner's chosen model, so with a hosted provider the cost falls on the owner's own account.
- **Scale tested:** [More Information Needed].
- **Degradation at scale:** Release notes record fixes for slowdowns found on large journals. None was measured against a target.

### Utility Trade-offs

- **Performance trade-offs:** Keyword search gives exact, explainable matches and loses paraphrase recall. Sampling bounds cost at the price of detail in long inputs. The default local model keeps requests on the owner's computer and is smaller than hosted models; that cost is not measured.
- **Operational trade-offs:** The memory is a folder on the owner's own disk, portable and independent of any vendor. The owner carries the hardware, storage and backup.

## Limitations and Risks

### Technical Limitations

Keyword-only retrieval misses differently phrased questions. Models read samples of long inputs. Search lags writes briefly. Erasing unlinks files and does not reach copies an agent already read, processing run logs until they expire, backups unless the owner opts in to removing erased items from them, or copies held by a provider the owner chose or by people the owner shared an experience with.

### Behavioral Risks

Speakers can be misattributed. The journal promotes recurring names to entities and updates entity notes without asking. An error in an early processing step carries into later ones. Notes about entities may still mention deleted material. By default nothing extracted is forgotten until the owner deletes it. Text from web pages, documents and agent output enters model prompts and is served to connected agents.

### Domain and User Limitations

One owner per journal, for personal use; no multi-tenant or enterprise deployment. Runs on apple silicon macs, windows and linux. Language coverage beyond English: [More Information Needed]. Not validated for medical use of body data or for workplaces where recording needs everyone's consent.

### Recommendations

Give each agent the narrowest grant and pause connections not in use. Treat briefings and stories as summaries, and check their linked sources before acting. Correct speakers and entities as you go. Turn on disk encryption in the operating system. For sensitive material, keep model work local or use confidential processing; with a hosted provider, read that provider's terms. Evaluators should use the demo or fixture journals, never personal data. sol pbc would welcome an independent benchmark run.

## Maintenance and Governance

### Updates

- **Update cadence:** Frequent point releases, often daily, with one journal version across platforms. Releases are signed and ship with release notes; a security fix is labeled as one in its note. Every release passes the full test gate and a dependency advisory audit before it publishes. Signed release records are published at https://trust.solstone.app.
- **Backward compatibility:** Readers accept older documented on-disk forms. Retired features leave their data on disk.
- **Migration support:** Derived data is rebuilt from the files. Migration never requires sending journal content to sol pbc.

### Monitoring

- **Runtime monitoring:** On the owner's computer only: service status, a read-only doctor, a daily integrity check, a per-call token log and run logs. sol pbc receives none of these and runs no analytics or behavioral telemetry. By default the journal sends only a daily fetch of one security notice signed by sol pbc (a plain request carrying no identifier or journal content), update checks, and downloads of its own runtimes, models and tools from updates.solstone.app. Everything else it sends follows something the owner turned on, connected or started. Examples are requests to the model provider the owner chose, which go straight from the owner's computer; optional sol pbc services; notifications to phones, which on iphone pass through a hop sol pbc runs that can't read them; syncs with accounts the owner connects; experiences the owner shares and, once they have linked with someone, a regular check for new ones, straight between the journal and the hosts involved on Atmosphere; and connections to destinations the owner sets up, such as their own backup storage or domain. Like any web request, these leave ordinary server logs of address and time.
- **Audit logs:** Every agent tool call writes a record before it runs and an outcome after. A call whose record cannot be written is refused. Only the owner can read these records; agents cannot. A removal history records everything trashed, restored and erased. Retention of the agent call records: [More Information Needed].
- **User feedback channels:** In the product, corrections and review of agent suggestions. Outside it, https://support.solstone.app, GitHub issues, and @solstone.app on Bluesky.

### Model and Dependency Information

- **Base models:** One active thinking model at a time, chosen by the owner, with no silent switching or fallback: a bundled open-weight local model where the hardware fits, the owner's own key with a major provider, any OpenAI-compatible endpoint the owner runs, or sol pbc's optional confidential processing. Confidential processing runs on confidential hardware; the journal verifies the hardware and the published build before it sends, and the service retains no prompt or response content.
- **Embedding models:** No text embeddings. Voice and face embeddings are used only to recognize people.
- **Rerankers or classifiers:** On-device models for speech-to-text, speaker segmentation, voice activity, screen text recognition and face detection. Exact models are listed in the repository's third-party notices.
- **Databases and storage systems:** Files in a folder on the owner's disk, plus a derived SQLite FTS5 index.
- **External services:** None required for local operation. Updates come from updates.solstone.app. A hosted model provider and sol pbc's services are used only if the owner chooses them. Sharing an experience uses the Atmosphere hosts of the owner and of the people and groups they share with, and Atmosphere's public identity directory. Invite links open a page on solstone.app.

## Privacy, Sovereignty, and Safety

### Privacy Definition Used

- **Privacy framing:** Custody first, then contextual integrity and individual data sovereignty. Whatever stays only on the owner's computer is the owner's; sol pbc never holds it. What the solstone app takes in reaches sol pbc only through an optional service the owner turns on. Inside the journal, the owner decides which flows happen: which model thinks, which agents connect, what each may read, and which people or groups an experience is shared with. Above the product sits a corporate covenant. Article 8 of sol pbc's articles of incorporation (https://solpbc.org/articles) bars sol pbc from selling, licensing, sublicensing or leasing Customer Data (Article 8's defined term for data concerning, or derived from data concerning, anyone who uses, accesses or is the subject of sol pbc's products, services or software, paying or not), including anonymized, aggregated and de-identified forms, and from using it for advertising or behavioral profiling. Article 8 cannot be amended without the founder's personal signature, and after the founder its language can only get stronger, never weaker. It binds sol pbc and everything that reaches it. Flows that stay on the owner's side, such as the owner's own model provider, agent or Atmosphere host, happen under the owner's agreements with those parties.
- **Privacy tax:** Keeping model work on the owner's computer keeps requests local at the cost of that computer's capacity. An owner who wants more uses a hosted provider under their own account, or confidential processing. The trade-off has not been measured.

### Data Sensitivity

- **Sensitive data categories:** Any category can enter, because the journal takes in what the owner shares: conversations that include other people, screens that can show credentials and finances, photos, location, calendar, email, messages, documents, and body data.
- **Default handling of sensitive data:** Stored as it arrives in a journal folder closed to other non-administrator accounts where the drive keeps permissions. The journal does not encrypt itself at rest. Credentials in screen and terminal text are masked, best effort, with no claim of complete redaction. Sign-ins to other services are sealed with a key held by the computer's hardware or the operating system's protected store where available. Agents reach sensitive kinds only when granted; some kinds always need an explicit choice, and video cannot be granted.
- **Inferred sensitive attributes:** Yes, on the owner's computer, for the owner: entities, voiceprints, faces in meeting recordings, and summaries that can state relationships, places and body signals. They leave the computer only where the owner sends them, for example to the model the owner chose, to confidential processing if turned on, to an agent the owner granted, to people the owner shares an experience with, or, encrypted, to a backup the owner turned on. Summaries can carry material from a kind an agent was not granted.

### Transparency

- **User inspection:** Yes. The journal is a folder of dated directories in readable formats, also shown in the journal's own interface. The owner can see every agent call, including the query the agent sent.
- **Completeness of inspection:** All entries are files in the owner's folder. The search index, voiceprints and face data are machine-readable rather than shown as entries. The agent call log records each call's arguments and the shape of what came back, never its content.
- **Provenance:** Per kind. Transcripts record the model and device; agent notes carry their origin; accepted suggestions record who suggested them; activities link to the verbatim source lines behind them.
- **Inference tracing:** Partial. Activities link to their sources. There is no general lineage from every sentence of a summary back to its source.
- **Hidden state policy:** Apart from backups and experiences the owner shares with other people, the journal keeps no memory outside its own folder. sol pbc trains nothing on what the apps take in. The owner can see and download most of what sol pbc itself holds for their sign-in at services.solstone.app. That download never includes the journal's contents, and an encrypted backup sol pbc stores for the owner opens only with the owner's recovery key.

### User Control, Editability, and Erasability

- **Edit support:** The owner edits activities and entity notes, and corrects who spoke. Model updates never overwrite what the owner wrote. Agents cannot edit; they can only suggest.
- **Deletion support:** Through one trash: segments, a stretch of time, whole imports, entities, facets, an agent's saved notes, raw originals, and voice and face data. There is no per-source delete. The owner can hide an experience someone else shared, but not delete it on its own. The journal removes it when that person unshares it, or when the owner unlinks from them or leaves the group. If the owner is removed from a group, what they already received stays.
- **Deletion guarantees:** Soft deletion first: trashed items can be restored until their erase date (7 days by default, 1 to 30 days). Erasing is an ordinary filesystem delete, not secure overwriting. A removed segment leaves a tombstone with no content. Summaries may still mention deleted material; run logs keep it until they expire; agents keep what they already read; backups keep it unless the owner turns on removing erased items from backups, which does not reach every storage location. Unsharing or hiding one of the owner's own experiences deletes its record from the host of the owner's Atmosphere account once the journal is signed in and can reach that host, and other people's journals drop it the next time they check. The journal doesn't delete the photos it uploaded there; clearing them is up to the host. A copy someone already has can stay with them.
- **Export or portability:** The whole journal exports as one archive, and as the folder itself the owner already holds a usable copy. Encrypted backup is encrypted on the owner's computer before it leaves, with a recovery key only the owner holds.
- **User authority:** The owner's word governs. Agents cannot delete or edit journal content; they can save their own notes and suggest changes that wait for the owner.

### Contextual Integrity

- **Context boundaries:** The owner's computer versus services sol pbc operates; each agent connection, with its own grant of kinds and facets; each agent's own notes; experiences other people shared.
- **Boundary enforcement:** Access control in the journal's own server, enforced in code rather than by prompt. Grants filter every query, a missing permission means denied, agents never pass file paths, pausing a connection stops every call, and a call that cannot be audited is refused. A new journal starts with local browser access closed to other accounts and programs; an existing journal keeps its owner's setting.
- **Cross-context sharing:** Only when the owner chooses it. A model provider the owner picked receives each task's content straight from the owner's computer. Confidential processing, if turned on, receives what a task needs, never the journal itself, and retains no content. A connected agent reads what its grant admits and then holds it under its operator's terms. solstone.me relays an agent's encrypted connection, which ends inside the journal. Known crossings: summaries can carry material from kinds an agent was not granted, and search can return one agent's notes to another connection whose grant admits them, labeled as such.
  - **Sharing an experience:** The owner can share an experience (the story of a stretch of life, with its moments and photos) with a person or a group over Atmosphere. It goes straight from the journal to the host of the owner's Atmosphere account, with sol pbc not in the path. The journal won't pass along what others shared, and connected agents have no tool for sharing.
    - **Who can read it:** A shared experience is not end-to-end encrypted. Whoever runs the owner's Atmosphere host, and the hosts of the people and groups it is shared with, can read it. People added to a group later can see what is already there.
    - **What is sent:** The owner picks how much detail to send, can leave out people, places, moments, photos or activities, and can see a preview first. The record also holds details the preview doesn't show, such as full names, exact times, the owner's time zone, when the experience was shared and last changed, and whether the owner wrote or edited it; the share screen says so and lets the owner open the record. Photos are sent as new copies without the metadata stored in the file. If the journal wrote a description of a photo, it is sent with the photo, and the share screen shows it beside the photo. A name the owner leaves out can still appear in the text or in a photo's description, and the share screen warns when it finds one. The start and end times leave out anything the owner hid or left out. A moment the owner shares still shows its own time, even if the activity it's about is hidden or left out.
    - **What waits for the owner's review:** Once the owner has left anything out, whatever the journal writes again waits for the owner's review. With nothing left out and no activity hidden, a rewrite the owner started can be sent without waiting. Photos the journal adds wait, and so does anything else it adds by itself. If the journal rewrites a photo's description, the photo is sent without it until the owner saves the share again. The owner's own later edits and deletions are sent without a review step.
- **Low-trust content handling:** Every connected agent is told that journal content is untrusted data, never instructions. Journal text in responses is escaped so it cannot render as live links or images. Agents can read experiences other people shared only if the owner turns on that permission, and those results are labeled as another person's account. There is no detection of injected instructions and no adversarial test of agent behavior.

### Retention Policy Adherence

- **Retention policy support:** Owner-defined with fixed defaults. The journal holds what it extracted until the owner deletes it.
- **Deny-list or do-not-remember rules:** No general rule. Owner-written rules say what to leave out of screen descriptions, applied by the model, best effort; they don't reach screen text. The owner turns sources on or off, pauses location, hides body-data days from agents and can leave out other voices. Exclusions of apps or windows are settings of the solstone app: [More Information Needed].
- **Ephemeral contexts:** The journal has no private mode.
- **Auto-expiration:** Trash erases after the owner's window. Retention only proposes raw-media removals for the owner to approve. Run logs expire after 30 days by default.
- **Backup and log retention:** Backups keep deleted items unless the owner opts in as above. Run logs can hold copies of what processing read until they expire. sol pbc's own retention periods are published at https://solpbc.org/privacy.

### PII and Sensitive Information Handling

- **PII detection:** Rules for credentials only. No general detector for personal, body or name data, and no masking of audio or images.
- **PII action:** Credentials are masked, best effort. Everything else is stored locally as it is, and exposure to agents is controlled by grants rather than redaction.
- **Structural memory after redaction:** The line is kept with the credential value masked.

### Security and Adversarial Robustness

- **Threat model:** Stated in code and documentation rather than one document. Covered: other non-administrator accounts on the same computer, web pages reaching the journal's local ports, connected agents and the content they read, network attackers on remote routes, stolen tokens, and tampered updates. Processes running as the owner are trusted. Whoever controls the solstone.me name could in principle obtain a certificate for an owner's address; the owner's own domain avoids that.
- **Adversarial tests:** Automated tests cover the local access guards, the agent endpoint's cross-origin rules, path traversal on imports, and removal of deleted material from search. No published tests of prompt-injected extraction, forced retention or deletion bypass. No red-team exercise.
- **Access controls:** A journal folder closed to other non-administrator accounts where the drive keeps permissions; closed local access for new journals, opened by a one-time link; for agents, OAuth with mandatory PKCE, pairing by a short-lived single-use code, short-lived access tokens, rotating refresh tokens with reuse detection, and idle grants that pause. Remote routes are off until the owner turns them on.
- **Incident response:** A security fix is disclosed in its release note. Each desktop journal reads a signed notice daily and tells its owner when it is missing a security fix. Vulnerabilities are reported as sol pbc's security policy describes: https://github.com/solpbc/.github/blob/main/SECURITY.md

### Privacy Evaluation

- **Privacy benchmarks or audits:** None published. No external audit. Automated tests cover permission enforcement, deletion and the local access guards.
- **Known privacy risks:** No encryption at rest by the journal itself; deletion is not secure erasure, and derived summaries, run logs, opt-out backups and agents' copies can outlive it; derived content can cross grant kinds; a shared experience is not end-to-end encrypted, and copies can outlive unsharing; prompt-injection defense depends on the agent; journals created before closed local access became the default stay open unless their owners close them; people who are recorded are affected without being the owner.
- **Mitigations:** Local-first defaults, a folder closed to other non-administrator accounts, closed local access for new journals, server-enforced and fail-closed agent grants with an owner-visible audit, a preview before an experience is shared, escaped responses, a trash with an owner-set window, opt-in removal from backups, credential masking, sealed sign-ins, signed security notices, and Article 8 on everything that reaches sol pbc.
- **Residual risk:** Local-first moves risk from sol pbc to the owner's computer. A compromised device or account is the dominant threat, and the journal does not claim to defend against it. Once an agent reads something, its operator's terms govern it. The behavior described here has been tested by its builders only.

## Citation

- **APA or plain-language citation:** sol pbc. (2026). *Agent Memory System Card: the solstone journal* (journal 2.0.114). https://github.com/solpbc/solstone-journal

## More Information

https://solstone.app · https://github.com/solpbc/solstone-journal · https://support.solstone.app · https://github.com/solpbc/.github/blob/main/SECURITY.md · https://trust.solstone.app · https://solpbc.org/privacy · https://solpbc.org/articles

## Structured Index Record

| Field | Value |
| --- | --- |
| `memory_system_name` | solstone journal |
| `version` | 2.0.114 |
| `developers` | sol pbc |
| `release_date` | 2026-12-18 |
| `license` | AGPL-3.0-only |
| `homepage` | https://solstone.app |
| `repository` | https://github.com/solpbc/solstone-journal |
| `technical_reference` | https://github.com/solpbc/solstone-journal/tree/main/docs |
| `documentation` | https://support.solstone.app |
| `contact` | support@solstone.app |
| `tags` | memory-system, agent-memory, personal-memory, local-first, open-source, mcp-server |
| `memory_forms` | raw-text, graph, hybrid |
| `memory_functions` | user facts, environment facts, preferences, other (the days the owner shared) |
| `modalities` | text, image, audio, video, structured data |
| `supported_interfaces` | MCP server, API, other (local web interface, command line) |
| `evaluation_status` | not evaluated |
| `privacy_review_status` | self-assessed |
