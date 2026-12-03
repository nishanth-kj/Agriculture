use crate::exceptions::AiError;
use crate::models::database::Job;
use serde_json::Value;
use std::time::Duration;

#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait JobExecutorServiceTrait: Send + Sync {

    async fn execute(&self, job: &Job, deadline: Duration) -> Result<Value, AiError>;

}
