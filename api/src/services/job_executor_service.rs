use crate::exceptions::AiError;
use crate::models::database::JobRow;
use serde_json::Value;
use std::time::Duration;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait JobExecutorServiceTrait: Send + Sync {

    async fn execute(&self, job: &JobRow, deadline: Duration) -> Result<Value, AiError>;

}
