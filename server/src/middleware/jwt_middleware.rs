//! JWT 认证中间件
//! 解析和验证 JWT Token

use axum::{
    body::Body,
    extract::{FromRef, Request},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

use crate::config::jwt::JWT;
use crate::core::error::AppError;

/// JWT 载荷
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Claims {
    /// 用户 ID
    pub user_id: String,
    /// 用户名
    pub username: String,
    /// 角色 ID
    pub authority_id: String,
    /// 角色标识
    pub authority: String,
    /// 发行者
    pub iss: String,
    /// 过期时间
    pub exp: i64,
    /// 签发时间
    pub iat: i64,
}

impl Claims {
    /// 创建新的 Claims
    pub fn new(user_id: String, username: String, authority_id: String, authority: String) -> Self {
        let now = chrono::Utc::now().timestamp();
        let jwt_config = JWT::default();

        Self {
            user_id,
            username,
            authority_id,
            authority,
            iss: jwt_config.issuer,
            exp: now + jwt_config.expiration * 60,
            iat: now,
        }
    }
}

/// JWT 中间件状态
#[derive(Clone)]
pub struct JwtMiddleware;

impl JwtMiddleware {
    /// 从请求中提取 Token
    pub fn extract_token(request: &Request<Body>) -> Result<String, AppError> {
        // 1. 尝试从 Authorization header 获取
        if let Some(auth_header) = request.headers().get(AUTHORIZATION) {
            if let Ok(auth_str) = auth_header.to_str() {
                if auth_str.starts_with("Bearer ") {
                    return Ok(auth_str[7..].to_string());
                }
            }
        }

        // 2. 尝试从 x-token header 获取 (兼容 gin-vue-admin 前端)
        if let Some(token_header) = request.headers().get("x-token") {
            if let Ok(token) = token_header.to_str() {
                return Ok(token.to_string());
            }
        }

        Err(AppError::Unauthorized("未提供认证令牌".to_string()))
    }

    /// 验证 Token 并返回 Claims
    pub fn validate_token(token: &str) -> Result<Claims, AppError> {
        let jwt_config = JWT::default();

        let validation = Validation::new(Algorithm::HS256);
        let decoding_key = DecodingKey::from_secret(jwt_config.signing_key.as_bytes());

        let token_data = decode::<Claims>(token, &decoding_key, &validation)
            .map_err(|e| AppError::TokenError(e.to_string()))?;

        Ok(token_data.claims)
    }
}

/// 从请求中提取用户 ID 的辅助函数
pub fn get_user_id_from_request(request: &Request<Body>) -> Result<String, AppError> {
    let token = JwtMiddleware::extract_token(request)?;
    let claims = JwtMiddleware::validate_token(&token)?;
    Ok(claims.user_id)
}

/// 从请求中提取用户信息的辅助函数
pub fn get_claims_from_request(request: &Request<Body>) -> Result<Claims, AppError> {
    let token = JwtMiddleware::extract_token(request)?;
    JwtMiddleware::validate_token(&token)
}
