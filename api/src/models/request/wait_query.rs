use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WaitQuery {
    /// Try to run the job inline and return its result (bounded by `AI_SYNC_TIMEOUT_MS`).
    /// Falls back to `202` + `PENDING` when no capacity is free or the deadline passes.
    pub wait: Option<bool>,
}
