//! Registry of job types and their input contracts. Inputs are validated (and normalized)
//! before a job is stored, so workers and the Django service only ever see well-formed
//! payloads.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;

use crate::constants::JobType;
use crate::exceptions::AppException;
use crate::models::SoilParameters;
use crate::utils::validate;

#[derive(Debug)]
pub struct JobTypeSpec {
    pub name: &'static str,
    pub description: &'static str,
    /// Path segment under `/internal/v1/infer/` on the Django service; `None` = runs in Rust.
    pub ai_endpoint: Option<&'static str>,
    /// May run inline for `POST /jobs?wait=true`.
    pub sync_allowed: bool,
    /// May be used by schedules.
    pub schedulable: bool,
    pub max_attempts: i32,
    pub priority: i32,
}

pub const JOB_TYPES: &[JobTypeSpec] = &[
    JobTypeSpec {
        name: JobType::SOIL_FERTILITY.value(),
        description: "Classify soil fertility from 12 soil parameters; stores a soil test",
        ai_endpoint: Some("soil-fertility"),
        sync_allowed: true,
        schedulable: false,
        max_attempts: 3,
        priority: 10,
    },
    JobTypeSpec {
        name: JobType::CROP_RECOMMENDATION.value(),
        description: "Recommend a crop and fertilizer from N, P, K and pH",
        ai_endpoint: Some("crop-recommendation"),
        sync_allowed: true,
        schedulable: false,
        max_attempts: 3,
        priority: 10,
    },
    JobTypeSpec {
        name: JobType::CROP_YIELD.value(),
        description: "LLM yield/profit/technique advice for a crop; stores a crop prediction",
        ai_endpoint: Some("crop-yield"),
        sync_allowed: true,
        schedulable: false,
        max_attempts: 3,
        priority: 5,
    },
    JobTypeSpec {
        name: JobType::PEST_DIAGNOSIS.value(),
        description: "LLM pest identification with prevention and treatment options",
        ai_endpoint: Some("pest-diagnosis"),
        sync_allowed: true,
        schedulable: false,
        max_attempts: 3,
        priority: 5,
    },
    JobTypeSpec {
        name: JobType::ASSISTANT_CHAT.value(),
        description: "Farm assistant chat reply",
        ai_endpoint: Some("assistant-chat"),
        sync_allowed: true,
        schedulable: false,
        max_attempts: 2,
        priority: 5,
    },
    JobTypeSpec {
        name: JobType::REMINDER.value(),
        description: "Send a notification to farm members (used by schedules)",
        ai_endpoint: None,
        sync_allowed: false,
        schedulable: true,
        max_attempts: 5,
        priority: 0,
    },
];

impl JobTypeSpec {
    /// `JobType` code stored in `jobs.job_type` / `schedules.job_type`.
    pub fn code(&self) -> i32 {
        JobType::from_value(self.name)
            .expect("JOB_TYPES names are JobType values")
            .code()
    }
}

pub fn spec(job_type: JobType) -> Option<&'static JobTypeSpec> {
    JOB_TYPES.iter().find(|s| s.name == job_type.value())
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
#[allow(non_snake_case)]
struct CropRecommendationInput {
    N: f64,
    P: f64,
    K: f64,
    ph: f64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CropYieldInput {
    pub crop: String,
    pub season: String,
    pub state: String,
    pub area_hectares: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_question: Option<String>,
    /// Soil test on the same farm whose values are sent to the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soil_test_id: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PestInput {
    message: String,
    crop_type: String,
    location: String,
    #[serde(default)]
    observed_symptoms: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    growth_stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weather: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ChatTurn {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ChatInput {
    message: String,
    #[serde(default)]
    history: Vec<ChatTurn>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReminderInput {
    title: String,
    #[serde(default)]
    body: String,
    /// `members` (default) or `managers` (owners + managers only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    audience: Option<String>,
}

fn parse<T: DeserializeOwned>(input: &Value) -> Result<T, AppException> {
    serde_json::from_value(input.clone())
        .map_err(|e| AppException::BadRequest(format!("invalid `input`: {e}")))
}

fn to_value<T: Serialize>(v: &T) -> Result<Value, AppException> {
    serde_json::to_value(v).map_err(|e| AppException::Internal(e.to_string()))
}

/// Validates `input` for `job_type` and returns the normalized payload to store.
pub fn validate_input(job_type: &str, input: &Value) -> Result<Value, AppException> {
    match JobType::from_value(job_type) {
        Some(JobType::SOIL_FERTILITY) => {
            let p: SoilParameters = parse(input)?;
            p.validate()?;
            to_value(&p)
        }
        Some(JobType::CROP_RECOMMENDATION) => {
            let p: CropRecommendationInput = parse(input)?;
            for (n, v) in [("N", p.N), ("P", p.P), ("K", p.K)] {
                validate::number(n, v, 0.0, 10_000.0)?;
            }
            validate::number("ph", p.ph, 0.0, 14.0)?;
            to_value(&p)
        }
        Some(JobType::CROP_YIELD) => {
            let mut p: CropYieldInput = parse(input)?;
            p.crop = validate::text("crop", &p.crop, 1, 60)?;
            p.season = validate::text("season", &p.season, 1, 40)?;
            p.state = validate::text("state", &p.state, 1, 60)?;
            validate::number("area_hectares", p.area_hectares, 0.0001, 1_000_000.0)?;
            p.custom_question =
                validate::optional_text("custom_question", p.custom_question.as_deref(), 500)?;
            to_value(&p)
        }
        Some(JobType::PEST_DIAGNOSIS) => {
            let mut p: PestInput = parse(input)?;
            p.message = validate::text("message", &p.message, 1, 2000)?;
            p.crop_type = validate::text("crop_type", &p.crop_type, 1, 60)?;
            p.location = validate::text("location", &p.location, 1, 120)?;
            if p.observed_symptoms.len() > 20 {
                return Err(AppException::BadRequest(
                    "`observed_symptoms` allows at most 20 entries".into(),
                ));
            }
            p.observed_symptoms = p
                .observed_symptoms
                .iter()
                .map(|s| validate::text("observed_symptoms[]", s, 1, 120))
                .collect::<Result<_, _>>()?;
            p.growth_stage =
                validate::optional_text("growth_stage", p.growth_stage.as_deref(), 60)?;
            p.weather = validate::optional_text("weather", p.weather.as_deref(), 120)?;
            to_value(&p)
        }
        Some(JobType::ASSISTANT_CHAT) => {
            let mut p: ChatInput = parse(input)?;
            p.message = validate::text("message", &p.message, 1, 2000)?;
            if p.history.len() > 20 {
                return Err(AppException::BadRequest(
                    "`history` allows at most 20 turns".into(),
                ));
            }
            for t in &mut p.history {
                if t.role != "user" && t.role != "assistant" {
                    return Err(AppException::BadRequest(
                        "`history[].role` must be `user` or `assistant`".into(),
                    ));
                }
                t.content = validate::text("history[].content", &t.content, 1, 4000)?;
            }
            to_value(&p)
        }
        Some(JobType::REMINDER) => {
            let mut p: ReminderInput = parse(input)?;
            p.title = validate::text("title", &p.title, 1, 120)?;
            p.body = p.body.trim().chars().take(1000).collect();
            match p.audience.as_deref() {
                None | Some("members") | Some("managers") => {}
                Some(_) => {
                    return Err(AppException::BadRequest(
                        "`audience` must be `members` or `managers`".into(),
                    ))
                }
            }
            to_value(&p)
        }
        None => Err(AppException::BadRequest(format!(
            "unknown job type `{job_type}`"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_type_has_a_validator() {
        for s in JOB_TYPES {
            let err = validate_input(s.name, &json!({ "__bogus": 1 })).unwrap_err();
            assert!(
                matches!(err, AppException::BadRequest(ref m) if m.contains("invalid `input`")),
                "{}: {err:?}",
                s.name
            );
        }
        assert!(validate_input("nope", &json!({})).is_err());
    }

    #[test]
    fn soil_input_normalizes() {
        let v = validate_input(
            JobType::SOIL_FERTILITY.value(),
            &json!({"N":1,"P":2,"K":3,"pH":6.5,"EC":0.5,"OC":0.7,"S":10,"Zn":0.8,"Fe":1.5,"Cu":0.9,"Mn":0.6,"B":0.4}),
        )
        .unwrap();
        assert_eq!(v["pH"], 6.5);
        assert!(validate_input(JobType::SOIL_FERTILITY.value(), &json!({"N":1})).is_err());
    }

    #[test]
    fn crop_yield_trims_and_bounds() {
        let v = validate_input(
            JobType::CROP_YIELD.value(),
            &json!({"crop":" Rice ","season":"Kharif","state":"Karnataka","area_hectares":2.0}),
        )
        .unwrap();
        assert_eq!(v["crop"], "Rice");
        assert!(v.get("soil_test_id").is_none());
        assert!(validate_input(
            JobType::CROP_YIELD.value(),
            &json!({"crop":"Rice","season":"K","state":"KA","area_hectares":0})
        )
        .is_err());
    }

    #[test]
    fn reminder_audience_is_checked() {
        assert!(validate_input(JobType::REMINDER.value(), &json!({"title":"Irrigate"})).is_ok());
        assert!(validate_input(
            JobType::REMINDER.value(),
            &json!({"title":"x","audience":"everyone"})
        )
        .is_err());
    }
}
