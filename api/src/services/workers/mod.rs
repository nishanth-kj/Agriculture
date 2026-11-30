//! Background workers run by the `worker-service` binary.
//!
//! The PostgreSQL `FOR UPDATE SKIP LOCKED` job workers, lease sweeper and scheduler
//! (ADR-0005, ADR-0006) are added in phases P6/P7.
