package com.example.agriculture.constants;

/** Job status (`jobs.job_status`). Mirrors api/src/constants/job_status.rs. */
public enum JobStatus implements CodeEnum {
    PENDING(1, "Pending"),
    RUNNING(2, "Running"),
    COMPLETED(3, "Completed"),
    FAILED(4, "Failed"),
    DEAD(5, "Dead"),
    CANCELLED(6, "Cancelled");

    private final int code;
    private final String value;

    JobStatus(int code, String value) {
        this.code = code;
        this.value = value;
    }

    @Override public int code() { return code; }
    @Override public String value() { return value; }

    public static JobStatus fromCode(int code) {
        return CodeEnum.fromCode(JobStatus.class, code);
    }

    public static String value(int code) {
        return CodeEnum.value(JobStatus.class, code);
    }
}
