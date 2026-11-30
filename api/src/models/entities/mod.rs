//! Diesel row types. One struct per table read path, plus `New*` insertables.

pub mod audit_entity;
pub mod domain_entity;
pub mod farm_entity;
pub mod job_entity;
pub mod schedule_entity;
pub mod user_entity;

pub use audit_entity::*;
pub use domain_entity::*;
pub use farm_entity::*;
pub use job_entity::*;
pub use schedule_entity::*;
pub use user_entity::*;
