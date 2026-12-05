//! Agriculture public API: configuration and constants feed the models, trait-based
//! services and their implementations, and Actix Web controllers. Shared infrastructure
//! lives under `utils` (database pool, SQL migrations, environment reader, enums,
//! authentication extractor, logging, pagination, and job queue helpers).
//!
//! The `agriculture-api` binary in `src/main.rs` exposes the `serve`, `worker`,
//! `migrate`, and `create-admin` commands.

pub mod config;
pub mod constants;
pub mod controllers;
pub mod exceptions;
pub mod models;
pub mod services;
pub mod utils;
