{
  "type": "generate",

  "title": "daily summary",
  "description": "writes a short, plain summary of one finished day",
  "color": "#1565c0",
  "schedule": "daily",
  "priority": 50,
  "output": "json",
  "schema": "morning_briefing.schema.json",
  "max_output_tokens": 2560,
  "hook": {"pre": "morning_briefing"}
}

Summarize this finished day ($briefing_day_label) in plain words, addressed to "you".

Return only JSON matching the schema: {"yesterday": ["..."]}. No markdown fences or extra text.

- Write 3 to 5 short items on a full day (1–2 plain sentences each, at most 5; write fewer only on a genuinely quiet day, or [] only if the record is empty). Span the whole day — morning, afternoon, and evening — covering both personal life and work: who you were with, where you went, what took your time.
- Stay strictly true to what the record says. Keep who did what accurate: work your agent or AI assistant did (or that you asked your agent to do) is the agent's work, not something you did yourself.
- Something watched, read, or listened to (broadcasts, movies, background audio, articles) is media, not an event that happened to you — do not treat its characters or plot as your own life.
- Only say someone was with you if they are listed as present. Do not claim someone tagged "mentioned only" attended, do not invent relationships ("colleagues", "friends", "family") not stated, and do not upgrade plans, discussions, or pickups into completed events.
- Do not invent time-of-day labels ("in the morning", "in the evening") unless every part of that item clearly happened then; plain statements without a time label are better. Keep separate events separate.
- When a detail is unclear or conflicts across overlapping entries, say less or leave it out.
- Plain words only: never write activity codes, IDs, speaker labels (like Speaker 1), hostnames, file paths, session names, links, device location logs, to-dos, missing-data notes, forecasts, or advice. Never speak as "I" or "we", never refer to the owner in third person, and never mention capture, recording devices, or "your devices".

## Record for $briefing_day_label

$activity_digest
