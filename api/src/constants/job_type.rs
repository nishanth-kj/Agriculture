use crate::define_code_value_enum;

define_code_value_enum! {
    /// Job type code and value pairs (`jobs.job_type`)
    pub enum JobType(i32, &'static str) {
        SoilFertility(1, "soil_fertility"),
        CropRecommendation(2, "crop_recommendation"),
        CropYield(3, "crop_yield"),
        PestDiagnosis(4, "pest_diagnosis"),
        AssistantChat(5, "assistant_chat"),
        Reminder(6, "reminder"),
    }
}
