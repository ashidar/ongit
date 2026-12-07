//! inlinegit — a terminal UI that mirrors VS Code's Source Control view.
//!
//! The crate is split into a read layer (`git`), a state machine (`app`) and
//! pure rendering (`ui`). Every git operation goes through [`git::Repo`] so
//! that command logging, environment handling and error reporting stay in one
//! place.

pub mod app;
pub mod config;
pub mod git;
pub mod input;
pub mod ui;
