//! Agriculture public API.
//!
//! Layout follows the in-house Post-Board crate:
//! `config` → `db` → `constants` → `models` (dtos/entities) → `services` → `controllers`,
//! with `utils` for shared helpers (including the `AuthUser` extractor).

pub mod config;
pub mod constants;
pub mod controllers;
pub mod db;
pub mod models;
pub mod schema;
pub mod services;
pub mod utils;
