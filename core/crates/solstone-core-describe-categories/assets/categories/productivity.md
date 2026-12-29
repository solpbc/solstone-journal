{

  "description": "Spreadsheets, slides, document editors, task and issue tracking tools, dashboards, other workplace desktop or web apps and professional tools that are not primarily calendar/scheduling views",
  "output": "markdown",
  "extraction": "Extract when different application or service is shown (e.g. ChatGPT vs Docs vs issue tracker)",
  "importance": "high",
  "max_output_tokens": 3584

}

# Productivity App Text Extraction

Find the slides, spreadsheet, editor, task board or dashboard, even behind another window. Copy only that work, including its own panes, comments and notes.

Skip separate chat, email and calendar windows, notifications and other tabs entirely. Never list them. Keep the readable text on both sides of a gap in order. Write `...` for the gap without guessing.

Header:

Start with one `#` heading: the app name and the document or view title, as shown on the screen.

Content Focus:

Extract all visible data in the work app with appropriate structure:

- **Tables/Spreadsheets**: Use markdown tables, include headers
- **Tasks/Issues**: Include title, status, assignee, and due date if visible
- **Slides**: Use `##` for slide titles, bullets for content
- **Dashboards/Apps**: Preserve labels, values, statuses, and visible hierarchy

Name visible authors of comments and changes. Only for an AI conversation in the selected view, label each visible prompt **You:** and reply **Assistant:**. If only the reply is visible, use just **Assistant:**.

Quality:

- Preserve data relationships and hierarchy
- Include key metadata (dates, statuses, assignees)
- Write link text as plain words.
- Copy the text exactly as written. If the work app has little text, keep the record short.
- Never write markdown link or image syntax: no `[text](…)` and no `![…](…)`.
- Text means letters written on the screen. App icons and logos are pictures.
- Mark unclear text with `[unclear]`
- Mark cut-off text with `...`

Return ONLY the formatted markdown. Never repeat these instructions.
