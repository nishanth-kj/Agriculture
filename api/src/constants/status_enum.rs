use crate::define_code_value_enum;

define_code_value_enum! {
    /// Generic status code and string value pairs (legacy `status` columns)
    pub enum StatusEnum(i32, &'static str) {
        Active(1, "Active"),
        Inactive(0, "Inactive"),
    }
}

pub type Status = StatusEnum;
