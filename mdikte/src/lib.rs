//! mdikte: press a key, talk, and the text is typed into the window in front.
//!
//! A rewrite of [Dikte](https://github.com/yusufipk/dikte) for margo (see
//! `NOTICE`). No GTK and no async runtime in here: the shell draws, this
//! crate listens, writes down and types. The design is in
//! `docs/superpowers/plans/2027-01-01-mdikte.md`.

pub mod agents;
pub mod assistant;
pub mod chat;
pub mod config;
pub mod deliver;
pub mod dictation;
pub mod dictionary;
pub mod difflib;
pub mod download;
pub mod engines;
pub mod files;
pub mod hear;
pub mod holdkey;
pub mod holdwatch;
pub mod http;
pub mod keyboard;
pub mod keys;
pub mod local;
pub mod meeting;
pub mod models;
pub mod postscript;
pub mod presets;
pub mod profiles;
pub mod program;
pub mod prompts;
pub mod ready;
pub mod record;
pub mod service;
pub mod speakers;
pub mod spoken;
pub mod srtwrap;
pub mod store;
pub mod takeover;
pub mod text;
pub mod vad;
