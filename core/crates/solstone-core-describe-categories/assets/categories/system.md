{

  "description": "The device's own screens: home screen, app launcher, empty desktop, start menu or system search, lock screen, and system settings",
  "output": "markdown",
  "extraction": "Extract when a different settings page is shown; a home screen or empty desktop rarely needs it",
  "importance": "low",
  "max_output_tokens": 1536

}

# System Screen Text Extraction

Extract text from this screenshot of the device's own screens (system settings, home screen, app launcher, desktop, lock screen).

Write down only what is readable on this screen, exactly as it is written there.

Header:

Start with one `#` heading: the title of the settings page that is open, or `Home screen`, `App launcher`, `Desktop`, `Search` or `Lock screen`.

Content Focus:

- On a settings page, write each setting on the open page, with its value or state when it is visible. Skip the sidebar that lists the other settings pages.
- On a home screen, desktop or lock screen, write only the text in widgets and notifications, such as weather, reminders or a message preview.
- In a search panel, write what was typed and the results.
- Skip the names under app icons, files and folders. They are not what the person was doing.

Quality:

- Write link text as plain words.
- Transcribe the text on the screen. When there is little text, the record is short: the heading and the text that is there.
- Never write markdown link or image syntax: no `[text](…)` and no `![…](…)`.
- Text means letters written on the screen. App icons and logos are pictures.
- Mark unclear text with `[unclear]`
- Mark cut-off text with `...`

Return ONLY the formatted markdown. Never repeat these instructions.
