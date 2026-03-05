//! JWT 工具

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::config::jwt::JWT;
use crate::core::error::AppError;
use crate::middleware::jwt_middleware::Claims;

/// 生成 JWT Token
pub fn generate_token(claims: &Claims) -> Result<String, AppError> {
    let jwt_config = JWT::default();
    let token = encode(
        &Header::new(Algorithm::HS256),
        claims,
        &EncodingKey::from_secret(jwt_config.signing_key.as_bytes()),
    )?;
    Ok(token)
}

/// 验证 JWT Token
pub fn verify_token(token: &str) -> Result<Claims, AppError> {
    let jwt_config = JWT::default();
    let validation = Validation::new(Algorithm::HS256);
    let decoding_key = DecodingKey::from_secret(jwt_config.signing_key.as_bytes());

    let token_data = decode::<Claims>(token, &decoding_key, &validation)?;
    Ok(token_data.claims)
}

/// 刷新 Token
pub fn refresh_token(old_token: &str) -> Result<String, AppError> {
    let claims = verify_token(old_token)?;

    // 更新过期时间
    let mut new_claims = claims;
    let now = chrono::Utc::now().timestamp();
    let jwt_config = JWT::default();
    new_claims.exp = now + jwt_config.expiration * 60;

    generate_token(&new_claims)
}
