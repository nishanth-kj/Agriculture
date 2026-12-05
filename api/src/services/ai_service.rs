use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use serde_json::Value;

use crate::exceptions::AiError;

pub type AiFuture<'a> = Pin<Box<dyn Future<Output = Result<Value, AiError>> + Send + 'a>>;

/// The internal AI service (ADR-0004), abstracted so job logic can be tested without Django.
#[rustfmt::skip]
pub trait AiServiceTrait: Send + Sync {

    fn infer<'a>(&'a self, endpoint: &'a str, input: &'a Value, deadline: Duration) -> AiFuture<'a>;

}
