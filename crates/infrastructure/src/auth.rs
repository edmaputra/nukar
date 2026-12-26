use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nukar_application::ports::{EffectiveAccess, PasswordHasher, TokenService};
use nukar_common::AppError;
use nukar_domain::scope::Scope;

/// Bcrypt password verification adapter.
pub struct BcryptPasswordHasher;

impl PasswordHasher for BcryptPasswordHasher {
    fn verify(&self, password: &str, hash: &str) -> bool {
        bcrypt::verify(password, hash).unwrap_or(false)
    }
}

/// Hash a password for storage/testing (bcrypt cost controls work factor).
pub fn hash_password(password: &str, cost: u32) -> String {
    bcrypt::hash(password, cost).expect("password hashing must succeed")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ScopeClaim {
    organization_id: Uuid,
    store_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    email: String,
    active_organization_id: Option<Uuid>,
    permissions: Vec<String>,
    scopes: Vec<ScopeClaim>,
    iat: usize,
    exp: usize,
}

/// HMAC-SHA256 JWT issuer/verifier carrying the EffectiveAccess snapshot claims.
pub struct JwtTokenService {
    secret: Vec<u8>,
    ttl_seconds: u64,
}

impl JwtTokenService {
    pub fn new(secret: impl Into<String>, ttl_seconds: u64) -> Self {
        Self {
            secret: secret.into().into_bytes(),
            ttl_seconds,
        }
    }
}

impl TokenService for JwtTokenService {
    fn issue(&self, access: &EffectiveAccess) -> Result<String, AppError> {
        let now = unix_now()?;
        let claims = Claims {
            sub: access.user_id,
            email: access.email.clone(),
            active_organization_id: access.active_organization_id,
            permissions: access.permissions.clone(),
            scopes: access
                .accessible_scopes
                .iter()
                .filter_map(|scope| match scope {
                    Scope::Organization { organization_id } => Some(ScopeClaim {
                        organization_id: *organization_id,
                        store_id: None,
                    }),
                    Scope::Store {
                        organization_id,
                        store_id,
                    } => Some(ScopeClaim {
                        organization_id: *organization_id,
                        store_id: Some(*store_id),
                    }),
                    Scope::Platform => None,
                })
                .collect(),
            iat: now,
            exp: now.saturating_add(self.ttl_seconds as usize),
        };

        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(&self.secret),
        )
        .map_err(|err| AppError::Internal(format!("failed to issue token: {err}")))
    }

    fn verify(&self, token: &str) -> Result<EffectiveAccess, AppError> {
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(&self.secret),
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|_| AppError::Unauthorized("invalid or expired token".into()))?;

        let claims = data.claims;
        let accessible_scopes = claims
            .scopes
            .into_iter()
            .map(|scope| match scope.store_id {
                Some(store_id) => Scope::store(scope.organization_id, store_id),
                None => Scope::organization(scope.organization_id),
            })
            .collect();

        Ok(EffectiveAccess {
            user_id: claims.sub,
            email: claims.email,
            active_organization_id: claims.active_organization_id,
            accessible_scopes,
            permissions: claims.permissions,
        })
    }

    fn ttl_seconds(&self) -> u64 {
        self.ttl_seconds
    }
}

fn unix_now() -> Result<usize, AppError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as usize)
        .map_err(|err| AppError::Internal(format!("system clock error: {err}")))
}
