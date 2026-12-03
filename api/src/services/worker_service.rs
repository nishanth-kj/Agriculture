use std::time::Duration;

use tokio::sync::watch;

/// Background loops run by `agriculture-api worker`: job workers, lease sweeper and
/// scheduler. Each loop stops claiming new work when the shutdown channel flips to
/// `true`; job workers then wait (bounded) for in-flight jobs to finish.
#[allow(async_fn_in_trait)]
#[rustfmt::skip]
pub trait WorkerServiceTrait: Send + Sync {

    async fn run_job_workers(&self, shutdown: watch::Receiver<bool>);

    async fn run_sweeper(&self, interval: Duration, shutdown: watch::Receiver<bool>);

    async fn run_scheduler(&self, interval: Duration, shutdown: watch::Receiver<bool>);

}
