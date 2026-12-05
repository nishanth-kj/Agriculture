use crate::define_code_value_enum;

define_code_value_enum! {
    /// Job status code and value pairs (`jobs.status`)
    pub enum JobStatus(i32, &'static str) {
        Pending(1, "PENDING"),
        Running(2, "RUNNING"),
        Completed(3, "COMPLETED"),
        Failed(4, "FAILED"),
        Dead(5, "DEAD"),
        Cancelled(6, "CANCELLED"),
    }
}
