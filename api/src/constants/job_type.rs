use crate::define_code_value_enum;

define_code_value_enum! {
    /// Job type code and value pairs (`jobs.job_type`)
    pub enum JobType(i32, &'static str) {
        SOIL_FERTILITY(1, "Soil Fertility"),
        CROP_RECOMMENDATION(2, "Crop Recommendation"),
        CROP_YIELD(3, "Crop Yield"),
        PEST_DIAGNOSIS(4, "Pest Diagnosis"),
        ASSISTANT_CHAT(5, "Assistant Chat"),
        REMINDER(6, "Reminder"),
    }
}
