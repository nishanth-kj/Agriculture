use crate::define_code_value_enum;

define_code_value_enum! {
    /// Global role code and value pairs (code = legacy `role.id`, value = `role.name`)
    pub enum GlobalRole(i32, &'static str) {
        Admin(1, "ADMIN"),
        Farmer(2, "FARMER"),
        Worker(3, "WORKER"),
    }
}
