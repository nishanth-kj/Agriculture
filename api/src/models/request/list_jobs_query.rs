use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListJobsQuery {
    pub farm_id: i32,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
