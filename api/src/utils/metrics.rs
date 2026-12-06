//! Minimal Prometheus metrics (#44) without an extra dependency: process-local counters
//! plus queue gauges read from PostgreSQL at scrape time, so the API's `/metrics`
//! reflects work done by every `worker-service` replica.

use crate::constants::{JobStatus, JobType};
use std::fmt::Write;
use std::sync::atomic::{AtomicU64, Ordering};

use diesel::prelude::*;
use diesel::PgConnection;

use crate::exceptions::AppException;
use crate::models::database::jobs;

pub static HTTP_2XX: AtomicU64 = AtomicU64::new(0);
pub static HTTP_3XX: AtomicU64 = AtomicU64::new(0);
pub static HTTP_4XX: AtomicU64 = AtomicU64::new(0);
pub static HTTP_5XX: AtomicU64 = AtomicU64::new(0);
pub static JOBS_COMPLETED: AtomicU64 = AtomicU64::new(0);
pub static JOBS_FAILED: AtomicU64 = AtomicU64::new(0);
pub static SYNC_FALLBACKS: AtomicU64 = AtomicU64::new(0);
pub static LOGIN_RATE_LIMITED: AtomicU64 = AtomicU64::new(0);

/// Upper bounds (seconds) of the latency histogram buckets.
pub const LATENCY_BUCKETS: [f64; 12] = [
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0,
];

/// Prometheus histogram with fixed buckets, lock-free.
pub struct Histogram {
    buckets: [AtomicU64; LATENCY_BUCKETS.len()],
    sum_micros: AtomicU64,
    count: AtomicU64,
}

impl Histogram {
    pub const fn new() -> Self {
        Self {
            buckets: [const { AtomicU64::new(0) }; LATENCY_BUCKETS.len()],
            sum_micros: AtomicU64::new(0),
            count: AtomicU64::new(0),
        }
    }

    pub fn observe(&self, seconds: f64) {
        if let Some(i) = LATENCY_BUCKETS.iter().position(|b| seconds <= *b) {
            self.buckets[i].fetch_add(1, Ordering::Relaxed);
        }
        self.sum_micros
            .fetch_add((seconds.max(0.0) * 1e6) as u64, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
    }

    fn render(&self, out: &mut String, name: &str, help: &str) {
        let _ = writeln!(out, "# HELP {name} {help}");
        let _ = writeln!(out, "# TYPE {name} histogram");
        let mut cumulative = 0;
        for (bound, bucket) in LATENCY_BUCKETS.iter().zip(&self.buckets) {
            cumulative += bucket.load(Ordering::Relaxed);
            let _ = writeln!(out, "{name}_bucket{{le=\"{bound}\"}} {cumulative}");
        }
        let count = self.count.load(Ordering::Relaxed);
        let _ = writeln!(out, "{name}_bucket{{le=\"+Inf\"}} {count}");
        let sum = self.sum_micros.load(Ordering::Relaxed) as f64 / 1e6;
        let _ = writeln!(out, "{name}_sum {sum}");
        let _ = writeln!(out, "{name}_count {count}");
    }
}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

/// Time from request received to response ready, for every HTTP request.
pub static HTTP_DURATION: Histogram = Histogram::new();
/// Duration of calls to the internal AI service (successful or not).
pub static AI_DURATION: Histogram = Histogram::new();

pub fn inc(counter: &AtomicU64) {
    counter.fetch_add(1, Ordering::Relaxed);
}

pub fn record_status(status: u16) {
    let c = match status {
        200..=299 => &HTTP_2XX,
        300..=399 => &HTTP_3XX,
        400..=499 => &HTTP_4XX,
        _ => &HTTP_5XX,
    };
    inc(c);
}

pub struct QueueSnapshot {
    pub by_status: Vec<(String, String, i64)>,
    pub oldest_pending_seconds: f64,
}

pub fn queue_snapshot(conn: &mut PgConnection) -> Result<QueueSnapshot, AppException> {
    // Prometheus labels use the readable values.
    let by_status: Vec<(String, String, i64)> = jobs::table
        .group_by((jobs::job_type, jobs::job_status))
        .select((jobs::job_type, jobs::job_status, diesel::dsl::count_star()))
        .load::<(i32, i32, i64)>(conn)?
        .into_iter()
        .map(|(t, s, n)| {
            (
                JobType::from_i32(t).value().to_string(),
                JobStatus::from_i32(s).value().to_string(),
                n,
            )
        })
        .collect();
    #[derive(QueryableByName)]
    struct Age {
        #[diesel(sql_type = diesel::sql_types::Double)]
        age: f64,
    }
    let age: Age = diesel::sql_query(
        "SELECT coalesce(extract(epoch FROM now() - min(run_at)), 0)::float8 AS age
         FROM jobs WHERE job_status = $1 AND run_at <= now()",
    )
    .bind::<diesel::sql_types::Integer, _>(JobStatus::PENDING.code())
    .get_result(conn)?;
    Ok(QueueSnapshot {
        by_status,
        oldest_pending_seconds: age.age.max(0.0),
    })
}

pub fn render(snapshot: Option<&QueueSnapshot>) -> String {
    let mut out = String::new();
    let load = |c: &AtomicU64| c.load(Ordering::Relaxed);
    let _ = writeln!(
        out,
        "# HELP agri_http_responses_total HTTP responses by status class."
    );
    let _ = writeln!(out, "# TYPE agri_http_responses_total counter");
    for (class, c) in [
        ("2xx", &HTTP_2XX),
        ("3xx", &HTTP_3XX),
        ("4xx", &HTTP_4XX),
        ("5xx", &HTTP_5XX),
    ] {
        let _ = writeln!(
            out,
            "agri_http_responses_total{{class=\"{class}\"}} {}",
            load(c)
        );
    }
    for (name, help, c) in [
        (
            "agri_inline_jobs_completed_total",
            "Jobs completed inline by this API instance.",
            &JOBS_COMPLETED,
        ),
        (
            "agri_inline_jobs_failed_total",
            "Jobs failed inline by this API instance.",
            &JOBS_FAILED,
        ),
        (
            "agri_sync_fallbacks_total",
            "?wait=true requests that fell back to async (202).",
            &SYNC_FALLBACKS,
        ),
        (
            "agri_login_rate_limited_total",
            "Login/register attempts rejected by the rate limiter.",
            &LOGIN_RATE_LIMITED,
        ),
    ] {
        let _ = writeln!(out, "# HELP {name} {help}");
        let _ = writeln!(out, "# TYPE {name} counter");
        let _ = writeln!(out, "{name} {}", load(c));
    }
    HTTP_DURATION.render(
        &mut out,
        "agri_http_request_duration_seconds",
        "HTTP request latency.",
    );
    AI_DURATION.render(
        &mut out,
        "agri_ai_request_duration_seconds",
        "Latency of calls to the internal AI service.",
    );
    if let Some(s) = snapshot {
        let _ = writeln!(
            out,
            "# HELP agri_jobs Jobs in the queue table by type and status."
        );
        let _ = writeln!(out, "# TYPE agri_jobs gauge");
        for (t, st, n) in &s.by_status {
            let _ = writeln!(out, "agri_jobs{{job_type=\"{t}\",status=\"{st}\"}} {n}");
        }
        let _ = writeln!(
            out,
            "# HELP agri_jobs_oldest_pending_seconds Age of the oldest due PENDING job."
        );
        let _ = writeln!(out, "# TYPE agri_jobs_oldest_pending_seconds gauge");
        let _ = writeln!(
            out,
            "agri_jobs_oldest_pending_seconds {}",
            s.oldest_pending_seconds
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_prometheus_text() {
        record_status(201);
        let text = render(Some(&QueueSnapshot {
            by_status: vec![("soil_fertility".into(), "PENDING".into(), 3)],
            oldest_pending_seconds: 1.5,
        }));
        assert!(text.contains("agri_http_responses_total{class=\"2xx\"}"));
        assert!(text.contains("agri_jobs{job_type=\"soil_fertility\",status=\"PENDING\"} 3"));
        assert!(text.contains("agri_jobs_oldest_pending_seconds 1.5"));
    }

    #[test]
    fn histogram_buckets_are_cumulative() {
        let h = Histogram::new();
        h.observe(0.003);
        h.observe(0.2);
        h.observe(60.0);
        let mut out = String::new();
        h.render(&mut out, "t", "test");
        assert!(out.contains("t_bucket{le=\"0.005\"} 1"), "{out}");
        assert!(out.contains("t_bucket{le=\"0.25\"} 2"), "{out}");
        assert!(out.contains("t_bucket{le=\"30\"} 2"), "{out}");
        assert!(out.contains("t_bucket{le=\"+Inf\"} 3"), "{out}");
        assert!(out.contains("t_count 3"), "{out}");
    }
}
