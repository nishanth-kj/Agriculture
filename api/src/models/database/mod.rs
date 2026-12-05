//! Diesel tables and models: one file per table with its `table!` definition, the table's
//! struct (read, insert and update) and its query functions. Primary keys are `<table>_id`.

pub mod audit_logs;
pub mod crop_prediction;
pub mod farm_memberships;
pub mod farms;
pub mod jobs;
pub mod notifications;
pub mod schedule_runs;
pub mod schedules;
pub mod soil_data;
pub mod stock;
pub mod user;
pub mod user_role;
pub mod worker;

pub use audit_logs::AuditLog;
pub use crop_prediction::CropPrediction;
pub use farm_memberships::FarmMembership;
pub use farms::Farm;
pub use jobs::Job;
pub use notifications::Notification;
pub use schedule_runs::ScheduleRun;
pub use schedules::Schedule;
pub use soil_data::SoilData;
pub use stock::Stock;
pub use user::User;
pub use user_role::UserRole;
pub use worker::Worker;

diesel::joinable!(user_role -> user (user_id));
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
