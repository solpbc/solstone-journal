# body imports

This document is the current engineering boundary for Apple Health, Oura and Strava
body data entering the journal. The filename is retained for links; `health` in
owner-facing language means the journal system's health, while physiological
records are body data.

Apple Health and Oura land as ordinary journal segments. [`BODY_SEGMENTS.md`](BODY_SEGMENTS.md) is the contract: what a window holds, how an import is identified, and how readers use it.

## Strava workouts

Strava is the first body source an owner brings in from the import page (the **Strava** card), or with `solstone journal importer --source strava <download.zip | activities.csv>`.

- **What is read:** only `activities.csv` at the root of the download. Photos, messages, the people the owner follows and every other file in the download are never opened. Every filled-in column of each workout's row is kept: its type, name, start, elapsed and moving time, distance, elevation gain, heart rate, power, calories, the commute flag, and every other field Strava exported for it (description, private note, gear, weather, Strava's own scores and the rest), attributed to Strava. The name of the workout's GPS file is kept only as the entered-by-hand flag. English and German downloads are read; any other language is refused.
- **Where it lands:** each workout becomes pieces of up to five minutes under `chronicle/<day>/import.strava/`, from its start to its end, continuing past midnight. Each piece holds one `workout.json` with the workout's values.
- **Search, agents and thinking:** only a workout's first piece renders (as the workout's values, attributed to Strava), so a workout is one search result, on the day it started. Agents the owner lets read the journal find a workout in search like any other journal content. Its pieces aren't described or summarized by the journal's thinking and add no work to the owner's days, however old they are. Each workout filed under a facet is listed with the owner's activities there (see `docs/BODY_SEGMENTS.md` § How Strava relates). The people and gear named in the owner's own words on it are read once, by the model the journal thinks with, during an import while the journal may process (in the owner's processing window, if one is set), and otherwise on a later import.
- **Time zone:** Strava writes each workout's start in UTC, with no zone marker, so a workout is placed at that instant. The journal's zone, fixed at the first Strava import (kept in `imports/.strava-zone.json`, even if the journal's zone changes later), only decides the day and clock time its pieces are filed under. Journal 2.0.33 read the start as wall time in the journal's zone, which placed workouts off by the journal's UTC offset; importing the same download again sets those workouts aside and files them at the right time.
- **The download is not kept:** an upload is removed when its import ends; one never started is removed once it is an hour old, the next time the journal starts.
- **Deleting:** the body app deletes one workout (every piece, on every day it covers), and the import page deletes a whole Strava import. Each waits in the trash until it's recovered or erased. Importing a Strava download again brings back the workouts in it that were deleted, at their own times. Deletes don't reach copies made before them (encrypted backup, or wherever the journal folder was copied).

## Hiding a day

On the body app, the owner can hide a day of body data: that day's readings from Apple Health, Oura and Strava, and each night or workout that started on it, its part after midnight included. A hidden day stays in the journal. The owner's search leaves it out, the activities page counts it as hidden, and connected agents can't read it. Whatever comes in for a hidden day later lands hidden: an export or a Strava download imported again, an Oura sync or range, or a journal archive merged in, whose own hidden days come with it. Unhiding brings the day back as it was, and anything hidden on its own stays hidden. The days are kept in `solstone/apps/body/hidden-days.json` ([`BODY_SEGMENTS.md`](BODY_SEGMENTS.md#hidden-days)).

## Apple Health and Oura

Apple Health has an import card on a computer's journal: the **Apple Health** card on the import page. An Apple export dropped on quick import goes to that card with the upload, and is never asked for a date. Oura is a command-line import, with no card.

**The Apple Health card.**
- **Upload.** It takes `export.zip`. A zip over the page's 4 GiB upload limit is refused before it uploads, with the command to use instead, and a folder export goes through the command line.
- **The facet.** It asks the facet question Strava's card asks, in words for body data.
- **The preview.** It reads the export once, streaming and writing nothing, and says what it holds: its span, workouts, nights put together from sleep stages, mindful sessions, readings, daily totals, logged entries, and what it leaves out. With a facet chosen, it says how many records already listed elsewhere a yes could move at most. A preview can be cancelled. An export it can't read is refused there, in words.
- **Space.** The preview also says how much space the import needs, against what's free on the tighter of the volume it stages on and the journal's. Start stays shut when it won't fit, and a start that no longer fits is refused. The need is worked out from the size of `export.xml` unpacked: 1.13 of it for staging (given back at the end), plus 1.30 for what the import leaves in the journal, plus 1 GiB. An export holds the whole history, so once an Apple Health import has finished here, the 1.30 counts only what this export holds beyond the largest one a finished import read (as its preview recorded it; a command-line run records none, so it covers nothing). Each factor is the larger of two measurements of a synthetic six-year history, one on a Mac and one on Linux, and together they cover the most the disk held on either. Staging already on disk is taken off. Free space is what the system reports, so on a Mac it leaves out space the system could free on its own.
- **The go-ahead.** Only a start carrying the preview token the card showed is saved: the card's start is the go-ahead `--confirm-body-save` gives at the terminal.
- **One import per start.** A start runs under the card's own import, never resumes another import's run (it takes it over, as another export does), and is refused if that import has already run. The upload is removed when the run ends, whatever happened; one a killed run leaves is removed by the card's next preview. The import keeps running if the page is closed.

**In the import history,** an Apple Health import reads as what it holds, worked out when the row is read:
- **saved**;
- **partly saved,** with how many parts of the journal didn't finish saving, until a later Apple Health import run in this journal finishes with none failing;
- **stopped,** in its reason's words, or naming the later import that ran after it in this journal;
- **not brought in,** for an export or request that was refused;
- **didn't start,** because another Apple Health import was running.

A run records why it stopped in `imports/<id>/body-stop.json` before the write that ends its attempt. "Later" is the order this journal started its runs in, kept in `imports/.apple_health-runs.json` and stamped in each import as `body-run.json`, never the clock: an import merged in from another journal, which carries the other journal's stamp, is never ordered here, so it never counts as the later run that saved or stopped another. Imports already here when the counter is first made are adopted at 0. Only a missing counter counts as first made: one that can't be parsed starts a new order that adopts nothing, one that can't be read is left alone and that run stays unordered, and a run never takes a number an import already holds in the same order.

```text
solstone journal importer <export> --confirm-body-save        # save an Apple export
solstone journal importer <export> --dry-run [--json]         # say what an export holds; reads it once, writes nothing
solstone journal importer --connect oura                      # authorize Oura
solstone journal importer --sync oura                         # say what a save would ask for; writes nothing
solstone journal importer --sync oura --save                  # bring Oura in
```

`--confirm-health-save` is a hidden alias of `--confirm-body-save`.

**Apple Health.** A folder or zip holding `export.xml`. The whole export is read each time: importing it again changes nothing that's still there and brings back what was deleted, so `--date-from`, `--date-to` and `--force` are refused. A finished run keeps no copy of the export; a stopped run's staging waits in `imports/.apple_health-run/`.

**Oura.** With no range, each endpoint asks for every stretch from 2015-01-01 to today that `imports/.oura-coverage.json` doesn't hold, and its trailing seven days. An endpoint that answers with nothing for a stretch has covered it. A stretch whose only trouble is a `Deferred` hole isn't asked, because asking can't fill it. A first run that stops part way carries on from what it holds. `--date-from` (with `--date-to`, which defaults to today) or `--window-days N` ask only what they name, and bring back what was deleted on those days. A run with no range is a sync: it leaves out what was deleted, as does any `--scheduled` run, which means nobody is there. A move across the owner's midnight is kept at the time first saved, and the summary says so.

**Facets.** `--facet F` and `--no-facet` mean what they mean for Strava. With neither, and without `--json` or `--scheduled`, a saving run with a terminal on stdin and stdout asks the question the card asks and remembers the answer; with nobody there it uses the remembered facet, if it's enabled, and never makes one. Flags are checked first, then the question, then everything else, so a refused flag writes nothing and a terminal left waiting holds no lock. Only an owner's answer for this import moves a record already listed under another facet. At the terminal the question says first how many could move, and the count is taken again once the run holds its lock: if more would move, none do and the summary says so. A run killed after moving records and before saving its progress leaves those moves uncounted, so a later run can move up to that many more records than its count said. `--facet` on the command line says afterward how many moved.

New Apple Health and Oura entries use the import's chosen or remembered facet, even when earlier entries at the same time were filed elsewhere. They are saved separately, and the summary says so. A revised entry that was already filed elsewhere stays there unless you agreed to move it; the summary counts those updates and names their facets. A run with no facet keeps the existing limit described in [Body segments](BODY_SEGMENTS.md#facets).

**An unfinished conversion.** Each import converts earlier Strava records first. A workout it can't get to can sit beside an Apple or Oura record of the same workout until it converts, and the summary counts it.

**Tokens.** Oura's sign-in (its tokens, and the client secret of your own Oura app) is kept at `config/oura-sign-in.json` through the journal's sign-in store: sealed under a key the computer's key store holds, or a mode 0600 file on a computer without one. Backups leave it out, as they do every file in the sign-in store; the app's client id stays in `config/journal.json`. `refresh` holds Oura's answer in `config/oura-sign-in.json.renewal`, kept the same way, until it reaches the sign-in. A run applies a held answer while holding the lock at `imports/oura.json`, only while the sign-in still holds the token it spent; a reconnect or a disconnect clears it. A journal connected before the sign-in store has its tokens and client secret moved out of `config/journal.json`, and a hold at `config/oura-renewal.json` moved too, the first time they are read.

**The phone.** The embedded importer refuses Apple Health and every Oura connect and sync, and the phone's import page has no Apple Health card.

### Connecting Oura

Oura connects only through an app you register with Oura yourself. Your app's client ID and secret, its tokens and your Oura data stay in your journal, and the journal talks only to Oura.

1. Sign in at [developer.ouraring.com](https://developer.ouraring.com) with your Oura account and create an application.
2. Give it both redirect URIs, `http://localhost:8765/callback` and `solstone://oauth/callback`, exactly as written.
3. Open **Sources → Oura** on a device paired with your journal. Enter your Oura app’s client ID and client secret. If your Oura registration has only the localhost address and you’re on a phone, choose **use the browser address instead**. Otherwise, choose sign in.

   After you allow access, return to Sources if you’re using the paired desktop app. On a paired phone, if you’re asked to open the app, allow it. If you chose **use the browser address instead** or started in an ordinary browser, copy the final browser address and paste it into Sources, even if the page says it cannot open.
4. To connect at the terminal instead, run `solstone journal importer --connect oura` in a terminal. The first time, it asks for the client ID and client secret shown on your app's page at Oura, then opens Oura's own sign-in in your browser. Allow the permissions Oura asks for there.
5. Run `solstone journal importer --sync oura --save` to bring Oura in.

The client ID and secret are saved in the journal's settings, with the tokens, only once Oura says yes, so a mistyped one leaves nothing saved: run the connect again. When you run the command without a terminal, a first connection saves nothing and tells you which app details it needs. The terminal command opens Oura's sign-in in a browser on the journal's computer and waits for it, so run it at that computer, not over a remote session.

## Earlier body imports

An earlier release saved Apple Health and Oura data, and before it Python saved those and Dexcom Clarity, as bundles under `imports/`: a directory with `normalized/` and neither `body-touched.jsonl` nor `body-progress.json`. They stay on disk, untouched, and nothing reads their rows. So do `imports/health-dedupe.sqlite`, `imports/oura.json` as a cursor, and `imports/_approvals/`.

- The Body app lists each one with its source and span, and how to import again. Dexcom Clarity has no importer now, and the list says so.
- A day page, and MCP's `list_transcripts` for a connection with Transcripts and every facet, say when an earlier import holds a source's data for a day the new path hasn't reached.
- A restore doesn't read them, so a damaged one can't stop it.
- Importing again retires the line for the days it read. An import's manifest records those days as `span`.

## What stays out of scope

- Oura webhooks.
- Health Auto Export or a custom HealthKit ingest service.
- Any LAN, public, or phone-to-Mac body ingest service.
- Medical advice, recommendations, or anomaly interpretation.
