package com.example.agriculture.constants;

/** Job type (`jobs.job_type`). Mirrors api/src/constants/job_type.rs. */
public enum JobType implements CodeEnum {
    SOIL_FERTILITY(1, "Soil Fertility"),
    CROP_RECOMMENDATION(2, "Crop Recommendation"),
    CROP_YIELD(3, "Crop Yield"),
    PEST_DIAGNOSIS(4, "Pest Diagnosis"),
    ASSISTANT_CHAT(5, "Assistant Chat"),
    REMINDER(6, "Reminder");

    private final int code;
    private final String value;

    JobType(int code, String value) {
        this.code = code;
        this.value = value;
    }

    @Override public int code() { return code; }
    @Override public String value() { return value; }

    public static JobType fromCode(int code) {
        return CodeEnum.fromCode(JobType.class, code);
    }

    public static String label(int code) {
        return CodeEnum.label(JobType.class, code);
    }
}
