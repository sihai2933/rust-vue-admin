//! 错误处理模块
//! 定义统一的错误类型和错误码

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// 应用错误类型
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 认证错误
    #[error("认证失败: {0}")]
    Unauthorized(String),

    /// 权限不足
    #[error("权限不足: {0}")]
    Forbidden(String),

    /// 资源不存在
    #[error("资源不存在: {0}")]
    NotFound(String),

    /// 参数错误
    #[error("参数错误: {0}")]
    BadRequest(String),

    /// 服务器内部错误
    #[error("服务器内部错误: {0}")]
    InternalServerError(String),

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),

    /// 验证码错误
    #[error("验证码错误: {0}")]
    CaptchaError(String),

    /// Token 错误
    #[error("Token 错误: {0}")]
    TokenError(String),
}

/// 错误码枚举
#[derive(Debug, Clone, Copy)]
pub enum ErrorCode {
    /// 成功
    Success = 0,
    /// 失败
    Error = 7,
    /// 未授权
    Unauthorized = 401,
    /// 禁止访问
    Forbidden = 403,
    /// 未找到
    NotFound = 404,
    /// 服务器错误
    ServerError = 500,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::InternalServerError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::DatabaseError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::CaptchaError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::TokenError(msg) => (StatusCode::UNAUTHORIZED, msg),
        };

        let code = match status {
            StatusCode::UNAUTHORIZED => ErrorCode::Unauthorized,
            StatusCode::FORBIDDEN => ErrorCode::Forbidden,
            StatusCode::NOT_FOUND => ErrorCode::NotFound,
            StatusCode::INTERNAL_SERVER_ERROR => ErrorCode::ServerError,
            _ => ErrorCode::Error,
        };

        let body = Json(json!({
            "code": code as u32,
            "msg": message,
            "data": null
        }));

        (status, body).into_response()
    }
}

/// 简化错误创建
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::DatabaseError(err.to_string())
    }
}

impl From<redis::RedisError> for AppError {
    fn from(err: redis::RedisError) -> Self {
        AppError::InternalServerError(format!("Redis 错误: {}", err))
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        AppError::TokenError(err.to_string())
    }
}

impl From<casbin::error::Error> for AppError {
    fn from(err: casbin::error::Error) -> Self {
        AppError::InternalServerError(format!("Casbin 错误: {}", err))
    }
}
