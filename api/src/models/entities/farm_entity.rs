use chrono::{DateTime, Utc};
use diesel::prelude::*;

use crate::schema::{farm_memberships, farms};

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = farms, check_for_backend(diesel::pg::Pg))]
pub struct FarmRow {
    pub id: i32,
    pub name: String,
    pub location: Option<String>,
    pub area_hectares: Option<f64>,
    pub owner_user_id: i32,
    pub status: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = farms)]
pub struct NewFarm<'a> {
    pub name: &'a str,
    pub location: Option<&'a str>,
    pub area_hectares: Option<f64>,
    pub owner_user_id: i32,
}

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = farm_memberships, check_for_backend(diesel::pg::Pg))]
pub struct MembershipRow {
    pub farm_id: i32,
    pub user_id: i32,
    pub role: String,
    pub status: i32,
    pub created_by: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = farm_memberships)]
pub struct NewMembership<'a> {
    pub farm_id: i32,
    pub user_id: i32,
    pub role: &'a str,
    pub created_by: Option<i32>,
}
