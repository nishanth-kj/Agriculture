use crate::define_code_value_enum;

define_code_value_enum! {
    /// Farm role code and value pairs
    #[derive(utoipa::ToSchema)]
    #[serde(rename_all = "snake_case")]
    pub enum FarmRole(i32, &'static str) {
        FarmOwner(1, "farm_owner"),
        FarmManager(2, "farm_manager"),
        FieldWorker(3, "field_worker"),
        Agronomist(4, "agronomist"),
    }
}
