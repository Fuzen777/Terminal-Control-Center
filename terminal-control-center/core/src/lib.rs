//! Terminal Control Center's logic, with no Tauri dependency: the roots, the index, the providers, the runner and the
//! settings live here, with their tests. The app crate (`src-tauri`) only exposes them to the UI as commands and events.
//!
//! Types the UI reads derive `ts_rs::TS` with `#[ts(export)]`: `cargo test` writes them to the UI's `src/bindings`.

pub mod app_info;
pub mod runner;
mod sync;
pub mod title_bar;
pub mod windows_build;
