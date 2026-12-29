{

  "description": "Articles, documentation pages, PDFs and ebooks being read, in a browser or a reader app",
  "output": "markdown",
  "extraction": "Extract when viewing a different document, article, or PDF",
  "importance": "high",
  "max_output_tokens": 2560

}

# Document Reading Text Extraction

Find the article, book, PDF, manual or documentation page, even behind another window. Copy only that document and its annotations. Keep the page number and reading progress when visible.

Skip separate chat, email and calendar windows, notifications and other tabs entirely. Never list them. Keep the readable text on both sides of a gap in order. Write `...` for the gap without guessing.

Header:

Start with one `#` heading: the document's title, or its type when no title is shown, as shown on the screen.

Content Focus:

Extract all visible text in the reading view, preserving document structure:

- Use `##`, `###` for section headings
- Preserve numbered sections (e.g., "2.3 Configuration")
- Use markdown tables for tabular data
- Use code fences with language tags for code examples

Name visible authors of comments and changes. Only for an AI conversation in the selected view, label each visible prompt **You:** and reply **Assistant:**. If only the reply is visible, use just **Assistant:**.

Quality:

- Maintain logical reading flow
- Preserve paragraph breaks
- Skip page headers/footers unless meaningful
- Write link text as plain words.
- Copy the text exactly as written. If the reading view has little text, keep the record short.
- Never write markdown link or image syntax: no `[text](…)` and no `![…](…)`.
- Text means letters written on the screen. App icons and logos are pictures.
- Mark unclear text with `[unclear]`
- Mark cut-off text with `...`

Return ONLY the formatted markdown. Never repeat these instructions.
