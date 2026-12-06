//! Executes a claimed job and finalizes it. Shared by `worker-service` and the inline
//! `?wait=true` path so both produce identical results.

use crate::services::job_executor_service::JobExecutorServiceTrait;
use std::sync::Arc;
use std::time::Duration;

use diesel::prelude::*;
use diesel::PgConnection;
use serde_json::{json, Value};

use crate::constants::Status;
use crate::constants::{FarmRole, JobType};
use crate::exceptions::AiError;
use crate::exceptions::AppException;
use crate::models::database::{crop_prediction, farm_memberships, notifications, soil_data};
use crate::models::database::{CropPrediction, Job, Notification, SoilData};
use crate::models::SoilParameters;
use crate::services::ai_service::AiServiceTrait;
use crate::utils::job_queue as queue;
use crate::utils::job_types::{self, CropYieldInput};

pub struct JobExecutorServiceImpl {
    ai: Arc<dyn AiServiceTrait>,
}

impl JobExecutorServiceImpl {
    pub fn new(ai: Arc<dyn AiServiceTrait>) -> Self {
        Self { ai }
    }
}

impl JobExecutorServiceTrait for JobExecutorServiceImpl {
    /// Runs the job's work (an AI call, or nothing for Rust-local types). Side effects on
    /// the database happen later in [`finalize_success`], inside the fenced transaction.
    async fn execute(&self, job: &Job, deadline: Duration) -> Result<Value, AiError> {
        let spec = JobType::from_code(job.job_type)
            .and_then(job_types::spec)
            .ok_or_else(|| AiError::Permanent(format!("unknown job type `{}`", job.job_type)))?;
        match spec.ai_endpoint {
            Some(endpoint) => self.ai.infer(endpoint, &job.input, deadline).await,
            None => Ok(json!({})),
        }
    }
}

/// Completes the job and applies its side effects atomically. Returns `None` if this
/// worker no longer owns the job (its lease expired), in which case nothing is written.
pub fn finalize_success(
    conn: &mut PgConnection,
    job_id: uuid::Uuid,
    worker_id: &str,
    output: Value,
) -> Result<Option<Job>, AppException> {
    conn.transaction(|conn| {
        let Some(job) = queue::lock_owned(conn, job_id, worker_id)? else {
            return Ok(None);
        };
        let result = apply_side_effects(conn, &job, output)?;
        queue::mark_completed(conn, job_id, worker_id, result)
    })
}

pub fn finalize_failure(
    conn: &mut PgConnection,
    job_id: uuid::Uuid,
    worker_id: &str,
    error: &AiError,
) -> Result<Option<Job>, AppException> {
    conn.transaction(|conn| {
        let Some(job) = queue::lock_owned(conn, job_id, worker_id)? else {
            return Ok(None);
        };
        let (msg, retryable) = match error {
            AiError::Retryable(m) => (m.as_str(), true),
            AiError::Permanent(m) => (m.as_str(), false),
        };
        queue::mark_failed(conn, &job, worker_id, msg, retryable)
    })
}

/// Per-type persistence of results. Returns the JSON stored in `jobs.result`.
fn apply_side_effects(
    conn: &mut PgConnection,
    job: &Job,
    output: Value,
) -> Result<Value, AppException> {
    let user_id = job.created_by;
    match JobType::from_code(job.job_type) {
        Some(JobType::SOIL_FERTILITY) => {
            let params: SoilParameters = serde_json::from_value(job.input.clone())
                .map_err(|e| AppException::Internal(format!("stored soil input: {e}")))?;
            let fertility_class = output["output"]["fertility_class"]
                .as_str()
                .unwrap_or("Unknown")
                .to_string();
            let confidence = output["output"]["confidence"].as_f64().unwrap_or(0.0);
            let Some(user_id) = user_id else {
                return Ok(output);
            };
            let id: i32 = diesel::insert_into(soil_data::table)
                .values(SoilData {
                    user_id,
                    n: params.N,
                    p: params.P,
                    k: params.K,
                    ph: params.pH,
                    ec: params.EC,
                    oc: params.OC,
                    s: params.S,
                    zn: params.Zn,
                    fe: params.Fe,
                    cu: params.Cu,
                    mn: params.Mn,
                    b: params.B,
                    fertility_class,
                    confidence,
                    created_by: Some(user_id),
                    farm_id: job.farm_id,
                    ..Default::default()
                })
                .returning(soil_data::soil_data_id)
                .get_result(conn)?;
            Ok(with_field(output, "soil_test_id", json!(id)))
        }
        Some(JobType::CROP_YIELD) => {
            let input: CropYieldInput = serde_json::from_value(strip_soil(&job.input))
                .map_err(|e| AppException::Internal(format!("stored crop_yield input: {e}")))?;
            let text = output["output"]["response"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let parsed = parse_yield_response(&text);
            let Some(user_id) = user_id else {
                return Ok(output);
            };
            let id: i32 = diesel::insert_into(crop_prediction::table)
                .values(CropPrediction {
                    user_id,
                    soil_data_id: input.soil_test_id,
                    crop: input.crop,
                    state: input.state,
                    season: input.season,
                    area_hectares: input.area_hectares,
                    custom_question: input.custom_question,
                    prediction: Some(text.clone()),
                    yield_per_hectare: parsed.yield_per_hectare.clone(),
                    total_yield: parsed.total_yield.clone(),
                    profitability: parsed.profitability.clone(),
                    techniques: parsed.techniques.clone(),
                    raw_ai_response: Some(text),
                    farm_id: job.farm_id,
                    ..Default::default()
                })
                .returning(crop_prediction::crop_prediction_id)
                .get_result(conn)?;
            let out = with_field(output, "crop_prediction_id", json!(id));
            Ok(with_field(
                out,
                "parsed",
                json!({
                    "yield_per_hectare": parsed.yield_per_hectare,
                    "total_yield": parsed.total_yield,
                    "profitability": parsed.profitability,
                    "techniques": parsed.techniques,
                }),
            ))
        }
        Some(JobType::REMINDER) => {
            let Some(farm_id) = job.farm_id else {
                return Ok(json!({ "notified": 0 }));
            };
            let managers_only = job.input["audience"].as_str() == Some("managers");
            let mut q = farm_memberships::table
                .filter(farm_memberships::farm_id.eq(farm_id))
                .filter(farm_memberships::status.eq(Status::ACTIVE.code()))
                .into_boxed();
            if managers_only {
                q = q.filter(
                    farm_memberships::farm_role
                        .eq_any([FarmRole::FARM_OWNER.code(), FarmRole::FARM_MANAGER.code()]),
                );
            }
            let recipients: Vec<i32> = q.select(farm_memberships::user_id).load(conn)?;
            let title = job.input["title"]
                .as_str()
                .unwrap_or("Reminder")
                .to_string();
            let body = job.input["body"].as_str().unwrap_or_default().to_string();
            let rows: Vec<Notification> = recipients
                .iter()
                .map(|&u| Notification {
                    user_id: u,
                    farm_id: Some(farm_id),
                    title: title.clone(),
                    body: body.clone(),
                    job_id: Some(job.jobs_id),
                    ..Default::default()
                })
                .collect();
            let n = diesel::insert_into(notifications::table)
                .values(&rows)
                .execute(conn)?;
            Ok(json!({ "notified": n }))
        }
        _ => Ok(output),
    }
}

fn with_field(mut v: Value, key: &str, value: Value) -> Value {
    if let Value::Object(map) = &mut v {
        map.insert(key.to_string(), value);
    }
    v
}

/// `soil_health` is attached server-side at enqueue time; drop it before deserializing
/// into the strict client input type.
fn strip_soil(input: &Value) -> Value {
    let mut v = input.clone();
    if let Value::Object(map) = &mut v {
        map.remove("soil_health");
    }
    v
}

#[derive(Debug, Default, PartialEq)]
pub struct ParsedYield {
    pub yield_per_hectare: Option<String>,
    pub total_yield: Option<String>,
    pub profitability: Option<String>,
    pub techniques: Option<String>,
}

/// Parses the numbered format the crop-yield prompt asks for:
/// `1. Yield/ha: ...`, `2. Total Yield: ...`, `3. Profitability: ...`, `4. Techniques: ...`.
pub fn parse_yield_response(text: &str) -> ParsedYield {
    let mut out = ParsedYield::default();
    for line in text.lines() {
        let line = line
            .trim()
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '*' || c == '-')
            .trim();
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches('*').trim();
        if value.is_empty() {
            continue;
        }
        let key = key.trim().trim_matches('*').to_ascii_lowercase();
        let slot = if key.starts_with("yield/ha") || key.starts_with("yield per") {
            &mut out.yield_per_hectare
        } else if key.starts_with("total yield") {
            &mut out.total_yield
        } else if key.starts_with("profitability") {
            &mut out.profitability
        } else if key.starts_with("techniques") {
            &mut out.techniques
        } else {
            continue;
        };
        if slot.is_none() {
            *slot = Some(value.chars().take(1000).collect());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numbered_yield_answer() {
        let text = "1. Yield/ha: 4.5 t\n2. Total Yield: 9 t\n3. **Profitability:** Good margin\n4. Techniques: SRI, drip";
        let p = parse_yield_response(text);
        assert_eq!(p.yield_per_hectare.as_deref(), Some("4.5 t"));
        assert_eq!(p.total_yield.as_deref(), Some("9 t"));
        assert_eq!(p.profitability.as_deref(), Some("Good margin"));
        assert_eq!(p.techniques.as_deref(), Some("SRI, drip"));
    }

    #[test]
    fn free_text_yields_nothing() {
        assert_eq!(
            parse_yield_response("I am not sure."),
            ParsedYield::default()
        );
    }
}
