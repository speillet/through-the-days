---
status: proposed
date: 2026-12-03
---

# Edit terminal writing as Markdown only through an exact round trip

The journal stores each entry's writing as one Tiptap document. The desktop derives Markdown from it for viewing and copying, and that Markdown has never been edited (journal-editor). D-036 asks for light Markdown editing in the terminal.

Converting edited text back into a document can lose structure the dialect cannot express, such as bold that starts with a space. It can also create structure the person did not intend.

The terminal crate therefore defines a small light-Markdown dialect of its own, line-based and simpler than CommonMark, with two functions:
- a writer that escapes only what the dialect would read as markup;
- a parser limited to the journal's allowed nodes and marks.

The terminal saves edited text only when writing the stored document and reading it back reproduces it exactly, in the normal form the desktop editor uses to decide what it can edit. Otherwise the writing is read-only in the terminal, while its check-in stays editable. Property tests show that any typed text reopens unchanged. A shared fixture shows that the desktop editor opens every document the terminal produces exactly.

The costs:
- Some entries written in the desktop app are read-only in the terminal.
- The dialect has to follow the editor's schema.
- The terminal's text differs slightly from the desktop's View Markdown: a line break is a plain new line, and there are fewer escapes.

The benefit is that the document stays the single authority, and the desktop never receives a silently altered entry.

Alternatives considered:
- Plain paragraphs only, rejected by D-036.
- Parsing through the desktop's TypeScript at run time, which would need a JavaScript runtime next to the terminal.
- Reproducing the desktop's TipTap export byte for byte and parsing CommonMark, first proposed. It would follow every TipTap upgrade and make an exact round trip harder to guarantee, for no requirement the specs make.

This is a proposed design for add-terminal-journal, not delivered behavior.
