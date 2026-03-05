//! 日志中间件
//! 记录所有 HTTP 请求的日志

use axum::{
    body::Body,
    extract::Request,
    middleware::Next,
    response::Response,
};
use std::time::Instant;

/// 日志中间件
/// 记录请求方法、路径、耗时等信息
pub async fn log_middleware(request: Request<Body>, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = Instant::now();

    // 执行请求
    let response = next.run(request).await;

    // 计算耗时
    let duration = start.elapsed();

    // 记录日志
    tracing::info!(
        "{} {} - {} - {:?}",
        method,
        uri,
        response.status(),
        duration
    );

    response
}

/// 操作日志记录
/// 用于记录用户的增删改操作
pub struct OperationLog {
    /// 操作类型
    pub action: String,
    /// 操作描述
    pub description: String,
    /// 请求路径
    pub path: String,
    /// 请求方法
    pub method: String,
    /// 用户 ID
    pub user_id: Option<String>,
    /// 请求参数
    pub params: Option<String>,
    /// 响应状态
    pub status: u16,
    /// 耗时 (毫秒)
    pub duration: u64,
}

impl OperationLog {
    /// 创建新的操作日志
    pub fn new(action: &str, description: &str, path: &str, method: &str) -> Self {
        Self {
            action: action.to_string(),
            description: description.to_string(),
            path: path.to_string(),
            method: method.to_string(),
            user_id: None,
            params: None,
            status: 200,
            duration: 0,
        }
    }

    /// 设置用户 ID
    pub fn with_user_id(mut self, user_id: &str) -> Self {
        self.user_id = Some(user_id.to_string());
        self
    }

    /// 设置请求参数
    pub fn with_params(mut self, params: &str) -> Self {
        self.params = Some(params.to_string());
        self
    }

    /// 设置响应状态
    pub fn with_status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }

    /// 设置耗时
    pub fn with_duration(mut self, duration: u64) -> Self {
        self.duration = duration;
        self
    }

    /// 保存操作日志
    pub async fn save(&self) {
        tracing::info!(
            "操作日志: {} - {} - {} - {} - {:?} - {}ms",
            self.action,
            self.description,
            self.path,
            self.method,
            self.user_id,
            self.duration
        );
    }
}
