// Diesel table definitions for every migration in `api/migrations/`.
// Kept in sync by hand (equivalent to `diesel print-schema`); `tests/db_test.rs` exercises
// each table against a real PostgreSQL so a mismatch fails CI.

diesel::table! {
    user (id) {
        id -> Int4,
        username -> Text,
        email -> Nullable<Text>,
        name -> Text,
        password -> Text,
        phone -> Nullable<Text>,
        avatar -> Nullable<Bytea>,
        parent_user_id -> Nullable<Int4>,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        token_version -> Int4,
    }
}

diesel::table! {
    role (id) {
        id -> Int4,
        name -> Text,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
    }
}

diesel::table! {
    user_role (user_id, role_id) {
        user_id -> Int4,
        role_id -> Int4,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
    }
}

diesel::table! {
    stock (id) {
        id -> Int4,
        name -> Text,
        quantity -> Int4,
        location -> Text,
        cost -> Numeric,
        selling_price -> Numeric,
        user_id -> Int4,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

diesel::table! {
    soil_data (id) {
        id -> Int4,
        user_id -> Int4,
        b -> Float8,
        cu -> Float8,
        ec -> Float8,
        fe -> Float8,
        k -> Float8,
        mn -> Float8,
        n -> Float8,
        oc -> Float8,
        p -> Float8,
        s -> Float8,
        zn -> Float8,
        confidence -> Float8,
        fertility_class -> Text,
        ph -> Float8,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

diesel::table! {
    worker (id) {
        id -> Int4,
        user_id -> Int4,
        farm -> Nullable<Text>,
        role -> Nullable<Text>,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Int8,
        updated_by -> Nullable<Int4>,
        updated_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

diesel::table! {
    crop_prediction (id) {
        id -> Int4,
        user_id -> Int4,
        soil_data_id -> Nullable<Int4>,
        crop -> Text,
        state -> Text,
        season -> Text,
        area_hectares -> Float8,
        custom_question -> Nullable<Text>,
        prediction -> Nullable<Text>,
        yield_per_hectare -> Nullable<Text>,
        total_yield -> Nullable<Text>,
        profitability -> Nullable<Text>,
        techniques -> Nullable<Text>,
        raw_ai_response -> Nullable<Text>,
        created_at -> Int8,
        farm_id -> Nullable<Int4>,
    }
}

diesel::table! {
    farms (id) {
        id -> Int4,
        name -> Text,
        location -> Nullable<Text>,
        area_hectares -> Nullable<Float8>,
        owner_user_id -> Int4,
        status -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    farm_memberships (farm_id, user_id) {
        farm_id -> Int4,
        user_id -> Int4,
        role -> Text,
        status -> Int4,
        created_by -> Nullable<Int4>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    audit_logs (id) {
        id -> Int8,
        actor_user_id -> Nullable<Int4>,
        action -> Text,
        entity_type -> Text,
        entity_id -> Nullable<Text>,
        farm_id -> Nullable<Int4>,
        detail -> Jsonb,
        request_id -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    jobs (id) {
        id -> Uuid,
        job_type -> Text,
        status -> Text,
        farm_id -> Nullable<Int4>,
        created_by -> Nullable<Int4>,
        input -> Jsonb,
        result -> Nullable<Jsonb>,
        error -> Nullable<Text>,
        attempts -> Int4,
        max_attempts -> Int4,
        priority -> Int4,
        run_at -> Timestamptz,
        locked_by -> Nullable<Text>,
        lease_expires_at -> Nullable<Timestamptz>,
        idempotency_key -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        started_at -> Nullable<Timestamptz>,
        finished_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    schedules (id) {
        id -> Uuid,
        name -> Text,
        farm_id -> Nullable<Int4>,
        job_type -> Text,
        input -> Jsonb,
        cron_expression -> Text,
        timezone -> Text,
        enabled -> Bool,
        next_run_at -> Timestamptz,
        last_run_at -> Nullable<Timestamptz>,
        created_by -> Nullable<Int4>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    schedule_runs (schedule_id, fire_time) {
        schedule_id -> Uuid,
        fire_time -> Timestamptz,
        job_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    notifications (id) {
        id -> Int8,
        user_id -> Int4,
        farm_id -> Nullable<Int4>,
        title -> Text,
        body -> Text,
        job_id -> Nullable<Uuid>,
        read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::joinable!(user_role -> user (user_id));
diesel::joinable!(user_role -> role (role_id));
diesel::joinable!(worker -> user (user_id));
diesel::joinable!(farm_memberships -> farms (farm_id));
diesel::joinable!(farm_memberships -> user (user_id));
diesel::joinable!(stock -> farms (farm_id));
diesel::joinable!(soil_data -> farms (farm_id));
diesel::joinable!(crop_prediction -> farms (farm_id));
diesel::joinable!(schedule_runs -> schedules (schedule_id));
diesel::joinable!(notifications -> user (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    user,
    role,
    user_role,
    stock,
    soil_data,
    worker,
    crop_prediction,
    farms,
    farm_memberships,
    audit_logs,
    jobs,
    schedules,
    schedule_runs,
    notifications,
);
