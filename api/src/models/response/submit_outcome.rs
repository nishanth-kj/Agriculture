use crate::models::response::JobDto;

/// Result of `POST /jobs`.
pub struct SubmitOutcome {
    pub job: JobDto,
    /// True when the job is in a terminal state (respond `200`), else `202`.
    pub finished: bool,
}
