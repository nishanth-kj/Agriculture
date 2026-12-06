use crate::define_code_value_enum;

define_code_value_enum! {
    /// Farm role code and value pairs
    pub enum FarmRole(i32, &'static str) {
        FARM_OWNER(1, "Farm Owner"),
        FARM_MANAGER(2, "Farm Manager"),
        FIELD_WORKER(3, "Field Worker"),
        AGRONOMIST(4, "Agronomist"),
    }
}
