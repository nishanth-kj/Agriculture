//! Agriculture public API: `config` → `constants` → `models` (dtos, entities: one file per table with its `table!` and rows)
//! → `services` → `controllers`, with `utils` for shared helpers (db pool, migrations,
//! env reader, enums, `AuthUser` extractor). Binaries: `src/main.rs` (HTTP API) and
//! `src/bin/worker_service.rs` (queue workers and scheduler).

pub mod config;
pub mod constants;
pub mod controllers;
pub mod exceptions;
pub mod models;
pub mod services;
pub mod utils;
