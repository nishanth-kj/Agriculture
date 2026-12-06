use crate::define_code_value_enum;

define_code_value_enum! {
    /// Job status code and value pairs (`jobs.status`)
    pub enum JobStatus(i32, &'static str) {
        PENDING(1, "Pending"),
        RUNNING(2, "Running"),
        COMPLETED(3, "Completed"),
        FAILED(4, "Failed"),
        DEAD(5, "Dead"),
        CANCELLED(6, "Cancelled"),
    }
}
