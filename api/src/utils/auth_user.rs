use crate::services::AuthServiceTrait;
use std::future::Future;
use std::pin::Pin;

use actix_web::{dev::Payload, http::header, web, FromRequest, HttpRequest};

use crate::config::AUTH_COOKIE_NAME;
use crate::constants::{FarmAction, FarmRole, GlobalRole};
use crate::exceptions::AppException;
use crate::services::AuthServiceImpl;

/// The authenticated caller. Add it as a handler argument to require authentication.
///
/// The token is read from `Authorization: Bearer <jwt>` (Android, scripts) or the
/// HttpOnly `token` cookie (web). The user row is re-checked on every request so a
/// deactivated account or a logged-out token stops working immediately.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i32,
    pub username: String,
    pub role: GlobalRole,
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == GlobalRole::ADMIN
    }

    pub fn require_admin(&self) -> Result<(), AppException> {
        if self.is_admin() {
            Ok(())
        } else {
            Err(AppException::Forbidden)
        }
    }
}

/// Farm permission matrix (ADR-0002): whether `role` may perform `action` on a farm.
/// Every farm-data query is filtered by `farm_id` after this passes.
pub fn farm_action_allowed(role: FarmRole, action: FarmAction) -> bool {
    use FarmAction::*;
    use FarmRole::*;
    match action {
        VIEW => true,
        MANAGE_INVENTORY => matches!(role, FARM_OWNER | FARM_MANAGER),
        RUN_ANALYSIS => matches!(role, FARM_OWNER | FARM_MANAGER | AGRONOMIST),
        MANAGE_SCHEDULES => matches!(role, FARM_OWNER | FARM_MANAGER),
        EDIT_FARM => matches!(role, FARM_OWNER | FARM_MANAGER),
        MANAGE_MEMBERS => matches!(role, FARM_OWNER),
    }
}

pub fn token_from_request(req: &HttpRequest) -> Option<String> {
    if let Some(value) = req.headers().get(header::AUTHORIZATION) {
        if let Ok(s) = value.to_str() {
            if let Some(token) = s
                .strip_prefix("Bearer ")
                .or_else(|| s.strip_prefix("bearer "))
            {
                let token = token.trim();
                if !token.is_empty() {
                    return Some(token.to_string());
                }
            }
        }
    }
    req.cookie_0_18(AUTH_COOKIE_NAME)
        .map(|c| c.value().to_string())
        .filter(|v| !v.is_empty())
}

impl FromRequest for AuthUser {
    type Error = AppException;
    type Future = Pin<Box<dyn Future<Output = Result<Self, AppException>>>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let token = token_from_request(req);
        let auth = req.app_data::<web::Data<AuthServiceImpl>>().cloned();
        Box::pin(async move {
            let auth = auth
                .ok_or_else(|| AppException::Internal("AuthServiceImpl not registered".into()))?;
            let token = token.ok_or(AppException::Unauthorized)?;
            auth.authenticate(&token).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn farm_permission_matrix() {
        use FarmRole::*;
        let cases = [
            (FARM_OWNER, [true, true, true, true, true, true]),
            (FARM_MANAGER, [true, true, true, true, true, false]),
            (AGRONOMIST, [true, false, true, false, false, false]),
            (FIELD_WORKER, [true, false, false, false, false, false]),
        ];
        for (role, expected) in cases {
            for (action, want) in FarmAction::ALL.iter().zip(expected) {
                assert_eq!(
                    farm_action_allowed(role, *action),
                    want,
                    "{role:?} {action:?}"
                );
            }
        }
    }

    #[test]
    fn enum_values_round_trip() {
        for r in FarmRole::ALL {
            assert_eq!(FarmRole::from_value(r.as_str()), Some(*r));
        }
        assert_eq!(FarmRole::from_value("owner"), None);
        assert_eq!(GlobalRole::from_value("admin"), Some(GlobalRole::ADMIN));
        assert_eq!(GlobalRole::from_code(3), Some(GlobalRole::WORKER));
        // JSON carries the integer code; input accepts the code or the value.
        assert_eq!(serde_json::to_string(&FarmRole::FARM_OWNER).unwrap(), "1");
        for input in ["1", "\"1\"", "\"Farm Owner\""] {
            let parsed: FarmRole = serde_json::from_str(input).unwrap();
            assert_eq!(parsed, FarmRole::FARM_OWNER);
        }
    }
}
