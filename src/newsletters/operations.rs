use serde::Serialize;
use std::future::Future;

#[derive(Serialize)]
pub struct DeliveryHealth {
    pub pending: i64,
    pub sending: i64,
    pub stale_sending: i64,
    pub uncertain: i64,
    pub ambiguous: i64,
    pub failed: i64,
    pub suppressed: i64,
    pub oldest_uncertain_claimed_at: Option<i64>,
    pub last_started_at: Option<i64>,
    pub last_succeeded_at: Option<i64>,
    pub last_failed_at: Option<i64>,
}

pub trait OperationsReader: Send + Sync {
    type Error;
    fn delivery_health(&self, now: i64) -> impl Future<Output = Result<DeliveryHealth, Self::Error>> + Send;
}

pub trait DispatchMonitor: Send + Sync {
    fn started(&self, at: i64) -> impl Future<Output = ()> + Send;
    fn finished(&self, at: i64, succeeded: bool) -> impl Future<Output = ()> + Send;
}

pub async fn monitor_dispatch<M, F, T, E>(monitor: &M, run: F, clock: impl Fn() -> i64) -> Result<T, E>
where
    M: DispatchMonitor,
    F: Future<Output = Result<T, E>>,
{
    monitor.started(clock()).await;
    let result = run.await;
    monitor.finished(clock(), result.is_ok()).await;
    result
}
