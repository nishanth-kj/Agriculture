use crate::models::response::MeDto;

/// Result of a successful register/login: the session token and the caller's profile.
pub struct AuthOutcome {
    pub token: String,
    pub user: MeDto,
}
