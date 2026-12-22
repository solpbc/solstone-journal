{
  "type": "generate",

  "title": "speaker attribution",
  "description": "names who spoke, where it can, by matching voices with the ones your journal keeps. no model is asked.",
  "schedule": "segment",
  "priority": 40,
  "output": "json",
  "color": "#d84315",
  "hook": {"pre": "speaker_attribution"},
  "load": {"transcripts": true, "talents": {"screen": true}},
  "max_output_tokens": 6400

}

This talent never reaches a model. Its pre-step matches each line's voice, writes the labels and stops.
