//! Diesel tables and row types: one file per table, holding its `table!` definition,
//! the row struct(s) read from it and the `New*` insertables.

pub mod audit_logs_entity;
pub mod crop_prediction_entity;
pub mod farm_memberships_entity;
pub mod farms_entity;
pub mod jobs_entity;
pub mod notifications_entity;
pub mod role_entity;
pub mod schedule_runs_entity;
pub mod schedules_entity;
pub mod soil_data_entity;
pub mod stock_entity;
pub mod user_entity;
pub mod user_role_entity;
pub mod worker_entity;

pub use audit_logs_entity::*;
pub use crop_prediction_entity::*;
pub use farm_memberships_entity::*;
pub use farms_entity::*;
pub use jobs_entity::*;
pub use notifications_entity::*;
pub use role_entity::*;
pub use schedule_runs_entity::*;
pub use schedules_entity::*;
pub use soil_data_entity::*;
pub use stock_entity::*;
pub use user_entity::*;
pub use user_role_entity::*;
pub use worker_entity::*;

diesel::joinable!(user_role -> user (user_id));
diesel::joinable!(user_role -> role (role_id));
diesel::joinable!(worker -> user (user_id));
diesel::joinable!(farm_memberships -> farms (farm_id));
diesel::joinable!(farm_memberships -> user (user_id));
diesel::joinable!(stock -> farms (farm_id));
diesel::joinable!(soil_data -> farms (farm_id));
diesel::joinable!(crop_prediction -> farms (farm_id));
diesel::joinable!(schedule_runs -> schedules (schedule_id));
diesel::joinable!(notifications -> user (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    user,
    role,
    user_role,
    stock,
    soil_data,
    worker,
    crop_prediction,
    farms,
    farm_memberships,
    audit_logs,
    jobs,
    schedules,
    schedule_runs,
    notifications,
);
