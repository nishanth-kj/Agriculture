use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AuditQuery {
    pub farm_id: Option<i32>,
    pub actor_user_id: Option<i32>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
