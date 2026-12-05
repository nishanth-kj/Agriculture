use serde::Serialize;
use utoipa::ToSchema;

use crate::models::response::MeDto;

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    /// Also set as the HttpOnly `token` cookie for browsers.
    pub token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: MeDto,
}
