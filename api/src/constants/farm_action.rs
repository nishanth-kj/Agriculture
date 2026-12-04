use crate::define_code_value_enum;

define_code_value_enum! {
    /// Farm action code and value pairs
    pub enum FarmAction(i32, &'static str) {
        View(1, "view"),
        ManageInventory(2, "manage_inventory"),
        RunAnalysis(3, "run_analysis"),
        ManageSchedules(4, "manage_schedules"),
        EditFarm(5, "edit_farm"),
        ManageMembers(6, "manage_members"),
    }
}
