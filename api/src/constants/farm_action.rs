use crate::define_code_value_enum;

define_code_value_enum! {
    /// Farm action code and value pairs
    pub enum FarmAction(i32, &'static str) {
        VIEW(1, "View"),
        MANAGE_INVENTORY(2, "Manage Inventory"),
        RUN_ANALYSIS(3, "Run Analysis"),
        MANAGE_SCHEDULES(4, "Manage Schedules"),
        EDIT_FARM(5, "Edit Farm"),
        MANAGE_MEMBERS(6, "Manage Members"),
    }
}
