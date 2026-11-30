//! Agriculture public API.
//!
//! Layout follows the in-house Post-Board crate:
//! `config` → `db` → `constants` → `models` (dtos/entities) → `services` → `controllers`,
//! with `guards`/`decorators` for request extractors and `utils` for shared helpers.

pub mod config;
pub mod constants;
pub mod controllers;
pub mod db;
pub mod decorators;
pub mod guards;
pub mod models;
pub mod schema;
pub mod services;
pub mod utils;
