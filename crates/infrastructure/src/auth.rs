use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nukar_application::ports::{
    EffectiveAccess, PasswordHasher, ScopeSnapshot, TokenService,
};
use nukar_common::AppError;
use nukar_domain::scope::Scope;

/// Bcrypt password hashing/verification adapter.
pub struct BcryptPasswordHasher {
    cost: u32,
}

impl BcryptPasswordHasher {
    pub fn new(cost: u32) -> Self {
        Self { cost }
    }
}

impl Default for BcryptPasswordHasher {
    fn default() -> Self {
        Self {
            cost: bcrypt::DEFAULT_COST,
        }
    }
}

impl PasswordHasher for BcryptPasswordHasher {
    fn hash(&self, password: &str) -> Result<String, AppError> {
        bcrypt::hash(password, self.cost)
            .map_err(|err| AppError::Internal(format!("failed to hash password: {err}")))
    }

    fn verify(&self, password: &str, hash: &str) -> bool {
        bcrypt::verify(password, hash).unwrap_or(false)
    }
}

/// Hash a password for storage/testing (bcrypt cost controls work factor).
pub fn hash_password(password: &str, cost: u32) -> String {
    bcrypt::hash(password, cost).expect("password hashing must succeed")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    email: String,
    active_organization_id: Option<Uuid>,
    permissions: Vec<String>,
    scopes: Vec<ScopeSnapshot>,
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
                .map(ScopeSnapshot::from)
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
            .map(Scope::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| AppError::Unauthorized("invalid scope claim".into()))?;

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
