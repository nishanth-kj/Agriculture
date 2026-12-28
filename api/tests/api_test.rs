//! End-to-end HTTP tests against a real PostgreSQL: auth, farm isolation, RBAC,
//! inventory, jobs (inline + async + idempotency), schedules, admin.

mod common;

use diesel::prelude::*;
use serde_json::json;

use agriculture_api::constants::{FarmRole, GlobalRole, JobStatus, JobType};
use agriculture_api::exceptions::AiError;
use agriculture_api::models::database::{audit_logs, user};
use common::{soil_input, FakeAi, TestDb};

macro_rules! register {
    ($app:expr, $username:expr) => {{
        let username: &str = $username;
    let (s, b) = call!(
        $app,
        post,
        "/api/v1/auth/register",
        None,
        Some(json!({ "name": username, "username": username, "password": "correct-horse-1" }))
    );
    assert_eq!(s, 201, "{b}");
    let token = b["token"].as_str().unwrap().to_string();
    let user_id = b["user"]["id"].as_i64().unwrap() as i32;
    let farm_id = b["user"]["farms"][0]["farm_id"].as_i64().unwrap() as i32;
        (token, user_id, farm_id)
    }};
}

#[actix_rt::test]
async fn auth_lifecycle() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);

    let (token, _, farm_id) = register!(app, "asha");

    // Duplicate username -> 409
    let (s, _) = call!(
        app,
        post,
        "/api/v1/auth/register",
        None,
        Some(json!({ "name": "x", "username": "asha", "password": "correct-horse-1" }))
    );
    assert_eq!(s, 409);

    // Me
    let (s, me) = call!(app, get, "/api/v1/me", Some(&token), None);
    assert_eq!(s, 200);
    assert_eq!(me["role"], GlobalRole::FARMER.code());
    assert_eq!(me["farms"][0]["farm_id"], farm_id);
    assert_eq!(me["farms"][0]["role"], FarmRole::FARM_OWNER.code());

    // Wrong password -> 401 INVALID_CREDENTIALS; unknown user -> same response
    let (s, b) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "asha", "password": "nope-nope-nope" }))
    );
    assert_eq!(s, 401);
    assert_eq!(b["errorCode"], "INVALID_CREDENTIALS");
    let (s2, b2) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "ghost", "password": "nope-nope-nope" }))
    );
    assert_eq!((s2, &b2), (401, &b));

    // Legacy alias field `email` works for login
    let (s, login) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "email": "asha", "password": "correct-horse-1" }))
    );
    assert_eq!(s, 200);
    let token2 = login["token"].as_str().unwrap().to_string();

    // Logout revokes every token issued so far
    let (s, _) = call!(app, post, "/api/v1/auth/logout", Some(&token2), None);
    assert_eq!(s, 200);
    let (s, _) = call!(app, get, "/api/v1/me", Some(&token), None);
    assert_eq!(s, 401);
    let (s, _) = call!(app, get, "/api/v1/me", Some("garbage"), None);
    assert_eq!(s, 401);
    let (s, _) = call!(app, get, "/api/v1/me", None, None);
    assert_eq!(s, 401);

    // Audit trail recorded
    let mut conn = db.conn();
    let actions: Vec<String> = audit_logs::table
        .select(audit_logs::action)
        .order(audit_logs::audit_logs_id)
        .load(&mut conn)
        .unwrap();
    for expected in [
        "auth.register",
        "auth.login_failed",
        "auth.login",
        "auth.logout",
    ] {
        assert!(
            actions.iter().any(|a| a == expected),
            "missing {expected} in {actions:?}"
        );
    }
}

#[actix_rt::test]
async fn legacy_bcrypt_password_is_accepted_and_upgraded() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);
    {
        let mut conn = db.conn();
        let hash = bcrypt::hash("AdminAdmin", 4).unwrap();
        diesel::sql_query(format!(
            "INSERT INTO \"user\"(username,email,name,password) VALUES ('legacy','legacy@example.com','Legacy','{hash}')"
        ))
        .execute(&mut conn)
        .unwrap();
    }
    let (s, b) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "legacy@example.com", "password": "AdminAdmin" }))
    );
    assert_eq!(s, 200, "{b}");
    let stored: String = user::table
        .filter(user::username.eq("legacy"))
        .select(user::password)
        .first(&mut db.conn())
        .unwrap();
    assert!(stored.starts_with("$argon2id$"), "hash upgraded");
    let (s, _) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "legacy", "password": "AdminAdmin" }))
    );
    assert_eq!(s, 200, "upgraded hash still verifies");
}

#[actix_rt::test]
async fn farm_isolation_and_role_matrix() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);

    let (owner, _, farm_a) = register!(app, "owner_a");
    let (other, _, farm_b) = register!(app, "owner_b");
    let (worker, _, _) = register!(app, "field_w");

    // Owner creates inventory on farm A.
    let (s, item) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&owner),
        Some(
            json!({ "name": "Urea", "quantity": 10, "location": "Shed", "cost": 19.5, "selling_price": 29.5 })
        )
    );
    assert_eq!(s, 201, "{item}");
    assert_eq!(item["cost"], "19.50");
    let item_id = item["id"].as_i64().unwrap();

    // Another farm's owner cannot see farm A (404, not 403: no existence leak) ...
    let (s, _) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}"),
        Some(&other),
        None
    );
    assert_eq!(s, 404);
    let (s, _) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&other),
        None
    );
    assert_eq!(s, 404);
    // ... nor reach farm A's item through their own farm.
    let (s, _) = call!(
        app,
        patch,
        &format!("/api/v1/farms/{farm_b}/inventory/{item_id}"),
        Some(&other),
        Some(json!({ "quantity": 0 }))
    );
    assert_eq!(s, 404);
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/farms/{farm_b}/inventory/{item_id}"),
        Some(&other),
        None
    );
    assert_eq!(s, 404);

    // Owner adds the worker as field_worker: can view, cannot write.
    let (s, m) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/members"),
        Some(&owner),
        Some(json!({ "identifier": "field_w", "role": FarmRole::FIELD_WORKER.code() }))
    );
    assert_eq!(s, 200, "{m}");
    let (s, list) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&worker),
        None
    );
    assert_eq!(s, 200);
    assert_eq!(list["total"], 1);
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&worker),
        Some(json!({ "name": "x", "quantity": 1, "location": "y", "cost": 1, "selling_price": 1 }))
    );
    assert_eq!(s, 403);
    let (s, _) = call!(
        app,
        post,
        "/api/v1/jobs",
        Some(&worker),
        Some(
            json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm_a, "input": soil_input() })
        )
    );
    assert_eq!(s, 403);
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/members"),
        Some(&worker),
        Some(json!({ "identifier": "owner_b", "role": FarmRole::AGRONOMIST.code() }))
    );
    assert_eq!(s, 403);

    // Last owner cannot leave.
    let me: i64 = {
        let (_, me) = call!(app, get, "/api/v1/me", Some(&owner), None);
        me["id"].as_i64().unwrap()
    };
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/farms/{farm_a}/members/{me}"),
        Some(&owner),
        None
    );
    assert_eq!(s, 409);

    // Update + search + dashboard
    let (s, upd) = call!(
        app,
        patch,
        &format!("/api/v1/farms/{farm_a}/inventory/{item_id}"),
        Some(&owner),
        Some(json!({ "quantity": 4 }))
    );
    assert_eq!(s, 200);
    assert_eq!(upd["quantity"], 4);
    let (_, found) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}/inventory?search=ure"),
        Some(&owner),
        None
    );
    assert_eq!(found["total"], 1);
    let (_, none) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}/inventory?search=%25"),
        Some(&owner),
        None
    );
    assert_eq!(none["total"], 0, "LIKE wildcards are escaped");
    let (s, dash) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}/dashboard"),
        Some(&owner),
        None
    );
    assert_eq!(s, 200);
    assert_eq!(dash["inventory_revenue"], "118.00");
    assert_eq!(dash["inventory_profit"], "40.00");
    assert_eq!(dash["members"], 2);

    // Validation errors are 400 VALIDATION_ERROR with the actual message in `field`.
    let (s, b) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&owner),
        Some(json!({ "name": "", "quantity": 1, "location": "y", "cost": 1, "selling_price": 1 }))
    );
    assert_eq!(s, 400);
    assert_eq!(b["errorCode"], "VALIDATION_ERROR");
    assert!(b["field"]["detail"].as_str().unwrap().contains("name"));

    // Delete
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/farms/{farm_a}/inventory/{item_id}"),
        Some(&owner),
        None
    );
    assert_eq!(s, 200);
}

#[actix_rt::test]
async fn jobs_inline_async_idempotent_and_failures() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    ai.respond(
        "soil-fertility",
        Ok(json!({ "fertility_class": "Fertile", "confidence": 0.91 })),
    );
    let app = test_app!(db, ai);
    let (token, _, farm) = register!(app, "jobber");

    // Inline: 200 COMPLETED and the soil test is stored on the farm.
    let (s, job) = call!(
        app,
        post,
        "/api/v1/jobs?wait=true",
        Some(&token),
        Some(
            json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm, "input": soil_input() })
        )
    );
    assert_eq!(s, 200, "{job}");
    assert_eq!(job["status"], JobStatus::COMPLETED.code());
    assert_eq!(job["result"]["output"]["fertility_class"], "Fertile");
    let soil_id = job["result"]["soil_test_id"].as_i64().unwrap();
    let (s, tests) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm}/soil-tests"),
        Some(&token),
        None
    );
    assert_eq!(s, 200);
    assert_eq!(tests["items"][0]["id"], soil_id);
    assert_eq!(tests["items"][0]["parameters"]["pH"], 6.5);

    // Async: 202 PENDING, nothing executed yet.
    let calls_before = ai.calls();
    let (s, pending) = call!(
        app,
        post,
        "/api/v1/jobs",
        Some(&token),
        Some(
            json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm, "input": soil_input() })
        )
    );
    assert_eq!(s, 202);
    assert_eq!(pending["status"], JobStatus::PENDING.code());
    assert_eq!(ai.calls(), calls_before);

    // Get / list / cancel
    let id = pending["id"].as_str().unwrap().to_string();
    let (s, got) = call!(app, get, &format!("/api/v1/jobs/{id}"), Some(&token), None);
    assert_eq!(
        (s, got["status"].as_i64()),
        (200, Some(i64::from(JobStatus::PENDING.code())))
    );
    let (_, list) = call!(
        app,
        get,
        &format!("/api/v1/jobs?farm_id={farm}&status=PENDING"),
        Some(&token),
        None
    );
    assert_eq!(list["total"], 1);
    let (s, c) = call!(
        app,
        post,
        &format!("/api/v1/jobs/{id}/cancel"),
        Some(&token),
        None
    );
    assert_eq!(
        (s, c["status"].as_i64()),
        (200, Some(i64::from(JobStatus::CANCELLED.code())))
    );
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/jobs/{id}/cancel"),
        Some(&token),
        None
    );
    assert_eq!(s, 409);

    // Idempotency-Key: same request -> same job; different input -> 409.
    let req = || {
        actix_web::test::TestRequest::post()
            .uri("/api/v1/jobs")
            .insert_header(("Authorization", format!("Bearer {token}")))
            .insert_header(("Idempotency-Key", "abc-123"))
    };
    let r1: serde_json::Value = actix_web::test::call_and_read_body_json(&app,
        req().set_json(json!({ "job_type": JobType::CROP_RECOMMENDATION.code(), "farm_id": farm, "input": {"N":1,"P":2,"K":3,"ph":6.5} })).to_request()).await;
    let r2: serde_json::Value = actix_web::test::call_and_read_body_json(&app,
        req().set_json(json!({ "job_type": JobType::CROP_RECOMMENDATION.code(), "farm_id": farm, "input": {"N":1,"P":2,"K":3,"ph":6.5} })).to_request()).await;
    assert_eq!(r1["id"], r2["id"]);
    let resp = actix_web::test::call_service(&app,
        req().set_json(json!({ "job_type": JobType::CROP_RECOMMENDATION.code(), "farm_id": farm, "input": {"N":9,"P":2,"K":3,"ph":6.5} })).to_request()).await;
    assert_eq!(resp.status().as_u16(), 409);

    // Permanent AI error -> FAILED immediately (200, terminal).
    ai.respond(
        "pest-diagnosis",
        Err(AiError::Permanent("bad input".into())),
    );
    let (s, failed) = call!(
        app,
        post,
        "/api/v1/jobs?wait=true",
        Some(&token),
        Some(
            json!({ "job_type": JobType::PEST_DIAGNOSIS.code(), "farm_id": farm, "input": { "message": "holes in leaves", "crop_type": "rice", "location": "Mandya" } })
        )
    );
    assert_eq!(
        (s, failed["status"].as_i64()),
        (200, Some(i64::from(JobStatus::FAILED.code()))),
        "{failed}"
    );

    // Retryable AI error inline -> falls back to async: 202 PENDING, job kept.
    ai.respond(
        "assistant-chat",
        Err(AiError::Retryable("upstream 503".into())),
    );
    let (s, fallback) = call!(
        app,
        post,
        "/api/v1/jobs?wait=true",
        Some(&token),
        Some(
            json!({ "job_type": JobType::ASSISTANT_CHAT.code(), "farm_id": farm, "input": { "message": "When to sow ragi?" } })
        )
    );
    assert_eq!(
        (s, fallback["status"].as_i64()),
        (202, Some(i64::from(JobStatus::PENDING.code()))),
        "{fallback}"
    );

    // Unknown type / invalid input -> 400.
    let (s, _) = call!(
        app,
        post,
        "/api/v1/jobs",
        Some(&token),
        Some(json!({ "job_type": "mine_bitcoin", "farm_id": farm, "input": {} }))
    );
    assert_eq!(s, 400);
    let (s, _) = call!(
        app,
        post,
        "/api/v1/jobs",
        Some(&token),
        Some(
            json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm, "input": { "N": 1 } })
        )
    );
    assert_eq!(s, 400);

    // Another user cannot read the job.
    let (other, _, _) = register!(app, "nosy");
    let (s, _) = call!(
        app,
        get,
        &format!("/api/v1/jobs/{}", job["id"].as_str().unwrap()),
        Some(&other),
        None
    );
    assert_eq!(s, 404);
}

#[actix_rt::test]
async fn crop_yield_job_uses_farm_soil_and_stores_prediction() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    ai.respond(
        "soil-fertility",
        Ok(json!({ "fertility_class": "Fertile", "confidence": 0.9 })),
    );
    ai.respond("crop-yield", Ok(json!({ "response": "1. Yield/ha: 4 t\n2. Total Yield: 8 t\n3. Profitability: Good\n4. Techniques: SRI" })));
    let app = test_app!(db, ai);
    let (token, _, farm) = register!(app, "yielder");
    let (other, _, other_farm) = register!(app, "stranger");

    let (_, soil) = call!(
        app,
        post,
        "/api/v1/jobs?wait=true",
        Some(&token),
        Some(
            json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm, "input": soil_input() })
        )
    );
    let soil_id = soil["result"]["soil_test_id"].as_i64().unwrap();

    // A soil test from another farm cannot be referenced.
    let (s, _) = call!(
        app,
        post,
        "/api/v1/jobs",
        Some(&other),
        Some(
            json!({ "job_type": JobType::CROP_YIELD.code(), "farm_id": other_farm, "input": { "crop": "Rice", "season": "Kharif", "state": "Karnataka", "area_hectares": 2.0, "soil_test_id": soil_id } })
        )
    );
    assert_eq!(s, 404);

    let (s, job) = call!(
        app,
        post,
        "/api/v1/jobs?wait=true",
        Some(&token),
        Some(
            json!({ "job_type": JobType::CROP_YIELD.code(), "farm_id": farm, "input": { "crop": "Rice", "season": "Kharif", "state": "Karnataka", "area_hectares": 2.0, "soil_test_id": soil_id } })
        )
    );
    assert_eq!(
        (s, job["status"].as_i64()),
        (200, Some(i64::from(JobStatus::COMPLETED.code()))),
        "{job}"
    );
    assert_eq!(
        job["input"]["soil_health"]["pH"], 6.5,
        "soil values attached server-side"
    );
    assert_eq!(job["result"]["parsed"]["total_yield"], "8 t");

    let (_, preds) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm}/crop-predictions"),
        Some(&token),
        None
    );
    assert_eq!(preds["total"], 1);
    assert_eq!(preds["items"][0]["yield_per_hectare"], "4 t");
    assert_eq!(preds["items"][0]["soil_test_id"], soil_id);
}

#[actix_rt::test]
async fn schedules_and_admin() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);
    let (token, uid, farm) = register!(app, "planner");

    let (s, sched) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm}/schedules"),
        Some(&token),
        Some(
            json!({ "name": "Morning irrigation", "job_type": JobType::REMINDER.code(), "cron_expression": "0 6 * * *", "input": { "title": "Irrigate plot 3" } })
        )
    );
    assert_eq!(s, 201, "{sched}");
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm}/schedules"),
        Some(&token),
        Some(
            json!({ "name": "x", "job_type": JobType::SOIL_FERTILITY.code(), "cron_expression": "0 6 * * *", "input": soil_input() })
        )
    );
    assert_eq!(s, 400, "AI types are not schedulable");
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm}/schedules"),
        Some(&token),
        Some(
            json!({ "name": "x", "job_type": JobType::REMINDER.code(), "cron_expression": "every day", "input": { "title": "t" } })
        )
    );
    assert_eq!(s, 400);
    let id = sched["id"].as_str().unwrap();
    let (s, upd) = call!(
        app,
        patch,
        &format!("/api/v1/farms/{farm}/schedules/{id}"),
        Some(&token),
        Some(json!({ "enabled": false }))
    );
    assert_eq!((s, upd["enabled"].as_bool()), (200, Some(false)));
    let (_, list) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm}/schedules"),
        Some(&token),
        None
    );
    assert_eq!(list.as_array().unwrap().len(), 1);
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/farms/{farm}/schedules/{id}"),
        Some(&token),
        None
    );
    assert_eq!(s, 200);

    // Admin endpoints: farmer is forbidden; promote to admin and retry.
    let (s, _) = call!(app, get, "/api/v1/admin/dashboard", Some(&token), None);
    assert_eq!(s, 403);
    diesel::sql_query(format!(
        "INSERT INTO user_role(user_id, role_id) VALUES ({uid}, 1)"
    ))
    .execute(&mut db.conn())
    .unwrap();
    let (s, dash) = call!(app, get, "/api/v1/admin/dashboard", Some(&token), None);
    assert_eq!(s, 200, "{dash}");
    assert!(dash["total_users"].as_i64().unwrap() >= 1);

    let (s, w) = call!(
        app,
        post,
        "/api/v1/admin/workers",
        Some(&token),
        Some(
            json!({ "name": "Ravi", "username": "ravi_w", "password": "worker-pass-1", "farm_id": farm, "role": "Field Technician" })
        )
    );
    assert_eq!(s, 201, "{w}");
    let (s, _) = call!(
        app,
        post,
        "/api/v1/admin/workers",
        Some(&token),
        Some(json!({ "name": "Ravi", "username": "ravi_x", "password": "short", "farm_id": farm }))
    );
    assert_eq!(s, 400, "no weak/default passwords");
    let (_, ws) = call!(app, get, "/api/v1/admin/workers", Some(&token), None);
    assert_eq!(ws["total"], 1);
    let (_, members) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm}/members"),
        Some(&token),
        None
    );
    assert!(members
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["username"] == "ravi_w" && m["role"] == FarmRole::FIELD_WORKER.code()));

    // Deleting the worker deactivates the account: login stops working.
    let (s, _) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "ravi_w", "password": "worker-pass-1" }))
    );
    assert_eq!(s, 200);
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/admin/workers/{}", w["id"]),
        Some(&token),
        None
    );
    assert_eq!(s, 200);
    let (s, _) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "ravi_w", "password": "worker-pass-1" }))
    );
    assert_eq!(s, 401);

    let (s, audit) = call!(
        app,
        get,
        "/api/v1/admin/audit-logs?limit=200",
        Some(&token),
        None
    );
    assert_eq!(s, 200);
    assert!(audit["items"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["action"] == "admin.worker_delete"));

    // Metrics endpoint includes queue gauges.
    let resp = actix_web::test::call_service(
        &app,
        actix_web::test::TestRequest::get()
            .uri("/metrics")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status().as_u16(), 200);
    let text = String::from_utf8(actix_web::test::read_body(resp).await.to_vec()).unwrap();
    assert!(text.contains("agri_jobs_oldest_pending_seconds"));
}

#[actix_rt::test]
async fn expired_and_wrong_secret_tokens_are_rejected() {
    const TEST_WRONG_JWT_SECRET: &str = "test-only-wrong-jwt-secret-with-length";
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);
    let (_, uid, _) = register!(app, "expiry_user");
    let cfg = db.config();

    let expired = agriculture_api::utils::jwt::JwtKeys::new(cfg.jwt_secret.expose(), -120)
        .issue(uid, None, Some(GlobalRole::FARMER.code()), 0)
        .unwrap();
    let wrong = agriculture_api::utils::jwt::JwtKeys::new(TEST_WRONG_JWT_SECRET, 300)
        .issue(uid, None, Some(GlobalRole::FARMER.code()), 0)
        .unwrap();

    for bad in [&expired, &wrong] {
        let (s, _) = call!(app, get, "/api/v1/me", Some(bad), None);
        assert_eq!(s, 401);

        let resp = actix_web::test::call_service(
            &app,
            actix_web::test::TestRequest::get()
                .uri("/api/v1/me")
                .cookie_0_18(actix_web::cookie_0_18::Cookie::new("token", bad.clone()))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status().as_u16(), 401);
    }
}

#[actix_rt::test]
async fn change_password_revokes_prior_tokens_and_rotates_token() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);
    let (token1, _, _) = register!(app, "pw_rotator");

    let resp = actix_web::test::call_service(
        &app,
        actix_web::test::TestRequest::post()
            .uri("/api/v1/me/password")
            .insert_header(("Authorization", format!("Bearer {token1}")))
            .set_json(json!({
                "current_password": "correct-horse-1",
                "new_password": "new-secure-horse-2"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(
        resp.headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let body: serde_json::Value = actix_web::test::read_body_json(resp).await;
    assert_eq!(body["status"], 1);
    let token2 = body["data"]["token"].as_str().unwrap().to_string();

    // Old token was revoked immediately via token_version bump.
    let (s, _) = call!(app, get, "/api/v1/me", Some(&token1), None);
    assert_eq!(s, 401);

    // New token succeeds.
    let (s, _) = call!(app, get, "/api/v1/me", Some(&token2), None);
    assert_eq!(s, 200);

    // Old password fails; new password logs in.
    let (s, _) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "pw_rotator", "password": "correct-horse-1" }))
    );
    assert_eq!(s, 401);
    let (s, _) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "pw_rotator", "password": "new-secure-horse-2" }))
    );
    assert_eq!(s, 200);
}

#[actix_rt::test]
async fn role_downgrade_and_removal_take_effect_immediately() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let app = test_app!(db, ai);
    let (owner, _, farm_a) = register!(app, "owner_r");
    let (member, member_id, _) = register!(app, "member_r");

    // Promote to farm_manager -> allowed to manage inventory.
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/members"),
        Some(&owner),
        Some(json!({ "identifier": "member_r", "role": FarmRole::FARM_MANAGER.code() }))
    );
    assert_eq!(s, 200);
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&member),
        Some(json!({
            "name": "Seeds",
            "quantity": 5,
            "location": "Barn",
            "cost": 10,
            "selling_price": 15
        }))
    );
    assert_eq!(s, 201);

    // Downgrade to field_worker -> immediately forbidden from writing inventory.
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/members"),
        Some(&owner),
        Some(json!({ "identifier": "member_r", "role": FarmRole::FIELD_WORKER.code() }))
    );
    assert_eq!(s, 200);
    let (s, _) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/inventory"),
        Some(&member),
        Some(json!({
            "name": "Seeds2",
            "quantity": 1,
            "location": "Barn",
            "cost": 10,
            "selling_price": 15
        }))
    );
    assert_eq!(s, 403);

    // Remove from farm -> farm disappears completely (404).
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/farms/{farm_a}/members/{member_id}"),
        Some(&owner),
        None
    );
    assert_eq!(s, 200);
    let (s, _) = call!(
        app,
        get,
        &format!("/api/v1/farms/{farm_a}"),
        Some(&member),
        None
    );
    assert_eq!(s, 404);
}

#[actix_rt::test]
async fn cross_tenant_isolation_for_schedules_soil_and_predictions() {
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    ai.respond(
        "soil-fertility",
        Ok(json!({ "fertility_class": "Fertile", "confidence": 0.9 })),
    );
    ai.respond(
        "crop-yield",
        Ok(json!({
            "response": "1. Yield/ha: 4 t\n2. Total Yield: 8 t\n3. Profitability: Good\n4. Techniques: SRI"
        })),
    );
    let app = test_app!(db, ai);

    let (owner_a, _, farm_a) = register!(app, "tenant_a");
    let (owner_b, _, _) = register!(app, "tenant_b");

    let (s, sched) = call!(
        app,
        post,
        &format!("/api/v1/farms/{farm_a}/schedules"),
        Some(&owner_a),
        Some(json!({
            "name": "Water",
            "job_type": JobType::REMINDER.code(),
            "cron_expression": "0 6 * * *",
            "input": { "title": "Water" }
        }))
    );
    assert_eq!(s, 201);
    let sched_id = sched["id"].as_str().unwrap();

    let (s, soil_job) = call!(
        app,
        post,
        "/api/v1/jobs?wait=true",
        Some(&owner_a),
        Some(
            json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm_a, "input": soil_input() })
        )
    );
    assert_eq!(s, 200);
    let soil_id = soil_job["result"]["soil_test_id"].as_i64().unwrap();

    // Tenant B gets 404 across every tenant A endpoint (no existence leak).
    for path in [
        format!("/api/v1/farms/{farm_a}/dashboard"),
        format!("/api/v1/farms/{farm_a}/members"),
        format!("/api/v1/farms/{farm_a}/schedules"),
        format!("/api/v1/farms/{farm_a}/soil-tests"),
        format!("/api/v1/farms/{farm_a}/soil-tests/{soil_id}"),
        format!("/api/v1/farms/{farm_a}/crop-predictions"),
    ] {
        let (status, _) = call!(app, get, &path, Some(&owner_b), None);
        assert_eq!(status, 404, "expected 404 for GET {path}");
    }
    let (s, _) = call!(
        app,
        patch,
        &format!("/api/v1/farms/{farm_a}/schedules/{sched_id}"),
        Some(&owner_b),
        Some(json!({ "enabled": false }))
    );
    assert_eq!(s, 404);
    let (s, _) = call!(
        app,
        delete,
        &format!("/api/v1/farms/{farm_a}/schedules/{sched_id}"),
        Some(&owner_b),
        None
    );
    assert_eq!(s, 404);
}

#[actix_rt::test]
async fn login_rate_limit_and_metrics_token_enforced() {
    const TEST_METRICS_TOKEN: &str = "test-only-metrics-token";
    let Some(db) = TestDb::new() else { return };
    let ai = FakeAi::new();
    let cfg = db.config_with(&[
        ("LOGIN_RATE_PER_MINUTE", "2"),
        ("METRICS_TOKEN", TEST_METRICS_TOKEN),
    ]);
    let app = test_app_with_cfg!(db, ai, cfg);
    register!(app, "ratelimit_u");

    // Note: register consumed 1 token on ip:unknown, leaving 1 token before 429.
    let (s1, _) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "ratelimit_u", "password": "wrong-password" }))
    );
    assert_eq!(s1, 401);

    let (s2, body2) = call!(
        app,
        post,
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "ratelimit_u", "password": "wrong-password" }))
    );
    assert_eq!(s2, 429, "{body2}");
    assert_eq!(body2["errorCode"], "TOO_MANY_REQUESTS");

    // Metrics protected by METRICS_TOKEN.
    let (m_unauth, _) = call!(app, get, "/metrics", None, None);
    assert_eq!(m_unauth, 401);
    let (m_wrong, _) = call!(app, get, "/metrics", Some("wrong"), None);
    assert_eq!(m_wrong, 401);
    let resp = actix_web::test::call_service(
        &app,
        actix_web::test::TestRequest::get()
            .uri("/metrics")
            .insert_header(("Authorization", format!("Bearer {TEST_METRICS_TOKEN}")))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status().as_u16(), 200);
    let text = String::from_utf8(actix_web::test::read_body(resp).await.to_vec()).unwrap();
    let rate_limited_count = text
        .lines()
        .find_map(|l| l.strip_prefix("agri_login_rate_limited_total "))
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(0);
    assert!(rate_limited_count >= 1, "{text}");
}

#[actix_rt::test]
async fn active_job_quota_returns_429() {
    let Some(db) = TestDb::new() else { return };
    let app = test_app!(db, FakeAi::new());
    let (token, _, farm) = register!(app, "quota");
    let body = json!({ "job_type": JobType::SOIL_FERTILITY.code(), "farm_id": farm, "input": soil_input() });

    // Async jobs stay PENDING (no worker runs here), so each one counts against the quota.
    for _ in 0..agriculture_api::config::MAX_ACTIVE_JOBS_PER_USER {
        let (s, _) = call!(app, post, "/api/v1/jobs", Some(&token), Some(body.clone()));
        assert_eq!(s, 202);
    }
    let (s, err) = call!(app, post, "/api/v1/jobs", Some(&token), Some(body.clone()));
    assert_eq!(s, 429, "{err}");
}
