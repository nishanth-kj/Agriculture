//! Durable job platform on PostgreSQL (ADR-0005, #40).

pub mod ai_client;
pub mod executor;
pub mod job_service;
pub mod job_types;
pub mod queue;

pub use ai_client::{AiClient, AiError, HttpAiClient};
pub use executor::JobExecutor;
pub use job_service::JobService;
