use serde::Deserialize;
use utoipa::ToSchema;

use crate::constants::FarmRole;

/// Adds an existing account (by username or email) to the farm.
#[derive(Debug, Deserialize, ToSchema)]
pub struct AddMemberRequest {
    pub identifier: String,
    pub role: FarmRole,
}
