//! HS256 access tokens. The claim set is a superset of the legacy Next.js token
//! (`{ id, email, role }`), so tokens issued by either side verify on both while the
//! migration runs, as long as they share `JWT_SECRET`.

use crate::constants::GlobalRole;
use std::fmt;

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::exceptions::AppException;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Claims {
    /// User id (legacy claim name, kept for compatibility).
    pub id: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Serialized as the `GlobalRole` code; tokens issued before codes (`"ADMIN"`) still decode.
    pub role: Option<GlobalRole>,
    /// Token version; legacy tokens have none and count as version 0.
    #[serde(default)]
    pub ver: i32,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Clone)]
pub struct JwtKeys {
    encoding: EncodingKey,
    decoding: DecodingKey,
    pub ttl_seconds: i64,
}

impl fmt::Debug for JwtKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JwtKeys")
            .field("ttl_seconds", &self.ttl_seconds)
            .finish_non_exhaustive()
    }
}

impl JwtKeys {
    pub fn new(secret: &str, ttl_seconds: i64) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret.as_bytes()),
            decoding: DecodingKey::from_secret(secret.as_bytes()),
            ttl_seconds,
        }
    }

    pub fn issue(
        &self,
        user_id: i32,
        email: Option<String>,
        role: Option<i32>,
        version: i32,
    ) -> Result<String, AppException> {
        let now = chrono::Utc::now().timestamp();
        let claims = Claims {
            id: user_id,
            email,
            role: role.and_then(GlobalRole::from_code),
            ver: version,
            iat: now,
            exp: now + self.ttl_seconds,
        };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding)
            .map_err(|e| AppException::Internal(format!("jwt encode: {e}")))
    }

    pub fn verify(&self, token: &str) -> Result<Claims, AppException> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 30;
        decode::<Claims>(token, &self.decoding, &validation)
            .map(|d| d.claims)
            .map_err(|_| AppException::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_and_verify() {
        let secret = format!("jwt-test-{}", "x".repeat(32));
        let keys = JwtKeys::new(&secret, 60);
        let t = keys
            .issue(
                7,
                None,
                Some(crate::constants::GlobalRole::FARMER.code()),
                3,
            )
            .unwrap();
        let c = keys.verify(&t).unwrap();
        assert_eq!(c.id, 7);
        assert_eq!(c.ver, 3);
    }

    #[test]
    fn wrong_secret_and_expired_tokens_are_rejected() {
        let secret = format!("jwt-test-{}", "x".repeat(32));
        let other_secret = format!("other-test-{}", "y".repeat(32));
        let keys = JwtKeys::new(&secret, 60);
        let other = JwtKeys::new(&other_secret, 60);
        let t = keys.issue(1, None, None, 0).unwrap();
        assert!(other.verify(&t).is_err());

        let expired = JwtKeys::new(&secret, -3600);
        let t = expired.issue(1, None, None, 0).unwrap();
        assert!(keys.verify(&t).is_err());
    }

    #[test]
    fn legacy_token_without_version_is_accepted() {
        // Shape produced by web/lib/auth.ts: jwt.sign({ id, email, role }, secret, { expiresIn: '7d' })
        #[derive(Serialize)]
        struct Legacy {
            id: i32,
            email: &'static str,
            role: &'static str,
            iat: i64,
            exp: i64,
        }
        let now = chrono::Utc::now().timestamp();
        let secret = format!("legacy-test-{}", "z".repeat(32));
        let token = encode(
            &Header::new(Algorithm::HS256),
            &Legacy {
                id: 5,
                email: "a@b.c",
                role: "ADMIN",
                iat: now,
                exp: now + 60,
            },
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap();
        let c = JwtKeys::new(&secret, 60).verify(&token).unwrap();
        assert_eq!(c.id, 5);
        assert_eq!(c.ver, 0);
    }
}
