use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use crate::models::User;
use crate::error::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub exp: usize,
}

pub fn generate_session_token(user: &User, secret: &str) -> Result<String, AppError> {
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(1))
        .expect("valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        exp: expiration,
    };

    let header = Header::new(jsonwebtoken::Algorithm::HS256);
    let key = EncodingKey::from_secret(secret.as_ref());

    encode(&header, &claims, &key).map_err(AppError::Jwt)
}

pub fn validate_session_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let key = DecodingKey::from_secret(secret.as_ref());
    let validation = Validation::new(jsonwebtoken::Algorithm::HS256);

    let token_data = decode::<Claims>(token, &key, &validation).map_err(AppError::Jwt)?;
    Ok(token_data.claims)
}

// OIDC helpers (simplified)
pub async fn verify_oidc_token(token: &str, provider: &str) -> Result<Claims, AppError> {
    // In real implementation, fetch JWKS from provider and verify
    // For MVP, assume token is valid and parse
    validate_session_token(token, "dummy_secret") // Placeholder
}

pub fn hash_api_key(key: &str) -> Result<String, AppError> {
    bcrypt::hash(key, bcrypt::DEFAULT_COST).map_err(AppError::Bcrypt)
}

pub fn verify_api_key(key: &str, hash: &str) -> Result<bool, AppError> {
    bcrypt::verify(key, hash).map_err(AppError::Bcrypt)
}