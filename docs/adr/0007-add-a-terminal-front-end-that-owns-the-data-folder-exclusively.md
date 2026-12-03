---
status: proposed
date: 2026-12-03
---

# Add a terminal front end that owns the data folder exclusively

The person wants to use the journal from a full-screen terminal interface (D-032), with one program at a time (D-034). journal-core, the journal authority, has no Tauri dependency. Every desktop build already holds an exclusive lock on its data folder before any journal, settings, cleanup or recovery work.

The proposal is a separate `diary` binary that links journal-core directly and claims the same lock. The data-folder, ownership and backup-Keychain code it needs moves from the desktop shell into a shared Tauri-free crate rather than being duplicated.

Alternatives considered:
- A client that talks to the running app over a local socket. It would need the desktop to be open and would add an inter-process command surface.
- Reusing the desktop's application state. It would link WebKit and bring migration, restore and erasure into the terminal.
- Live sharing. The desktop would have to notice outside changes, and to block restore and erasure while another program writes.

The cost of the simpler design:
- The person must quit one program to use the other.
- The terminal refuses unfinished restores, needed upgrades, and newer or damaged journals instead of repairing them.
- Both programs must be built from the same commit. A mismatch is refused by the reader version (ADR 0005) rather than altering the journal.

This is a proposed design for add-terminal-journal, not delivered behavior.
