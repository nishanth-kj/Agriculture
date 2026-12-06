use crate::define_code_value_enum;

define_code_value_enum! {
    /// Global role code and value pairs (code = legacy `role.id`, value = `role.name`)
    pub enum GlobalRole(i32, &'static str) {
        ADMIN(1, "Admin"),
        FARMER(2, "Farmer"),
        WORKER(3, "Worker"),
    }
}
