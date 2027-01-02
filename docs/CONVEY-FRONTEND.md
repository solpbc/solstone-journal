# Convey Frontend Conventions

**Status:** binding for all convey UI work. Companion to `CONVEY.md` (HTTP API
conventions) and `APPS.md` (app development guide).

Convey's owner-facing web UI is a **pure client-rendered application**: JSON
APIs + SSE/WS events + static files. The server composes no HTML for the
serving path.

## Architecture: static shell + per-app workspaces

- **One static shell**
  (`core/crates/solstone-core-convey-shell/assets/static/shell.html`) is served
  unconditionally for every `/app/{name}` route. The client derives the
  current app from `location.pathname` and boots from the app table that ships
  in the shell's script bundle plus `GET /api/shell`, the per-request part.
- **Per-app workspace fragments** stay one file per app
  (`assets/workspace.html` or `assets/{name}/workspace.html` in the crate that
  carries the app, such as
  `core/crates/solstone-core-home-web/assets/workspace.html`): markup + `<style>` + `<script>`, served
  verbatim as a static asset — zero server-side template processing. The shell
  fetches the fragment, mounts it into `<main>`, and re-executes its scripts in
  document order via the shared mount helper.
- **No framework, no build step for authors.** Vanilla JS (ES modules or classic scripts),
  template literals, `<template>` elements where they help. Static files are
  compiled into the journal binary as-is and served by axum. Consistency comes from the shared helpers and design
  tokens (`static/tokens.css` and `static/tokens-dark.css`), not from a framework;
  `init.html` links `tokens-dark.css` immediately after `tokens.css`. `shell.html` lists it behind
  `media="(prefers-color-scheme: dark)"`, and declares `color-scheme` in its own `app.css` to
  stand in for what that query hides. The served shell carries it inside `shell.css` (below), in
  an `@media (prefers-color-scheme: dark)` block at its place, so the cascade is the same, and its
  bytes load with the rest of that one stylesheet.
- **The shell is served as three files.** `shell.html` keeps listing every
  stylesheet and deferred script it loads, in order; that list is the source.
  Each script tag says `data-shell-part="boot"` or `data-shell-part="rest"`.
  The convey shell's `build.rs` concatenates them, unchanged, into
  `/static/shell.css`, `/static/shell.js` (boot) and `/static/shell-rest.js`
  (`core/build-support/convey_shell_bundle.rs`), with a `/* file: … */` banner
  per file. The served page names the stylesheet and the boot script. The rest
  script is a placeholder with no `src` until boot fetches it, after the first
  view is ready, or about three seconds after boot, whichever is first.
  The rest script runs asynchronously, so a view can open while it downloads.
  A press that needs it awaits `loadShellRest()`, which answers whether it ran.
  A rest file that needs the workspace calls `bindWorkspaceMount`: it runs for
  the mount already on the page, then for each mount after it.
  Nothing is minified or transpiled, and no other toolchain is involved.
  - Each script runs inside its own function, so a file that throws stops only
    itself; its error still reaches `window`'s `error` event, named by its file
    and line (the diagnostic console maps bundle positions; `shell.js.map` and
    `shell-rest.js.map` do the same for developer tools).
  - Every name a file declares at its top level stays a global, read and
    written through the same binding, so `relativeTime` works from any file as
    before. The build refuses a name declared at the top of two files, a
    top-level destructuring declaration, and anything its lexer can't read (an
    unclosed string or bracket, a `/` it can't tell is division or a regular
    expression). A full parse of every file and of both script bundles runs
    under Node in `make ci-full`.
  - A new shell script or stylesheet is added to `shell.html` like any other.
    It must be a plain `/static/` file, and a script must be a classic `defer`
    script (no `type`, no `async`) with `data-shell-part="boot"` or `"rest"`.
- **Precompressed.** Every compressible dashboard file the shell's build knows
  (the shell's own and each web crate's recorded assets) is gzipped once at
  build time. A client that accepts gzip gets that copy, with
  `Content-Encoding: gzip`, one `Vary: accept-encoding` and the `"<tag>-gzip"`
  validator, as on-the-fly compression gave. JSON reads and filled templates
  are still compressed per response.
- **`AppServices`** (`static/app.js`) is the shared client runtime for
  notifications, `renderMarkdown` (marked + DOMPurify), and `escapeHtml`. Notifications stand at the foot of the page,
  above whatever is pinned there. That is measured, so a view that pins a bar of its
  own to the bottom has nothing to register. Until they are closed the page goes on
  after the view by `--notice-room`, so a view that fills the window keeps its height. A
  view that sets its own `scroll-padding-bottom` includes `--notice-clear`, which also
  counts a save bar they stand above. A panel that scrolls by itself takes the class
  `notice-room`, is told in `--notice-over` how much of it they cover, and ends with that much
  padding, its rows at the start so that none moves with it, or, if it is as tall as its
  content, with room that adds no height (`.diagnostic-console-content`). The newest two
  show, or one in a low window, and one that says something new under the same `key` is the
  newest again. They wait while a managed dialog is open, and while they would stand over what the keyboard is in;
  where only one fits beside it, one shows. The page moves for them only as one comes, or as
  the focus moves to a control. The window gets a `scroll` event at once then, so a view
  that sizes a panel by the page's position has done it before that panel is scrolled.
  While the pointer or a finger is on one, none of them moves, and what a press does is what
  the card said as it began: an update comes after it. What a notice says next has all of
  its `autoDismiss`, from when it can be seen. Below 96 px of free height none shows.
  **`apiJson`/`ApiError`** (`static/api.js`) is the only HTTP
  client. **`appEvents`** (`static/websocket.js`) is the only event transport.

## Shell boot sequence

1. Static shell parses with `#app-rail` and `#app-dock` slots (and `#status-live-region`
   for status announcements). An inline script in its `<head>` starts, beside the
   download of the shell's stylesheet and boot script, `GET /api/shell`, the stream
   labels, and from the entry table (below) the view's fragment, its scripts and
   styles, and its first reads.
2. `shell_boot.js` reads `/api/shell` through `apiJson` with `scope: 'shell'`,
   which takes the answer the head started (below). It
   joins `app_names` with the app table the bundle carries
   (`window.SOL_SHELL_REGISTRY`, generated from the registry at build time) and
   hands the rest of the shell one object with `apps`, `settings`, `version`,
   `clock`, `pinned`, and `pin_offers_seen`. `shell_boot.js` calls `renderAppRail`
   and `renderAppDock`. The desktop rail groups `home` (displayed as `today`; `/app/today/` redirects permanently to `/app/home/`) and pinned `keeps` views
   under `your journal`, pinned `shape` views and `more` under `shaping`, and
   pinned `runs` views plus fixed management views (`sources`, `import`, `agents`,
   `network`, `settings`) under `running`. The mobile dock holds four slots:
   `home` (`today`), the first two pins, and `more`. Live count badges (`GET /api/shell/badges`
   + `window.solShellChrome.setBadge`) sit on `home`, `suggestions`, and `import`;
   `home`'s badge reflects journal attention counts and unconfirmed journal health
   (not SSE-only disconnect or unread Status-page quiet notices), and Today links
   to `/app/health/` (`/app/status/` redirects permanently) with its text `status`
   link. Health mounts the shared status details section after its workspace
   loads. `/app/more/` is the page that lists every other view.
3. The workspace fragment for the current app is fetched and mounted.
4. The fragment's script(s) run; each app makes **at most one initial-state
   fetch** before first meaningful paint (see below), then subscribes to its
   events. A view on the view contract (below) is mounted instead, after its
   scripts register it.

Facet selection is workspace-local and uses the owning workspace's URL/query
contract. The day, where an app is day-scoped, lives in the URL path
(`/app/{name}/{YYYYMMDD}`). The server never embeds workspace state in HTML.

## The entry table and early reads

**The table** (`window.__SOL_ENTRY_TABLE__`) is generated at build time from
each view's fragment and written into the served shell page
(`core/build-support/convey_entry_table.rs`): per view, its fragment, its
scripts (hashed, with any `data-route-prefix`) and styles, and its first reads.
The shell page is `no-cache` with a validator, so the table always matches the
names the journal is serving.

**A fragment declares its first reads** in a comment beside its markup:

```html
<!-- first-read: /app/home/ -> /app/home/api/pulse /app/home/api/briefing -->
<!-- first-read: /app/memories/{day} -> /app/transcripts/api/browser/day/{day} -->
```

The route is a whole path; `{day}` (eight digits) is its only variable. Declare
only what the view's own code asks for at that route with no other state, and
never a date the path doesn't carry: the page doesn't work out dates. A query
string or a hash on the address starts no reads, so the view asks for itself.
`<!-- open-day: ROUTE -> URL -->` names a read that picks the day of an undated
route; the shell moves to that address before the view mounts, so the view only
ever sees a day in its path (Memories' root).

**Early reads are taken by exact address, once.** `boundedRequest` and the
`fetch` wrapper in `api.js` take a read the head started instead of asking
again. It keeps its in-flight request whatever its age, under what's left of
its first-byte bound counted from when it started, and past that it ends in the
view's error state, like any read. It's asked for again only for an answer the
ordinary path has to handle itself: a redirect, a non-OK status or the wrong
type (a `502`, `503` or `504` spends one of the ordinary retries). A view's
mount owns the early reads: a different view or a later mount ends them, and
`view:ready` ends whatever nothing took. Nothing is kept: early answers stay in
memory, and reads stay `no-store`.

## The view contract and moving between views

**A view on the contract** declares it in its fragment with
`<!-- view-contract -->`, and its script only registers:

```js
window.SolViews.register('memories', {
  needs: (route, read) => read(`/app/transcripts/api/browser/day/${route.day}`),
  mount(ctx) {
    // draw into the fragment's markup, read, subscribe
    return { update(params) { /* a new day in place */ }, dispose() {} };
  }
});
```

`mount(ctx)` returns its dispose function, or `{ dispose, update }` when the
view takes a change of parameters in place. A view's scripts run once in the
life of the page (they only register); the view starts each time it is
mounted. Home (with its week and originals pages), memories, more, body,
activities, the map, search, entities, speakers, suggestions, sources, support, status, network, agents, stats, thinking, import, year, export, tiles, backup and settings (its sections and a facet's page) are on the contract; every other view is not, and keeps its full page loads.
A view with two modes at two addresses (speakers' overview and its day)
offers `update` only from the mode that takes a day, so a move between the
modes mounts the view again, in the page. A view that keeps a lot of state
for one day may take a day step by ending the day it was on and starting the
new one in a scope of its own, on its markup as it shipped.
A view may await in `mount` only on a promise that settles, and a superseded
mount publishes nothing.

**`needs(route, read)` says what the view can't draw without.** On a move in the
page it runs before the view takes the page, which keeps the view it shows until
every `await read(url)` in it has a usable answer: the journal's own JSON, an object
or a list, and not an error. An empty list counts. `mount` and `update` then get the
same answers from their own reads of the same addresses, so nothing is asked twice.
- A page load, and "try again" on a view that failed, mount the view without it. So
  `mount` still handles its own loading and errors.
- Leave out anything the view can do without. If it failed, the view couldn't
  open.
- `read(url, { usable: [404] })` counts a listed refusal as an answer, such as a
  `404` for a day that isn't there.
- `route` is the address being opened. `route.entry` is the id of its history
  entry, or `null` for a new one, so a view that still holds what that entry showed can skip the read.
- A view that needs nothing registers a `needs` that reads nothing. One without
  `needs` waits for its declared first reads. Those are a hint for speed, so
  list in `needs` what the view must have.
- Registered with `staged: true`, beside `mount`, `update(params, move)` reads a new day itself with
  `move.read` and draws once `move.commit()` returns true.

**Everything a view adds outside its own markup goes through `ctx`**, and is
taken back when the view goes: `ctx.on(target, type, fn, options)` for the
document, the window or any other target that outlives the markup;
`ctx.setTimeout`/`setInterval`/`visibleInterval`; `ctx.observe(observer)`;
`ctx.listen` and `ctx.onConnectionState` for the live stream;
`ctx.onReturn(fn)` for the page's return to use (see below);
`ctx.global(name, value)`; `ctx.bodyClass(name, on)`; `ctx.title(text)`;
`ctx.history.push/replace(url)` for the view's own entries, with
`push(url, { link: true })` for one the owner sees as another page (a person
opened from a list), which a phone's Back then undoes, and
`{ back: true }` on a push or a replace for the view's own way back to that
list, which leaves nothing of it for Back to undo;
`ctx.onDispose(fn)`. `ctx.signal` aborts when the view goes. A mount that
throws part-way takes back what it had added, so "try again" mounts the view
again in place. A view's stylesheets stay in the page, switched off while
another view is shown.

**Reads go through `ctx.read(url, opts)` (JSON, through `apiJson`) and
`ctx.fetch`** (`static/store.js`). One read of an address is in flight per
mount: a second ask while it is out shares it. A read asked because something
changed passes `fresh: true` and is asked of its own. A view's reads are
aborted when it goes and never answer after that, so a view that has gone
can't draw. Each read that does not answer is its own promise. Never return
or await one promise kept for the life of the page that does not settle, and
abort with a reason built once. Writes go out unchanged and are never cut
short. Memory only. A function nested inside the mount, even one that
names only an id, keeps the whole mount reachable for as long as something
holds that function.

**Moving between two contract views stays in the page** (`static/router.js`).
A click on a link, or a day step, between two contract views swaps `<main>`;
the rail, the sun arc and the live stream stay. Anything else
is a whole page load: to or from another view, out of the journal, or when
the page has learned the journal is another build (`appEvents.buildChanged()`)
or doesn't know the destination's app. Each history entry has one owner: an
entry that changes the address path is the router's; one that keeps the path
and changes only the query or the hash is the view's (a transcript segment),
and the router leaves it to the view. A view whose state is its address's
query (search), or its query and hash (entities), takes a click on a link to
its own path with another query or hash itself, once the router has left it,
and writes the entry through `ctx.history`, or through `ctx.move` (below) when
it has something to read first; the same address again is
still the router's fresh mount. A view builds its own entries on its own path,
never `location.pathname`, and writes nothing once the address is another
view's.
An address
without any `#`, asked for while the page's has one, would make the browser load the
whole page, and with it what the other views keep. When no view has taken it, the router
draws the page again at that address, and asks first about unfinished work on the page.
The menu's link to the view on the page leaves it where it is.
While a back is being read, the browser is on another entry than the page. An address
pressed then means the page, not that entry: `#name` is a part of the page, and a link
to the view's own path ends the back and is pressed again once the browser is there,
if it is still the same link and nothing came in between.
A view may replace its own address
with another address of the same view through `ctx.history.replace`, and the
router follows. A link to a hash on the view's own path is the browser's, and
its entry is then the view's like one it pushed itself. The page's first script
numbers every entry as it is made (`solRoute.at` in the entry's state), one more
than the entry the browser was on, also before the page's code is there. The
browser's Navigation API tells it of each change, and it puts back what Firefox
drops from an entry when its hash is pressed again. Numbers go together only within
one `solRoute.run`: a page opened on an entry without a number or a run (older pages
wrote no run) starts a new one, and nothing says how far a step to another run went.
Without that API (Firefox before 147, WebKit before 26.2) an emptied entry is written
again at the next key, press or input, and one that still comes back empty is such a
step too. When the way
back isn't known, or something the browser added took the place of the page's entry,
a page that stays gets its address on a new entry after the current one, and the
entries before stay as they are.
Keep the state when you write it: `ctx.history` does. An address of
another view is the router's, and `ctx.history` does not write it. The swap runs in a view
transition. Focus
moves to the first heading in the view's own markup, or to `<main>` when the
view draws its headings itself (a drawn heading can be drawn again, which would
drop focus to the page) or when that heading isn't drawn (an empty state's,
shipped hidden). A view whose first heading isn't its title marks its root
`data-arrival-focus="main"`, and its arrivals focus `<main>`.
`#view-announcer` says the view's name, `[data-notice="standing"]` that an open is slow
(`moves.js`: the notice itself, which rests on the page or in the open dialog, empty).
It comes early in the page. For an open asked for in a panel marked `data-notice-end`, the last
thing in its page, it is at the end instead, so Tab from there gets to its cancel. Scroll is
restored per history entry. `solRouter.arrival()` says how the view on the
page arrived: `'push'`, `'pop'` (a back or forward) or `'replace'`, and `null`
for the page's first view; a view reads it once, at mount. Code is fetched ahead on a press or
a hover on a rail entry, and a move with nothing fetched ahead fetches the
view's code beside its fragment. Both use `fetch()` into the HTTP cache, never
`<link rel=preload>`, whose failed answer the browser would hand the view's
script. Neither happens once the page has learned the journal is another build
(that press or move loads the page whole); data is never fetched ahead. If
something is open or typed in the view on the page, the owner is asked before that load.
A view whose first load ended in its
error state reads again when the live stream next connects, once per connect.

**A view can keep the owner's place** (`static/places.js`). It takes part by
calling `ctx.keep({ save, blocks })` in `mount`. A view that doesn't opens at its
root, as before.
- `save()` answers `{ state, position, href, unfinished, out }`, each optional, as the
  view is about to go. `state` is plain data: open groups, a filter, text being
  typed. `position` is `{ at, of }`, such as the 4th of 7 cards. `unfinished` says
  the state holds work the owner would miss. The shell can ask more than once,
  and once more as the page changes hands, so `save()` changes nothing.
  It is given `{ whole }`, true when a load of the whole page is what it's asked for.
  Work that leaving the view would send off as it goes, such as a field saved on blur,
  counts as unfinished then, because the page may be gone first. `whole` changes
  `unfinished` alone, never `state`: the place is kept without it.
  `out` is for unfinished work that went with changes. For each press that sends
  words, the view makes an object of its own, gives it to `SolWrites.settle` as `carries`,
  and keeps it with those words. `out` is the list of these objects, with null for whatever
  was not sent just as it is now. What becomes of the words is what becomes of
  the change that has them, whatever else is sent for the same subject: once the journal
  has taken all of them nothing is unsaved any more, and until then it is. The objects
  mean nothing written down, so they never go in `state`.
  A press speaks for the words only while they are the same, and for the same thing: the
  owner can type on, or pick another facet, while it is out. The journal's own text typed
  again while a save of another is out takes that back, though the two look the same until
  it lands: either the field takes no others until then, or the view counts it as a change.
  Once it is saved and the field
  shows the journal's own text again, it speaks for nothing that is typed from there on,
  even if it is the same, because the journal can have moved on in between. A press that
  clears a field sends none of what is typed. `SolWrites.sentWords()` keeps count of this
  for a view: `went(about, words, carries)` at the press, `out(about, words)` in `save()`,
  and `drawn(about)` when the journal's text is drawn. `carries` can be a list, for words
  that went with several changes. `others(about, words)` says whether different ones were
  saved or may still land, by any press before: one that waits, that has no answer yet, or
  whose answer was lost. The journal's own text is then a change like any other, but only
  where the owner has typed it. A view knows that from an `input` event since the journal's
  text was put there, never from the text being the same: a field that was only clicked into
  holds nothing of theirs. `sentWords(name)` gives a view the same count on its next visit.
  Where one press makes several changes, `over(about, carries)` says that it goes no
  further.
  A view that gives `href` builds it from what it has drawn, not from
  `window.location`: on a back, the browser is at the next page already.
- Never put a password, a code, a PIN, a key, consent, an open confirmation or
  anything already sent in `state`. It stays in this page's memory: never in an
  address, storage, a log or a message to the app around the page. It ends with
  the page, when the owner's access ends, and when another journal answers.
- When `save()` or `blocks()` throws, or `state` can't be written as JSON, the
  owner is asked before the view goes.
- Until the view has drawn what it was given, `save()` carries that too, beside
  whatever the owner began meanwhile. The first load can fail, and they can leave then.
- `blocks()` is for work `state` can't hold, such as a chosen file. It answers
  true, or `{ message, action }`, and the owner is asked before they leave. A view
  asks the same question about a step of its own with `ctx.confirmLoss()`, and can
  give it its own `message` and `action`. In its own `popstate` it passes
  `{ back: true }`: that puts the address back while it asks, and a yes takes the
  step again.
- `solPlaces.holdPage(fn)` returns a release. It is for work that goes on after
  the view has gone, such as an upload: only a whole page load asks about it.
- A reload, a closed tab and a Back out of the dashboard get the browser's own
  question, also from here, so a view adds none. It is asked while `blocks()` or a
  hold answers, or while something is `unfinished`, on the page or in a view that was
  left, and what that is gets looked at as the page goes. So `unfinished` is false for
  a search, a field with its old value, and anything saved or discarded. The page
  listens for it only while there can be such work, and looks again when the owner has
  been quiet for two seconds, after each answer to a change, and when a hold ends. Work
  that comes back unsaved in another way calls for a hold until then. Once the journal
  was left, nothing holds the page.
- A script that loads a page the owner has agreed to calls `solPlaces.loadAgreed()`
  just before, or the browser asks them again. The yes is for that load alone, and ends
  with the next thing the owner does.
- A return gets the state as `ctx.place`, and as `route.place` in `needs`. Both are
  `null` on any other arrival, and it is there again on "try again".
  `ctx.placeOut` is the `out` that came with it. While some of that is `'going'`, what the
  view has just read can be from before those changes. `ctx.whenSent(read)` calls `read`
  once they have ended, and again a while later as long as it answers false.
- Words that went with a change are back in their field on a return, and the press that
  sent them goes on as if the owner had never left. The view makes that press again with
  `SolWrites.takeUp(out)` in place of new `carries`, whenever `standing` isn't null. Such
  a press sends nothing. It waits for its change with the limits of any other, and ends
  `saved`, `refused`, `unconfirmed` or `not_sent`, which the view draws and tells as
  usual. So a return holds no field for longer than a press does, and no other read
  decides about it.
  The press goes on with exactly what it sent. Where several fields go with one, or one
  can be typed in meanwhile, the place says what that was. If a field has other text by
  then, the press isn't made again: what is in the fields is unsaved, also where it is
  the journal's own (`others`), and nothing the journal answers draws over it.
- `SolQuestion.ask` answers `null` for a no and for a question that a move took away. A
  view that does more on a no than leave things as they are gives `onMove`, which is
  called for the move alone.
- Mark each row with `data-place="<stable id>"` and each control in it with
  `data-place-part="<name>"`. The shell puts the row back where it stood on the
  screen and focuses the control, and scrolls to it when the owner could see it as
  they left and can't now. A row can be drawn late, or be drawn again: it is followed for ten seconds, or until the owner scrolls or presses something.
  When the item has gone, draw what happened to it in a row with the same id. When
  only the control has gone, the row takes the focus. A pane that scrolls and
  has no rows is marked `data-place-scroll="<name>"`.

What opens at the place, and what doesn't:
- The menu (the rail, the dock, a card on More) opens a view where it was left.
  Pressing the view on the page leaves it as it is. Today always opens today, also
  from a week or the originals.
  Work left unfinished on one of those pages stays kept, also when the owner goes
  straight from there to today, and today's own link to that page opens it as it was.
- A link opens exactly what it names, with no place. The first view a link was
  followed from is the way back, which `#view-return` shows above the
  destination. Further links keep that first one. The menu ends it, and keeps
  every view's place.
- A sheet that covers the page covers that way back too. It has an empty element
  marked `data-view-return` in its head, whether or not there is a way back, and the
  view calls `ctx.showReturn()` after each draw of it. A phone's Back reads the mark:
  without it, Back closes a sheet that came with a link and stays on the page.
- A link into a view that holds unfinished work leaves that work for the menu. More
  lists those views. So does a step back to an older place of that view: only the
  visit that was opened with the unfinished work can replace it.
- A view keeps one unfinished place. A second one, left by its link, is only in the
  way back to it. That way back stays, wherever Back and Forward lead, until the owner
  takes it or the menu's question lets it go.
- What a view was opened with stays its place until the view has drawn, however often
  it fails, unless `save()` says that the owner has begun something. From the moment it
  has drawn, `save()` has the last word. A failed view that is mounted again gets what
  it held just before it is replaced.
- A page that holds unfinished work, in any view, never loads itself again
  (`reloadOnce` in `static/api.js`). When the owner presses "try again" and that needs
  a page load, they are asked first: once for each thing that would be lost, because a
  question speaks of one view only. That comes after any wait for the link, so it covers
  what they did meanwhile.
- A detail opened from a list in the same view keeps the list. Back, or a link to
  the list's exact address, opens it as it was.
- Whatever comes from memory waits for the journal: a kept place, the return button,
  every Back and Forward, and "try again" on a view that failed. Its reads carry the
  owner's words, so the page first asks which journal answers now, with a read of its
  own, and nothing kept is read or drawn until it has said its name. It is asked again
  after a lost link, before a page load that takes the address with it, and when the
  event stream broke while a read was out: that read is then made again, because
  another journal can have answered it. When the stream breaks under it three times,
  the move has failed. `ctx.move` with `mode: 'pop'` does this by itself. A view's own
  `popstate`, heard through `ctx.on`, is told only once the journal is known, so it
  needs nothing. For any other read out of what the page remembers, a view first awaits
  `ctx.sameJournal()`: true to go on, false when there is nothing more to do.
- No read leaves the page while it isn't sure which journal answers (`gateFor` in
  `static/api.js`). It is sure until something could have come between: a stream broke,
  or the page was shown or hidden with none open or on its way, as one the phone app
  prepared is. It is sure again once the journal has said its name on the stream that is
  open. A stream that was silent while the page was hidden counts again once it is heard
  three seconds or more after the return. Until then a read waits, a view's own first
  ones too, and shares the question with others made before that went out. One sent a
  second time, or late because the page was off screen, asks unless it was made on a
  stream that is still open. When nobody says the name after three tries, the read ends
  as `transient`.
- Only the questions themselves (`/api/dashboard-lock`, `/api/system/about`) and
  `/static/` files never wait. What the browser fetches by itself is outside this: a
  picture's or a sound's address, a download, or a cut request it sends again. Put
  nothing the owner typed in such an address.
- The first answer the page gets says there is a journal it can be parted from. A
  stream that fails before that parts it from none, so a restart during the first load
  costs nothing. The name is asked for as the page begins. One that was asked for only
  after something could have come between isn't taken as the page's own: a new page
  opens the view, once nothing is unfinished in this one. Until then the owner's own
  move asks about what is unfinished, and opens a new page too.
- A journal that never had a name is known by the page's first event stream. Once that
  has broken, nothing kept goes on: a new page opens the view at its root, and the
  owner is asked first when something is unfinished. What a view asks for afresh still
  goes, because two journals without a name can't be told apart.
- A layer over the view (a glance) calls `solRouter.holdBack(close)` as it opens, and
  the release it returns as it goes. One Back then closes only that layer. A dialog a
  link opened, with the way back inside it, marks that slot `data-view-return`. It is
  no layer then: one Back leaves it for where the link was followed.

**A move keeps the page until the next one is ready** (`static/moves.js`). From
the press until `commit()`, the view, its address and its state stay as they are.
On Back the browser has already changed the address, and it is put back if the
move ends.
- One move is out at a time. A newer one ends it, and so do cancel, Escape while
  its progress shows, Back, and the owner's lock coming up. The cover a move puts
  up while it reads the lock's policy doesn't.
- Behind the first page there is nothing of the journal's. So its first move adds a
  spare history entry of the same address, and Back then only gives the move up. The
  entry it arrives at takes the spare one's place.
- A view or script file that is gone fails the move. It never reloads a page that
  has drawn a view or that the owner has typed in. Only a page that has shown
  nothing yet loads again, once.
- A lost link holds the move. When the link returns, everything in `needs` is read
  again. In a move of the view's own, only the read that was out is.
- A read that gets no answer on a link thought to work asks about the link first.
  If the journal answers, the move has failed: a notice says so over the view that
  stayed, with "try again".
- A script of the next view that doesn't load is a failed move too, and "try again"
  asks for it again. Only another build loads the page instead: one the stream
  reported, or one whose hashed files the view's markup names.
- A move that takes two seconds says where it is going, with "cancel".
- A page load from a link or `solRouter.navigate(href)` is held the same way until
  the journal has just answered, so a dead link doesn't replace the page with the
  browser's error. Code that sends the owner somewhere calls `navigate` first,
  and sets `location.href` only if that returns false. It does for an address the
  browser should take itself: one that isn't a page of the journal's views, or only
  a new hash on this page.
- `ctx.move(url, { mode, label }, async (move) => {})` is a move of the view's own:
  a search, a filter, a year. Read with `move.read`, call `move.commit()`, and
  draw only if it returns true. `url` is null for something with no address.

**A page kept past midnight takes the new day.** Today, and body with no day in the
address, read the new day on the page's return and replace the old one once it is
there. An app that shows the page is answered after that. A day in the address
stays. So does a page with a form, a dialog or anything filled in. Nobody pressed
anything, so it never loads a new page, opens the connecting dialog or says it is
slow. If the journal can't give the new day, the old one stays under a notice with
"try again". A lost link ends it without a word, and the next return starts it
again.

**Loading states in a contract view** don't set `aria-busy`
(`SurfaceState.loading({ text, busy: false })`), so they are announced as they
appear. Their "still working…" line is hidden from assistive technology; the
page says it instead, once, when the view's first load passes ten seconds.

## A look without leaving, and the way back

**A glance** (`static/glance.js`) shows a person, a recording or a passage over the
task it was opened from. Use it where the owner needs to check something, and a link
where they need to do something there.

```js
window.SolGlance.open({
  signal: ctx.signal,             // the glance ends with the view
  opener: button,                 // or a function that finds it, for a list drawn again
  kind: 'person', title, source,  // what it is, its name, where it was read
  async load({ read, signal }) {  // only reads. "try again" runs it again
    return drawPerson(await read(url));
  },
  empty: words,                   // said when `load` gives null
  full: { label, href }           // optional: the way to all of it, a plain link
});
```

- `load` gives a DOM node, never markup in a string. It can give
  `{ node, title, source, kind, full }` when the words come with the answer. An answer
  that comes after the glance closed, or after a lock, is never drawn.
- Loading, empty, a failed read with "try again", focus, the keys, the narrow and the
  wide shape, and pausing a player are the component's. The node is put in once and
  never moved. Nothing in it starts to play by itself.
- `static/activity_preview.js` has the looks `activity` and `experience`, for links to
  one in its own view. When it's gone, the look says so and offers its day.
- Close, Escape, the backdrop and Back close the glance and nothing else. A full open
  leaves it in place until the next view takes the page, so one that fails or is
  cancelled loses nothing. A lock closes it at once, and so does another journal or
  the end of the owner's access.
- One at a time. One opened from inside another takes its place.
- For links that open one, mark each `data-look="<look>"` and call
  `SolGlance.listen(root, { signal })` once. A plain press calls that look with
  `{ link, href, opener, signal }`, and `opener` finds the link again in a list that was
  drawn anew, by its row, its `data-place-part` and its address. A press for a new tab
  stays the browser's. A look adds itself as
  `SolGlance.looks.<look>` when its script loads, which is after the first view of a page
  load. Until then the link is a plain link.
- **A view's own listener for presses outside a menu or a sheet ignores `.sol-glance`.**
  Every `pointerdown` in a glance reaches the document. So do clicks on its links and
  buttons, because the router and the shared states need them.

**An entry in Memories** has a glance of its own (`static/memory_preview.js`), so every
view shows a recording, a page or a message the same way:

```js
window.SolGlance.listen(root, { signal: ctx.signal }); // <a data-look="moment" href="…">
window.SolMemoryPreview.open({ href, opener: button, signal: ctx.signal });
```

Give such a link `aria-haspopup="dialog"`. This file loads after the first view is up,
so a view never calls `SolMemoryPreview` while it mounts. Until then the link is the
plain link it is.

`href` is the link to it: `/app/memories/{day}?stream={stream}#{segment}`, with
`/{tab}/{HHMMSS}` after it for a second, or `turn` and `at` in the query for a message.
Always send `stream`: two devices can have an entry of the same time. The glance reads
that entry, shows the lines around what the link names, and links to exactly `href`. An
entry that is gone says so and offers its day.

**A person**, and anything else with a page in Entities, has one too
(`static/person_preview.js`):

```js
<a data-look="person" data-look-name="…" aria-haspopup="dialog" href="/app/entities/#…">
window.SolPersonPreview.open({ href, name, opener: button, signal: ctx.signal });
```

`name` is on it while it loads. It shows what the journal has written down about them:
descriptions, other names, facets, how many notes and the last mention. A name that was
merged or deleted has no page to go to, and it says that.

**The return button** (`static/return.js`) is drawn by the shell above a view that was
opened by a link from a task. A view never draws its own.

**A view's way up from one thing to its list** is a link with the class `sol-parent`
that says the list's name. It shows whether or not there is a return above it.

## `GET /api/shell` (contract sketch)

The shell's per-request part, `no-store`, read on every page:

```json
{
  "app_names": ["activities", "backup", "body", "…", "home", "more", "…"],
  "version": "2.0.73",
  "clock": { "tz": "America/Denver", "label": "Denver", "today": "20261109" },
  "pinned": ["search", "entities", "thinking"]
}
```

- `app_names` lists the apps this router serves, in order: the registry, then
  `agents` when its routes are mounted. That can differ between routers, so it
  stays here, not in the shipped table.
- `version` is the journal's version. It stays here so a release doesn't change
  the shell's cached files when none of them changed.
- `clock` is the journal's zone, its label, and the journal's day key `today`
  (for clients with no zone table of their own, like the `solstone` CLI).
- `pinned` is the resolved `convey.pinned_views` list (defaulting to
  `memories`, `entities`, `activities`, and `curation`).
- `pin_offers_seen` is the `convey.pin_offers_seen` list of views whose
  one-time pin offer has already been accepted or dismissed.

The app definitions ship with the code, in `shell.js`, as
`window.SOL_SHELL_REGISTRY`:

```json
{
  "apps": [
    {
      "name": "home",
      "label": "today",
      "icon": "🏠",
      "icon_svg": "<svg …>",
      "date_nav": false,
      "app_bar": true,
      "pinnable": false,
      "focus": { "group": "keeps", "rank": 0 },
      "description": "today and yesterday, written up, and anything your journal needs from you",
      "source": "written by your journal from everything in it",
      "keywords": ["today", "home", "yesterday", "briefing", "week"],
      "rail_group": null,
      "rail_rank": 0,
      "workspace_url": "/app/home/workspace",
      "background_url": null
    }
  ],
  "settings": { "reporting_enabled": true }
}
```

Notes:

- The table holds every app any router can serve, the agents app included.
  Each app carries `app_bar`, `background_url`, `date_nav`, `description`,
  `focus`, `icon`, `icon_svg`, `keywords`, `label`, `name`, `pinnable`,
  `rail_group`, `rail_rank`, `source`, and `workspace_url`. `focus` is
  `{ "group": "keeps"|"shape"|"runs", "rank": <number> }`, or `null` on
  `more`. `rail_group` is `"management"` or `null`. The side rail's top group
  is home, then `pinned`, then more.
- `workspace_url` always points at the static workspace fragment route.
  `background_url` is always `null`.
- The shell endpoint carries **state the chrome needs on every page**, nothing
  app-specific. App state never rides on `/api/shell`.

## Per-app conventions

- **Initial state:** `GET /app/{name}/api/state`, with context as query
  params (`?day=YYYYMMDD`, `?facet={name}`) where the app is day- or
  facet-scoped. Apps whose existing granular APIs already serve first paint in
  one request may use those instead — the rule is *first paint costs at most
  one state fetch*, not endpoint proliferation.
- **All JSON routes** follow the HTTP API conventions in `CONVEY.md`
  (`/api/` namespacing, resource envelopes, `error_response` reason codes).
- **Workspace fragments contain no template constructs.** Anything the server
  used to interpolate becomes a field on the state endpoint.
- **Scoped styles:** fragment CSS stays prefixed per app (e.g. `.tr-`) as
  today.

## Rendering rules

- Build DOM with `document.createElement`/`textContent`, `<template>`
  clones, or template literals passed through `AppServices.escapeHtml` for
  every interpolated value. Never assign unescaped data to `innerHTML`.
- Markdown renders only through `AppServices.renderMarkdown` (sanitized).
- One renderer per event type: the same function renders an item whether it
  arrived from the initial-state fetch or from a live SSE/WS event. Dual
  render paths (server-rendered history + client-rendered live events) are a
  defect class, not a pattern.

## Loading, error, and empty states

Every workspace must be honest about what it knows:

- **Loading:** render an explicit loading state (skeleton or spinner with
  label) between mount and first data paint — never a blank region.
- **Failure:** a failed initial-state fetch renders a visible error state with
  the server's reason and a retry affordance (`ApiError` carries
  `reasonCode`/`correlationId`). Never render an empty-looking page on error —
  "no data" and "couldn't load" are different states and must look different.
- **Partial data:** when one source fails and others succeed, show what loaded
  and mark the gap; don't present partial data as complete.
- **Empty:** a true empty state says what would appear here and, where
  applicable, how to get it.

## Read bounds and the live stream

**Reads are bounded.** `api.js` gives every read two clocks, never a total:
a first-byte bound (30 s, or 60 s on the single-flight routes listed in
`api.js`) and a 20 s stall bound that every received byte resets. The bounds
apply to `apiJson`, the fragment fetch and every same-origin GET or HEAD
through `window.fetch`, which `api.js` wraps. They don't apply to `/sse/`,
`keepalive` requests or writes: a write has no deadline, so the client never
gives up on one that may still succeed. A read past its bound ends in the
view's error state when there is nothing to show yet. A loading state shows
"still working…" after 10 s.

**Retries are for transport only.** A GET through `apiJson` or the fragment
fetch is retried at most twice, about 1 s and then 3 s apart with jitter,
after a network error or a `502`, `503` or `504`. A plain `fetch` read is not
retried. A read that passed its bound is not retried either, because the
server is probably still running it.

**`apiJson` reads belong to their mount.** A newer in-page mount aborts the
`apiJson` reads an older one started, and their answers are never drawn.
Shell-level reads pass `scope: 'shell'` and outlive mounts. A plain `fetch`
read needs its own `signal`.

**What a failed read means is decided once.** `window.readOutcome(error)`
(`static/api.js`) answers for an error that `apiJson` or `ctx.read` rejected
with: `transient` when no usable answer came, so what the view already shows
still stands; `denied` when the read was refused; `failed` for everything else:
an error answer such as a `500`, a reply that isn't JSON, a write, or a mistake
in the view's own code. A read the view aborted with its own `signal` also
answers `failed`, so check that signal first. Never guess the outcome from the
error's type or status. `readOutcome` can't tell a brief `503` from a lasting
one, so a view that keeps its content through a `transient` read must still say
so when the failure lasts. The today view does this in `home.js`. An error that
`fetch` or its body rejected with is told the same way; an error answer that
`fetch` returned is the caller's to read.

**What a failed write means is told by `window.writeOutcome(error, { refused })`.**
`refused` lists the statuses and reason codes that the endpoint answers with
before it changes anything, or is a function of the error. The answers are
`refused`, `denied` (a `401` or `403` from the journal), `not_sent` (the change
never reached the journal) and `unknown`. A `500` is `unknown`, because the
journal can save a change and then fail. So is a lost reply, any other status
you didn't list, and a refusal you listed if the link was lost while the change
was on its way: the browser may have sent it twice. A refusal by the phone's
proxy is `unknown` then too, and also if the page was hidden meanwhile. A bare
status from 500 up never counts as listed, because a gateway can send it. Don't
tell the owner that an `unknown` change failed, and don't send it again. The
journal can still finish a change after the connection goes, so a read that
doesn't show it yet doesn't mean it failed.

**A change is sent once** (`static/writes.js`). `SolWrites.settle(ctx, …)` sends
it, reads the saved state when the reply is lost, and says what became of it. Its
answers are listed at the top of that file. A change that has to read something
before it can go does that in `first`, not in `send`: a lock, a lost link or a view
that goes then ends it before it is sent, also when the lock is already over. A change
that the page starts by itself passes `unasked`: it asks the owner nothing and leaves
no notice. Only the shell calls `lock`, `dropAll` and `otherJournal`.

**And it is made once** (`src/change_once.rs`). A browser that finds a used
connection cut before any reply sends the same request again by itself, and the
page isn't told. So `api.js` puts a new random name in `X-Solstone-Change` on
every change it sends to the journal, through `apiJson` or `fetch`, and only the
first request with that name reaches a handler. Any other copy is answered with a
`500` of the type `application/json; solstone-change=taken`, which `api.js` hands on
as a lost reply: the first copy may have been carried out, so the outcome is
`unknown`. A new handler needs nothing for it.
- **A view has to read back what it changed** (`SolWrites.settle`). Without names, the
  browser's second copy brought the answer to a saved change whose first reply was
  lost. With them it can't, so a view that doesn't read back would call a saved
  change unsaved. Keep both, or remove both.
- Pressing again sends another name, so it is another change.
- The names are kept in memory only, as hashes, for ten minutes after the request
  is over. A restart forgets them. A change without a name goes on as if this
  weren't there: other clients, the PIN screen before the PIN, and everything under
  `/init/`, because setup's page doesn't read back.
- It covers the local port, the owner's socket and the paired door. A caller that
  the browser gate or a device's authorization turns away takes no name.
  `session_gate` runs inside this layer, so a change it refuses keeps its name
  taken.

**A lock covers the view and leaves it there** (`static/dashboard-lock.js`). So
does a PIN grant that runs out, or the device's own lock when that is in use. Behind it `settle` sends, reads and tells nothing,
and what returns by itself (`ctx.onReturn`, `ctx.visibleInterval`) waits. The
stream stays open, but a view's `ctx.listen` handlers don't run while the page
rests, so a view reads in `ctx.onReturn` what its events would have told it. The
page forgets what each open change was, except its kind. At the unlock every open
change gets an answer first, and then `ctx.onReturn` runs. The answer is
`not_sent` for one that never left, or else `unconfirmed`. It is never `saved`,
even when the reply came behind the lock, because that reply may have said that
only part was done. If the view of a change has gone, the shell tells the owner in
a notice. So a control that waits for `settle` is free by the time its view reads
again, and needs no case of its own for a lock. `dropped` always means that the
view went, or that a newer press took over. The next change of a kind that is
still in doubt asks first.

The lock also pauses every `audio` and `video` in the document. A view that plays
from an `Audio` of its own stops it on `sol-dashboard-locked`, and an unlock
starts nothing.

**Work made of several changes stops at a lock, and when the journal is left.**
`solContinuity.visit()` returns a function that answers true until the PIN is needed,
another journal answers here or the owner's access ends, and never again after that.
Ask it before each further change. A lock may have come and gone since the last one,
and the owner who is there now didn't start this.

**A page doesn't outlive its journal.** When another one answers at the same address,
or this one ends the owner's access (a 401 or 403 of its own), the page goes dark at
once, sends no more changes, forgets what its tab had stored, and a new page is loaded. The browser keeps the addresses
from before, but Back to one opens the start page: each entry carries the tab's stay
in its journal (`solRoute.stay`), one the browser made for a hash too, and the page's
first script checks it before it writes anything. Only the tab's own stay is opened. One
that comes back without a stay can't say whose it was, so once a journal was left in the
tab it isn't opened either.
The window hears
`sol-dashboard-journal-left` first: end any request, and let go of any file or leave
question. A journal whose name can't be read is not another one.
When a different journal returns its ID, the page stores a note for the next page
(`solstone:switched`): a random word, and a hash of it with that new name. Nothing in it is
of the journal that was left. The next page's lock then says that another journal is there,
above the PIN field and in the field's description, if the one that answers is that very
journal. For any other journal with a name it only asks to check which one this is: the
first one can be back, or a third one be there. As soon as that one has answered the note is
only `changed`, with no hash of the journal that has gone again. `left` says only that
somebody was here: a page writes it when it leaves without knowing who comes, when there is
no note yet and a journal answers that can't say its name, and when it is open but can't tell
whose it still is. No lock says anything for that, and the first journal still isn't called
another one when it comes back. The note is gone once the owner has seen the dashboard of a
journal that says its name.

**The first view waits for the journal's name.** A reload or a Back that loads a page can
reach another journal before anything has said so, with what was searched for in the
address. The browser's own request can't be held, but the view can: `boot()` asks
`solDashboardLock.mayOpen()` before it takes the view's day and mounts it. What the page
reads ahead (`firstReads`) is at most the day in the path. It waits only in a tab that
knows which journal its stay is of (`solstone:heard`, a hash of the two, never the
journal's id). The same journal: the view opens. Another, or one that can't say its name:
the start page. An address that was typed, or followed from another site
(`solEntry.fromBefore` is false), is for whoever answers, so it is loaded again as a new
page, because this one has read what the tab kept of the old journal. No answer: the page
offers to try again, and opens by itself once there is one.

Both journals need this. The page and its code come from the one that answers, so one on an
older version waits for nothing, and a tab knows its journal only once it has loaded a page
that has it.

**Work that sends an owner's file or text on by itself first asks whose journal
answers.** The page hears of another journal a moment after it starts to answer, so
`visit()` alone can be late. `solContinuity.thisJournal()`, taken at the press, returns
a function that reads the name now and says `same`, `other`, `unproved`, `refused` or
`unread`.
Send only on `same`. Otherwise stop and let the owner start again: their next press asks
afresh, so a journal that has no name takes what they start whenever the page is connected.

**A change isn't sent while the link is known lost or the PIN is needed, then or
later.** It rejects at once as `not_sent`. Whether the PIN is needed is judged when the
change wants to go, not when the policy was last read: its time can run out on a page
that is hidden. The device's own lock has the same time, from when it was last known open;
the app's word that it is locked counts at once. Once the page knows that the policy
has changed, nothing goes until the new one is read. What a view saves as the page is being hidden still goes.
Behind the PIN only `POST /api/dashboard-lock/verify` leaves the page, and what is
sent with `resumes: true`. The PIN has a rule of its own (`lockAnswers` in
`static/dashboard-lock.js`): each time it goes, also after a refused try, the journal that
answers has said just before that its lock is the very one on the screen, by the lock's
random revision, and the page looks once more in the same turn as it sends. Otherwise the
PIN stays here, and the owner enters it again. A lock that has changed gets none either,
in the same journal neither.
What is open behind a PIN stays behind the lock it has (`strange` there). The page takes
another one only when it is its own journal's: by the name, once the page knows it, or
without one by a new revision that was said on the stream that had said the old one and
is still open. A missing name, `unmarked` and `off` tell nothing. The rule comes before
the page learns anything from an answer, and holds for every answer: the page's own
question, one that was overtaken, the PIN's. An answer with no name, no revision or no
word on the PIN is none at all. Until the rule is met the page stays covered, reads
nothing and sends no change (`held`), from the first answer it can't place. When that
one can still be its own journal's, because it was asked before the lock was last read or
while this tab saves a change to the lock, the page stays as it is and only sends nothing
until it has asked again. "try again" brings everything back once its own journal
answers, and "go to today" gives it up and loads the dashboard anew. All of this is the
page's say only until the turn in which it hands a request to the browser. One that is out
isn't called back, except the lock's own question: `static/dashboard-lock.js` aborts pending
lock checks when the page leaves and starts no new ones.
The answer and the PIN are two requests, so a journal that takes over
after the answer and before the PIN arrives gets the PIN from the page itself. Apart from
that, the browser can repeat a request that was cut off without telling the page. Pictures,
sound and downloads that a view names by address are loaded without `static/api.js`. Settings' own change is the one exception (`changed`): its
receipt counts when it is for the lock the page has, or for the one that write was sent
under, and Settings shows nothing as saved that `changed` turns down. For a lost link the shell tells the owner
that it wasn't saved. `resumes: true` is only for a sender that finds its own place
again: the pieces of an upload that has started, never its commit, and the notices'
seen marks, which wait by themselves until the notice is on screen.

**A change goes to the journal it was made in, or to none** (`changeWaits` in
`static/api.js`). While the page is sure whose journal answers, as under reads above, a
change goes in the same turn. Otherwise it waits until that journal has said its name.
One question does for every change made before it was asked, and all that wait go as
soon as the page is sure, in the order they were made. The journal may still save them
in another order, so use `SolWrites.settle` where that matters. On the same name a
change goes. Else it ends as `not_sent`, is never sent later, and the shell tells the
owner. For a sender that `resumes` it says nothing, because that one goes on by itself.
An answer from before a new stream doesn't count and is asked again. While a change
waits, the page holds something unfinished, so the browser asks before it closes.

**What a view saves as the page goes** is sent on three events: `pagehide`, the
document's `visibilitychange` to hidden, and `sol-page-resting` on the window. The last
is an app's word that it takes the page away. It comes first, before the page ends its
own stream, so the save goes at once. After it the page has no stream, and a change
waits.

When the page can't tell whose content it has and the journal that answers has a name,
no change goes, whatever its options: the page stays only for what is unfinished in it.

Two limits remain. A page that ends while a change waits takes the change with it. Each
question has 8 seconds. A change can wait for the rest of one and then for its own, or
have to ask again, so that wait has no fixed end. A phone can end a hidden page without
a word, and what was typed just before a close isn't waiting yet, so nothing asks about
it. And two journals that never had a name can't be told apart.

**The page rests, and returns once** (`static/continuity.js`). It rests while it
is hidden, or the phone or desktop app that shows it has it off screen, while its
link is lost, and while the dashboard is locked. It has returned when none of
those holds and the journal has answered since. Several that end together are one
return.
- Hiding the page or losing the link again ends a return that is still being
  checked. A late answer from before then is ignored.
- `ctx.onReturn(fn)` runs `fn` once per return. Read again what is on screen. A
  return during `fn`'s promise runs it once more afterwards. A view whose first
  load failed is mounted again instead.
- `ctx.visibleInterval(fn, ms)` stops at a rest, and runs once on the return.
  Don't use both for the same read. `AppServices.visibleInterval` takes
  `{ local: true }` for something drawn from what the page already has.
- `appEvents.linkLost()` is the one test for a lost link: something was asked,
  nothing answered, and nothing has since. Only the stream, or a good answer to
  that same question, ends it: another read's answer can be a cached file, old, or
  a refusal. A dropped stream, or a browser that says it is offline, only prompts
  the question. `onConnectionState` also reports the event bus, which can be down
  while the journal still answers.

**The phone or desktop app around the page can say whether it is on screen**
(`window.solDashboardHost` in `static/dashboard-lock.js`, contract in
`contracts/journal-web-host/continuity.json`). It is in the lock's file because
only that one and `static/journal-web-host.js` run before the PIN. What the app says
is a hint, and never unlocks or uncovers the page. In a browser, or an app that
says nothing, `onScreen` is always true and none of the states below occurs.
- **Hidden:** the stream closes, polls stop and open reads end. Those reads, and
  any started while hidden, go once the page is shown, so a view rarely sees an
  error. A `fetch` cut off in its body can't be asked again, and ends as
  `transient`.
  Only a read is ever asked again. A change already sent is left to finish, and
  one that a view saves on being hidden still goes.
- **Preparing:** the page was opened early and may never be seen. It reads and
  does nothing else: no stream, no focus. A change waits until the page is shown.
  Don't count something as seen while `onScreen` is false.
- **Shown:** the page answers `settled` with `content`, `empty`, `error` or
  `locked`. The app uncovers the page on that answer, so it needs a read of the
  lock's policy that was started for this showing, not an earlier one, a heartbeat
  or the clock. Without one the page says `unverified`, and goes on asking.
- **Journal unavailable:** while the app says so, the page asks for no policy and
  answers `unverified` once. If there is a PIN, the page is covered, as it is when
  a read fails. The app's next word that the journal is back starts one read. The
  stream opening and the owner's "try again" still start one too. Once the journal
  itself has answered something asked after the app's word, that word no longer
  counts, until a read gets no answer. An answer to something asked before the
  app's word uncovers nothing.
- **A refusal by the phone's proxy** (a `403` with `X-SPL-Loopback-Refused`) asks
  the app once to restore access, however many requests were refused together. Each
  read is then asked once more. If the app can't restore it, the app has no link to
  the journal, so the page treats it as a lost link: it stays as it is and goes on
  asking (`isGatewayFailure` in `static/api.js`). It never reloads, because the load
  would be refused too, and the owner's place and typing would be gone. A refused
  change isn't sent again. Only an app that can't restore access gets one reload, and
  not while the page holds unfinished work.
  **A browser's own tab** (`solDashboardHost.inTab`: none of the marks an app puts on
  its web view) gets the same refusal when the solstone app on that computer restarts,
  because each run has a new key. Only the owner can give the tab the new one, by opening
  the journal from the app. So that is a lost link too: the page stays, never loads
  again, and goes on once it is let in. The connecting dialog and the PIN screen say to
  open the journal from the app, in place of their usual words.
  A `401` or `403` from the journal itself is never treated like this.
- Every form of the dashboard's document has the type
  `text/html; charset=utf-8; solstone-continuity=1; solstone-window=1`. An app prepares a page only
  if its document says so, and cancels one that doesn't before it runs. A `304`
  has the same type, because a desktop's web view can hand its app that answer alone.
  Journals before `solstone-window` send a `304` with no type, and the kept copy's own stands.
- **What an answer has to tell a page goes in `Content-Type` or the body.** A
  phone's private link passes on only the headers on its own list, so one of the
  journal's own never gets there.

**A phone or tablet app takes its own Back** (`static/back_host.js`, contract in
`contracts/journal-web-host/back.json`). It has to know before the gesture starts
what the page would undo, so the page sends `back.state` once it is ready and on
each change: `layer` (something open over the view), `move` (a view still on its
way), `link` (the owner opened this page from another one) or `none`, and then the
app does what it does with its own Back. The app can read it at any time with
`solstoneJournalBackState()`, and `solstoneJournalBack()` undoes that one thing and
answers true or false at once. The menu, days, tabs and filters are no links.
What a link opened is `link` at any width; a panel the owner opened in the view is
`layer` only where it lies over the view, as in a narrow window. While a return it
began is still on its way, another call answers true and does nothing more. Behind the lock
it is `none`, and after a whole page load it starts at `none`. When the page is seen again, or comes back from
the browser's cache, it says its state once more, since the app may have missed it.
A message the app refuses isn't sent again on its own.

**A desktop app can draw its own window buttons over the page**
(`static/window_host.js`, contract in `contracts/journal-web-host/window.json`).
The window then has no title bar. The app says how tall its empty strip is and how
far down its buttons reach at each side, and nothing in the page can be pressed
under that strip. Everywhere else, all three numbers are 0 and none of this shows.
- `--window-top` is where the page starts: below the strip, and below the buttons
  too where they would lie on it. It is the one a view uses. The app's three numbers
  are `--window-strip`, `--window-start` (left) and `--window-end` (right). The
  shell's first script sets them, before the first paint and before a PIN.
- **Anything a view pins to the top of the window, or lets fill it, takes the strip
  into account:** `top: calc(var(--window-top, 0px) + 16px)`, and
  `100vh - var(--window-top, 0px)` for a height. That goes for sticky headers, side
  columns, overlays (their padding, not their backdrop) and a popover that a script
  places. `html` has the same `scroll-padding-top`, so an anchor or
  `scrollIntoView` already stops below it.
- The sky behind the page is drawn once more over the strip (`#window-top`), so
  nothing shows behind the buttons as the page scrolls. It is under the side menu
  and every dialog.
- The window's own scroll bar would run up beside the app's buttons, so it is off
  there and one that starts below the strip stands in for it (`#window-scroll`). The
  page still scrolls as the window: read `window.scrollY` and call `window.scrollTo`
  as everywhere.
- The app can ask for a view by its number in the side menu. The page keeps the last
  one asked for until the menu is drawn, the page is unlocked and on screen. It drops
  it when the window is put away, and ignores one that comes under a dialog.
- The page tells the app when Escape was of no use to it, so the app can leave full
  screen. A handler that uses Escape needs to do nothing for this: the page counts it
  as used when it was prevented or stopped, or when anything on the page changed.

**`/sse/events` wire contract.** Changes to it are additive only: the phone
runtime in `tools/mobile-serving` and `tools/journal_device_sim` read it too.
- On connect: `event: hello`, `retry: 2000` and
  `data: {"server_build":"<16 hex>"}`. `server_build` changes when the version
  or any recorded asset changes. The shell page carries the name of the build
  that served it (`data-build`), so a page also knows when the first stream it
  opens is another build's. The owner's next move to another view or day then
  loads the whole page.
- Every 5 s: `event: heartbeat` with
  `data: {"at":<unix ms>,"dashboard_lock_revision":<string or null>}`, in the same
  frame as a `: heartbeat` comment. The revision is `"off"` when no PIN is set, and
  `null` when the policy can't be read. The 15 s keep-alive comment also stays.
- No `id:`. The stream has no replay, so it doesn't promise a resume.

**The client heals the stream** (`websocket.js`). After 15 s with no event it
closes the stream and asks `/api/system/about` at once:
- an OK answer opens a new stream;
- a `401` or `403` takes the sign-in path, without a reconnect loop (a `403`
  carrying the phone proxy's refusal marker is a lost link in an app that can
  restore access and in a browser's own tab, and reloads the page once in any other
  app);
- no answer, or any other answer, asks again on a backoff that grows to every
  15 s, with jitter. A new stream that fails after an OK answer also waits on
  that backoff, so the client never loops.

**A lost link opens no dialog by itself.** The status mark changes, and the page
stays as it is. The connecting dialog opens 400 ms after the owner presses
something that needs the journal, and goes when the journal answers or the owner
cancels. It uses no file or web font, because it opens when neither can be loaded.
`appEvents.want(cancel)` is how a press asks for it; moves do that themselves.
`appEvents.checkLink()` asks whether the journal answers now. On a link already
known lost it answers false without asking. It answers `null` if the page was
hidden or shown meanwhile, because then nothing is known.

The `online` event, or the page coming back into view, asks at once when the
stream is already known lost. Otherwise a page coming back into view gives
its buffered events 3 s before it judges the stream silent. The status mark
never shows "connected" when the last event is more than 40 s old.

## Testing

- Component-level behavior is exercised by the static test pages under
  `core/crates/solstone-core-convey-shell/assets/static/tests/` — keep them green, add pages for new shared helpers
  (the mount helper, render helpers).
- Route-level behavior is tested in each app's crate: Rust tests next to the
  routes, and, where a workspace has them, DOM checks in `tests/*_dom.js`, each
  driven by a matching `tests/*_dom.rs`.
- The serving path has no template engine: pages are static files compiled into
  the binary.
