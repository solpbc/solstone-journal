# Reading a journal from a tile

Bundle [solstone-tile.js](../client/solstone-tile.js) at `/lib/solstone-tile.js`. Use an external module script. Render journal strings with `textContent`. Keep images and data in memory while the tile is open.

```js
import {connect} from './lib/solstone-tile.js'
const api = await connect()
if (api) {
  const {today} = api.ready.context
  const first = await api.read('activities', {from:today, to:today, limit:5})
  for (const item of first.items) {
    const button = document.createElement('button')
    button.textContent = item.title
    button.onclick = () => api.openRecord(item.open_handle)
    document.body.append(button)
  }
}
```

When `connect()` returns null, show a standalone view. If discovery fails after the bridge loads, the promise rejects. Catch the error and offer a retry. Use `await api.discover()` to refresh capabilities and context. The client calls `sys.discover` with no parameters and limits concurrent reads to three. Check `api.ready?.capabilities.ops` for the full name, such as `journal.v1.photos`. Pass only the last part to `read`. An optional manifest entry `"protocols":{"solstone.journal":{"version":1}}` describes compatibility. It grants no access.

## Choosing a read

Use inclusive dates in the journal's time zone, from one to 366 days through `today`. Both `from` and `to` are required wherever the table says dates. Use facet and entity IDs from the corresponding lists. Omit unused fields.

| Read | Parameters besides paging | Result |
| --- | --- | --- |
| facets | none | Names, IDs and descriptions |
| entities | optional facet, q | Entities and their facet IDs |
| entity | ref from entities | One entity with a notes_page |
| speakers | dates, optional facet | Counts of spoken lines by speaker ID, including owner and unknown |
| transcriptLines | dates, optional facet | Spoken text with separate fields for time, speaker and screen_ref. A candidate is a suggestion only. |
| glows | dates | The owner's typed or transcribed words, with `day` and `text` only. No camera descriptions, media or handles. |
| bodyDays | dates | Movement, readings and nights by source and recorder. Sleep belongs to the morning of waking. A missing value differs from zero. |
| places | dates | Stays and visits, plus ranked places. Once the phone has reported leaving, a visit past midnight is a row on each day it covers and counts as one visit. `start_day` is there when it began on another day, `end_day` when it ended on one. |
| photos | dates, optional facet, q, entity | Photos with thumbnail availability |
| activities | dates, optional facet, entity | Activity records by facet. Match people by participant_ids and display names from participants. |
| activityRollup | dates, group_by, optional facet, entity | groups with key and count, plus total. Group by month, day, hour, facet, activity or person ID. |
| coPresence | dates, optional facet | Ranked people and edges between IDs |
| search | dates, q, optional facet | Short matches from notes, calendar, documents, messages, transcripts and experiences |
| media | ref, optional variant of thumb | One JPEG thumbnail when available |

Lists use `items`, except `groups` and `edges` above. Pass `limit` from 1 to 100 (default 50). When `has_more` is true, repeat the same query with `cursor: page.next_cursor`. Read the paging fields inside `notes_page` for entity notes. Check `coverage` on every page. Treat `partial` or `lower_bound` as incomplete. `no_data` means the paged list is empty. A row marked `truncated` omits some content. Allow extra response fields and unknown values.

Use `await api.thumbnail(ref)` for a photo, entity or transcript screen_ref. It returns an image source or null. For dimensions, total_bytes and the difference between unavailable and unsupported, use `await api.read('media', {ref})`. Media fits one message, up to 45,056 JPEG bytes. Audio and full resolution are unsupported. Use `api.openRecord(handle)` only on a person's action. Pass an open_handle or latest_open_handle. References, handles and cursors expire with the session. Fetch fresh ones after reopening. IDs are for matching rows.

Check discovery for `journal.v1.glows` before calling `api.read('glows', {from, to})`. The newest day comes first. Within each day, recordings and their lines follow time order. Long lines split into rows of up to 8,192 UTF-8 bytes at character boundaries. A split keeps all the text. The 49,152-byte page limit includes JSON escaping and the reply envelope. If a row must be shortened to fit, it carries `truncated: true`. Coverage is `partial` if text was shortened, the scan reached its limit or some speech is pending or failed. Show available words and offer a refresh. An empty date range or a glow with only camera images can return `no_data`.

## Preferences and errors

Use `api.store.put(key, value)` with strings. Read `(await api.store.get(key)).value`, list `(await api.store.list(prefix)).keys` or call `api.store.delete(key)`. Keep only preferences here. Check `api.ready.capabilities.store` for limits. See [built-in requests and replies](../vocabulary-envelope.v1.vectors.json) for discovery, preferences and opening a record.

Catch errors by `code`. Correct an `invalid` request. Restart paging on `expired_continuation`. Show an unavailable state for `not_available`, back off for `quota` and offer a retry for `temporary_failure`. Handle `partial` without assuming a complete answer. Call `api.close()` when finished.

See the [example requests](vectors.json) in this directory. Each [operation schema](facets.schema.json) covers the operation name, parameters and successful result. The synthetic examples use placeholders beginning with @ for opaque values. [v1.tile](v1.tile) keeps the original client and a facets query for compatibility tests. Its script uses a root import. Match the import to the file path in your tile.
