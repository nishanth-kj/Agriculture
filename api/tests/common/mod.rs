//! Shared helpers for database-backed integration tests.
//!
//! Each test gets its own throwaway database created from `TEST_DATABASE_URL` (a URL to
//! any database on a server where the user may `CREATE DATABASE`, e.g. the CI service
//! container or the local PostgreSQL). The database is dropped when the guard is dropped.
//! Without `TEST_DATABASE_URL` the tests print a notice and pass vacuously.

#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diesel::prelude::*;
use diesel::PgConnection;
use serde_json::{json, Value};

use agriculture_api::config::AppConfig;
use agriculture_api::exceptions::AiError;
use agriculture_api::services::ai_service::AiFuture;
use agriculture_api::services::AiServiceTrait;
use agriculture_api::utils::db::{create_pool, DbPool};
use agriculture_api::utils::run_migrations;

pub struct TestDb {
    admin_url: String,
    pub name: String,
    pub url: String,
    pub pool: DbPool,
}

impl TestDb {
    pub fn new() -> Option<Self> {
        let _ = dotenvy::dotenv();
        let admin_url = match std::env::var("TEST_DATABASE_URL") {
            Ok(u) if !u.trim().is_empty() => u,
            _ => {
                eprintln!("TEST_DATABASE_URL not set; skipping database test");
                return None;
            }
        };
        let name = format!(
            "agri_test_{}",
            &uuid::Uuid::new_v4().simple().to_string()[..12]
        );
        let mut admin = PgConnection::establish(&admin_url).expect("connect TEST_DATABASE_URL");
        diesel::sql_query(format!("CREATE DATABASE {name}"))
            .execute(&mut admin)
            .expect("create test database");
        let base = admin_url
            .rsplit_once('/')
            .map(|(b, _)| b.to_string())
            .expect("TEST_DATABASE_URL must end with /<database>");
        let url = format!("{base}/{name}");
        let pool = create_pool(&url, 16);
        run_migrations(&pool).expect("migrations apply on an empty database");
        Some(Self {
            admin_url,
            name,
            url,
            pool,
        })
    }

    pub fn conn(
        &self,
    ) -> diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<PgConnection>> {
        self.pool.get().expect("pooled connection")
    }

    pub fn config(&self) -> AppConfig {
        self.config_with(&[])
    }

    pub fn config_with(&self, overrides: &[(&str, &str)]) -> AppConfig {
        const TEST_JWT_SECRET: &str = "test-only-integration-jwt-secret-with-length";
        let mut vars: HashMap<&str, String> = HashMap::from([
            ("DATABASE_URL", self.url.clone()),
            ("JWT_SECRET", TEST_JWT_SECRET.to_string()),
            ("COOKIE_SECURE", "false".to_string()),
            ("LOGIN_RATE_PER_MINUTE", "1000".to_string()),
            ("AI_SYNC_TIMEOUT_MS", "2000".to_string()),
            ("LEASE_DURATION_SECONDS", "30".to_string()),
        ]);
        for (k, v) in overrides {
            vars.insert(*k, (*v).to_string());
        }
        let vars: HashMap<String, String> =
            vars.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        AppConfig::from_lookup(move |k| vars.get(k).cloned()).expect("test config")
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        if let Ok(mut admin) = PgConnection::establish(&self.admin_url) {
            let _ = diesel::sql_query(format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                self.name
            ))
            .execute(&mut admin);
        }
    }
}

/// Programmable stand-in for the Django service.
#[derive(Default)]
pub struct FakeAi {
    pub calls: AtomicUsize,
    /// endpoint -> scripted response (`Err` = failure). Missing endpoints succeed with `{}`.
    pub responses: Mutex<HashMap<String, Result<Value, AiError>>>,
    pub delay: Mutex<Option<Duration>>,
}

impl FakeAi {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn respond(&self, endpoint: &str, r: Result<Value, AiError>) {
        self.responses
            .lock()
            .unwrap()
            .insert(endpoint.to_string(), r);
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl AiServiceTrait for FakeAi {
    fn infer<'a>(
        &'a self,
        endpoint: &'a str,
        _input: &'a Value,
        _deadline: Duration,
    ) -> AiFuture<'a> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let delay = *self.delay.lock().unwrap();
            if let Some(d) = delay {
                tokio::time::sleep(d).await;
            }
            let scripted = self.responses.lock().unwrap().get(endpoint).cloned();
            match scripted {
                Some(Ok(result)) => {
                    Ok(json!({ "output": result, "model": { "name": "fake", "version": "1" } }))
                }
                Some(Err(e)) => Err(e),
                None => Ok(json!({ "output": {}, "model": { "name": "fake", "version": "1" } })),
            }
        })
    }
}

pub fn soil_input() -> Value {
    json!({"N":1.1,"P":2.2,"K":3.3,"pH":6.5,"EC":0.5,"OC":0.7,"S":10,"Zn":0.8,"Fe":1.5,"Cu":0.9,"Mn":0.6,"B":0.4})
}

/// Builds the full Actix app the same way `main` does, with an injectable AI client.
#[macro_export]
macro_rules! test_app {
    ($db:expr, $ai:expr) => {{
        $crate::test_app_with_cfg!($db, $ai, $db.config())
    }};
}

/// Builds the full Actix app using an explicit `AppConfig` (for rate-limit / metrics-token tests).
#[macro_export]
macro_rules! test_app_with_cfg {
    ($db:expr, $ai:expr, $cfg:expr) => {{
        use actix_web::middleware::from_fn;
        use actix_web::{web, App};
        use agriculture_api::controllers::metrics_controller::count_responses;
        use agriculture_api::controllers::{configure_app, AppStartTime};
        use agriculture_api::services::JobExecutorServiceImpl;
        use agriculture_api::services::*;
        use agriculture_api::utils::security::{build_cors, security_headers};
        use agriculture_api::utils::telemetry::log_requests;
        let cfg = $cfg;
        let pool = $db.pool.clone();
        let executor = std::sync::Arc::new(JobExecutorServiceImpl::new($ai.clone()));
        let origins = cfg.cors_allowed_origins.clone();
        actix_web::test::init_service(
            App::new()
                .app_data(web::Data::new(cfg.clone()))
                .app_data(web::Data::new(HealthServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(ReferenceServiceImpl::new()))
                .app_data(web::Data::new(AuthServiceImpl::new(pool.clone(), &cfg)))
                .app_data(web::Data::new(FarmServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(InventoryServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(InsightServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(JobServiceImpl::new(
                    pool.clone(),
                    executor,
                    &cfg,
                )))
                .app_data(web::Data::new(ScheduleServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(NotificationServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(AdminServiceImpl::new(
                    pool.clone(),
                    cfg.password_algorithm,
                )))
                .app_data(web::Data::new(AuditServiceImpl::new(pool.clone())))
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(AppStartTime(std::time::Instant::now())))
                .wrap(from_fn(count_responses))
                .wrap(from_fn(log_requests))
                .wrap(security_headers())
                .wrap(build_cors(&origins))
                .wrap(tracing_actix_web::TracingLogger::default())
                .configure(configure_app),
        )
        .await
    }};
}

/// Sends a JSON request and returns (status, body).
#[macro_export]
macro_rules! call {
    ($app:expr, $method:ident, $uri:expr, $token:expr, $body:expr) => {{
        let mut req = actix_web::test::TestRequest::$method().uri($uri);
        let token: Option<&str> = $token;
        if let Some(t) = token {
            req = req.insert_header(("Authorization", format!("Bearer {t}")));
        }
        let body: Option<serde_json::Value> = $body;
        if let Some(b) = body {
            req = req.set_json(b);
        }
        let resp = actix_web::test::call_service(&$app, req.to_request()).await;
        let status = resp.status().as_u16();
        let bytes = actix_web::test::read_body(resp).await;
        let json: serde_json::Value =
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        // Every JSON response is `{ status, data, error }`: return `data` on success and
        // `error` (`{ errorCode, errorMessage, field }`) on failure.
        let json = match (json.get("status"), json.get("data"), json.get("error")) {
            (Some(s), Some(d), Some(e)) if s == 1 => {
                assert!(e.is_null(), "success envelope with an error: {json}");
                d.clone()
            }
            (Some(s), Some(d), Some(e)) if s == 0 => {
                assert!(d.is_null(), "failure envelope with data: {json}");
                e.clone()
            }
            _ => json,
        };
        (status, json)
    }};
}
