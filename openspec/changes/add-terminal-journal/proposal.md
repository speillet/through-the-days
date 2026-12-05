# Terminal journal

## Why

The person wants to write and reread their journal from a terminal, in a full-screen interface that feels like an interactive terminal tool rather than a command list (D-032). The journal authority already lives in a Tauri-free Rust crate and each data folder already has one exclusive owner, but there is no terminal front end. Rust also has no editable form of the writing document: Markdown is produced only by the desktop's TypeScript export.

## What Changes

- Add `diary`, a full-screen macOS terminal interface in English, for the same journal, preferences and backup plan as the desktop app (D-032). It makes no AI request in this version (D-033).
- Use one program at a time: `diary` and the desktop app share the existing exclusive data-folder ownership, and each refuses to open the journal while the other holds it (D-034).
- First scope (D-035):
  - writing Morning and Evening entries;
  - the complete optional check-in;
  - reading a date, recent entries, a month calendar, local search and the weekly review with its notes;
  - the encrypted daily backup.
  - Stored titles are shown but not edited, as in the desktop app.
- Write in light Markdown that becomes the same authoritative document. Writing whose document cannot round-trip exactly stays read-only in the terminal (D-036).
- Back up at quit when the daily backup is due, and offer Back up now. This uses the existing folder, registry, plan and Keychain passphrase (D-037).
- Refuse rather than repair. `diary` never creates, migrates, restores, settles or erases a journal. It does not offer trash, moving entries, preference changes or backup configuration.

## Capabilities

### New Capabilities

- `terminal-journal`: ownership and refusals at launch, writing, check-in, reading and backup in the terminal, terminal privacy and development isolation.

### Modified Capabilities

- `desktop-shell`: one running copy now covers the terminal journal, and a refusal names both programs.
- `journal-editor`: a light-Markdown editing surface returns to the one authoritative document only through an exact round trip; otherwise the writing stays read-only there.

## Impact

**Roadmap:** an independent front-end change on top of the delivered journal, reading views, ownership and backup format. It does not close any milestone's native acceptance and adds no journal schema.

**Dependencies:**
- journal-core's public journal, reading, review, emotion and backup API.
- The desktop shell's ownership lock, data-folder resolution and backup Keychain item.
- The desktop editor's exact-editing check, which every terminal document must pass.

A `diary` built from a different commit than the installed app refuses a journal it cannot read (ADR 0005); it never upgrades it. Schema work in progress, such as ACT, needs no terminal support beyond that refusal.

**Affected systems:**
- A new Tauri-free host crate moved out of the desktop shell, with no desktop behavior change.
- A new terminal crate and its binary.
- journal-core additions: Markdown conversion, drafts in the preference time zone, shared daily-backup bookkeeping.
- The desktop refusal message.
- CI, Make targets and documentation.

**Decisions:**
- Confirmed: D-032 to D-037, 3 December 2026.
- Engineering proposals, in design.md: the crate split, terminal libraries, the Markdown dialect and normal form, keeping the check-in editable when writing is read-only, autosave timing, passphrase handling and Make targets.
- Open question O-013 is deferred and changes nothing in this scope: whether a later version may offer to remember a passphrase typed in the terminal.
- The README's journal, check-in, reading and backup requirements apply unchanged to the data the terminal reads and writes.

**Non-goals:**
- AI, CBT or ACT in the terminal.
- Trash, restore, moving entries, erasure, settings and backup configuration.
- Journal creation or migration.
- Use at the same time as the desktop app.
- Non-macOS platforms.
- An external-editor mode, scriptable or non-interactive commands, and plaintext export.
