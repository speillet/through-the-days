---
status: proposed
date: 2026-12-03
---

# Edit terminal writing as Markdown only through an exact round trip

The journal stores each entry's writing as one Tiptap document. The desktop derives Markdown from it for viewing and copying, and that Markdown has never been edited (journal-editor). D-036 asks for light Markdown editing in the terminal.

Converting edited text back into a document can lose structure the dialect cannot express, such as underline or white space that CommonMark drops. It can also create structure the person did not intend.

The proposal puts three functions in journal-core:
- the desktop's Markdown export, reproduced byte for byte;
- a lossless editing form for the terminal;
- a parser limited to the journal's allowed nodes and marks.

The terminal saves edited text only when converting the stored document to text and back reproduces it exactly. Otherwise the writing is read-only in the terminal, while its check-in stays editable. Shared parity fixtures tie the Rust export to the desktop's TypeScript export.

The costs:
- Some entries written in the desktop app are read-only in the terminal.
- The dialect has to follow the editor's schema.

The benefit is that the document stays the single authority, and the desktop never receives a silently altered entry.

Alternatives considered:
- Plain paragraphs only, rejected by D-036.
- Parsing through the desktop's TypeScript at run time, which would need a JavaScript runtime next to the terminal.

This is a proposed design for add-terminal-journal, not delivered behavior.
