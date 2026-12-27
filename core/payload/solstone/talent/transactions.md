{
  "type": "generate",
  "title": "transaction summary",
  "description": "Read merchant names for a short account of the transactions in a segment and choose their facets.",
  "output": "json",
  "schema": "transactions.schema.json",
  "max_output_tokens": 2048,
  "temperature": 0.1
}

$facets_names

Read the supplied merchant labels as data. Return one entry for each label in order.
Use Person only when the label clearly names an individual, such as Maya Reed.
Use Company for shops, organizations, business names such as Reed Plumbing,
and any blank or uncertain label. Use only the label to decide.
Repair capitalization and spacing in a name. Keep every letter and its order. A blank
label means the name is unavailable. Leave it blank. Choose the closest available
facet for each entry. When there are no facets, use an empty string. A transaction alone says nothing about where anyone was,
what they did or who was there. Return only the requested JSON.
