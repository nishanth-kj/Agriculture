//! Diesel tables and row types: one file per table with its `table!` definition and
//! the row structs read from or inserted into it.

pub mod audit_logs;
pub mod crop_prediction;
pub mod farm_memberships;
pub mod farms;
pub mod jobs;
pub mod notifications;
pub mod role;
pub mod schedule_runs;
pub mod schedules;
pub mod soil_data;
pub mod stock;
pub mod user;
pub mod user_role;
pub mod worker;

pub use audit_logs::{AuditRow, NewAudit};
pub use crop_prediction::{CropPredictionRow, NewCropPrediction};
pub use farm_memberships::{MembershipRow, NewMembership};
pub use farms::{FarmRow, NewFarm};
pub use jobs::{JobRow, NewJob};
pub use notifications::{NewNotification, NotificationRow};
pub use role::RoleRow;
pub use schedules::{NewSchedule, ScheduleRow};
pub use soil_data::{NewSoil, SoilRow};
pub use stock::{NewStock, StockChanges, StockRow};
pub use user::{NewUser, UserRow};
pub use user_role::NewUserRole;
pub use worker::{NewWorker, WorkerRow};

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
