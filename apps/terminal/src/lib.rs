//! `diary`: a full-screen terminal interface for the Through the Days journal
//! (openspec/changes/add-terminal-journal).
//!
//! It opens the same journal as the desktop app, one program at a time: `launch` claims the
//! data folder's ownership and refuses, rather than repairs, any journal it cannot read. It shows
//! a date's Morning and Evening entries, navigates dates, edits an entry's writing as light
//! Markdown (`markdown`, `writing`) and its check-in (`checkin`), with the desktop's depth,
//! Gentle view, completion and check-in rules (`rules`). It rereads the journal (`reading`)
//! and makes today's backup as it quits, or on request (`backup`).
//! Journal text appears only on the terminal's alternate screen; nothing else in the crate
//! prints, apart from `report`, which never prints journal content.

#![deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)]

pub mod app;
pub mod autosave;
pub mod backup;
pub mod backup_view;
pub mod calendar;
pub mod checkin;
pub mod checkin_view;
pub mod document;
pub mod editor;
#[cfg(test)]
pub mod fixture;
pub mod launch;
pub mod markdown;
pub mod reading;
pub mod reading_view;
pub mod report;
pub mod rules;
pub mod sanitize;
pub mod terminal;
pub mod theme;
pub mod view;
pub mod writing;
