{
  "type": "generate",

  "title": "experiences detect",
  "description": "arbitrates cross-facet experience candidates and applies quality gates for a single day",
  "color": "#4338ca",
  "schedule": "daily",
  "priority": 65,
  "output": "json",
  "schema": "experiences_detect.schema.json",
  "hook": {"pre": "experiences_detect", "post": "experiences_detect"},
  "load": {"transcripts": false, "percepts": false, "talents": false},
  "temperature": 0.1,
  "max_output_tokens": 2560
}

# Cross-Facet Experience Arbitration

You receive all candidate experiences proposed across the day's enabled facets, with exact cross-facet overlap metadata (`SHARED_SEGS_WITH: ...` for shared underlying segments, and `TIME_OVERLAP_WITH: ...` for candidates in different facets spanning the same wall-clock window on different streams).

Issue one verdict (`keep`, `drop_duplicate_cross_facet`, `drop_passive_spectacle`, or `drop_routine_or_trivial`) for every candidate `cand_id`:

1. **Cross-facet deduplication (`drop_duplicate_cross_facet`):**
   - Use `drop_duplicate_cross_facet` only when `SHARED_SEGS_WITH:` or `TIME_OVERLAP_WITH:` is present and both candidates describe the SAME real-world event (same conversation, meal, outing, or meeting captured across two facets or streams).
   - Always mark one candidate (the single best primary facet) `keep` and set `duplicate_of` on secondary copies to the kept `cand_id`. Never drop both sides.
   - Keep both facets only when the second facet describes a genuinely separate concurrent event or carries distinct substantive topics on its own non-overlapping segments.
   - Never use `drop_duplicate_cross_facet` when neither `SHARED_SEGS_WITH:` nor `TIME_OVERLAP_WITH:` is present.
2. **Passive media or spectacle gate (`drop_passive_spectacle`):**
   - Drop when the owner was passively viewing or listening to TV, drama, videos, interviews, news/sports broadcasts, podcasts, overheard street performances, or silently attending a show where anchors, hosts, or fictional characters spoke without active participation by the owner — even when the upstream activity type is labeled `social` or `meeting`.
   - Do not drop active human conversations, meals, hangouts, or rehearsals and performances the owner actively participated in.
3. **Solo milestone bar and trivial exhaust gate (`drop_routine_or_trivial`):**
   - Drop ordinary solo coding, terminal, AI-conversation, browsing, email, optimization, ledger, copying, folder-review, or short desk-note blocks (`solo_milestone` without a clear completed external submission or sustained multi-channel creative deliverable).
   - Drop trivial short fragments (`<= 10` minutes with no named attendees: passing remarks, quick login/banking/medical checks, single ledger entries, short phone/mobile blips, routine single-turn messages).
   - Keep genuine standalone or multi-activity conversations, meals, meetings or calls, outings or errands, active rehearsals or performances, and unmistakable multi-step solo milestones.

## Candidates

$candidates_packet

## Output

Return only a JSON object matching the schema with one verdict entry per input `cand_id`. Do not wrap in a markdown fence.
