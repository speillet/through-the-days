//! `diary`: a full-screen terminal interface for the Through the Days journal
//! (openspec/changes/add-terminal-journal).
//!
//! It opens the same journal as the desktop app, one program at a time: `launch` claims the
//! data folder's ownership and refuses, rather than repairs, any journal it cannot read. This
//! first slice reads only: it shows a date's Morning and Evening entries and navigates dates.
//! Journal text appears only on the terminal's alternate screen; nothing else in the crate
//! prints, apart from `report`, which never prints journal content.

#![deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)]

pub mod app;
pub mod document;
pub mod launch;
pub mod markdown;
pub mod report;
pub mod sanitize;
pub mod terminal;
pub mod theme;
pub mod view;
