//! Casbin 权限控制中间件
//! 基于 RBAC 的访问控制

use axum::{
    body::Body,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::Response,
    Json,
};
use casbin::{CoreApi, Enforcer, Request as CasbinRequest};
use serde_json::json;

use crate::core::AppState;
use crate::middleware::jwt_middleware::get_claims_from_request;

/// Casbin 中间件
pub struct CasbinMes;

impl CasbinMes {
    /// 检查权限
    pub async fn check_permission(
        state: &AppState,
        request: &Request<Body>,
    ) -> Result<bool, String> {
        // 1. 获取用户 Claims
        let claims = match get_claims_from_request(request) {
            Ok(c) => c,
            Err(_) => return Err("未登录".to_string()),
        };

        // 2. 获取请求信息
        let method = request.method().as_str();
        let path = request.uri().path();

        // 3. 构建 Casbin 请求 (sub, obj, act)
        // sub: 用户角色 ID
        // obj: 请求路径
        // act: 请求方法
        let casbin_request = CasbinRequest::new(&claims.authority_id, path, method);

        // 4. 检查权限
        let enforcer = state.casbin.read().await;
        let result = enforcer.enforce(casbin_request);

        match result {
            Ok(true) => Ok(true),
            Ok(false) => Err("权限不足".to_string()),
            Err(e) => Err(format!("权限检查失败: {}", e)),
        }
    }

    /// 处理权限不足的响应
    pub fn unauthorized_response() -> Response {
        let body = Json(json!({
            "code": 403,
            "msg": "权限不足",
            "data": null
        }));

        (StatusCode::FORBIDDEN, body).into_response()
    }
}

/// Casbin 权限检查中间件处理函数
pub async fn casbin_middleware(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    // 1. 检查是否是白名单路径
    if is_whitelisted(&request) {
        return next.run(request).await;
    }

    // 2. 检查权限
    match CasbinMes::check_permission(&state, &request).await {
        Ok(_) => next.run(request).await,
        Err(_) => CasbinMes::unauthorized_response(),
    }
}

/// 白名单路径
/// 不需要权限检查的路径
fn is_whitelisted(request: &Request<Body>) -> bool {
    let path = request.uri().path();
    let method = request.method();

    // 登录、验证码等公开接口不需要权限检查
    let whitelist = vec![
        "/api/v1/login",
        "/api/v1/captcha",
        "/api/v1/register",
        "/api/v1/wechat/login",
        "/swagger",
        "/api/v1/wechatMiniProgram/login",
    ];

    for white_path in whitelist {
        if path.starts_with(white_path) {
            return true;
        }
    }

    // GET 请求通常不需要权限检查 (除非是管理接口)
    if method == Method::GET && !path.contains("/admin") {
        return true;
    }

    false
}

/// 添加权限策略
/// 用于动态添加用户的角色权限
pub async fn add_policy(
    enforcer: &Enforcer,
    role: &str,
    path: &str,
    method: &str,
) -> Result<bool, String> {
    enforcer
        .add_policy(vec![role, path, method])
        .map_err(|e| e.to_string())
}

/// 删除权限策略
pub async fn remove_policy(
    enforcer: &Enforcer,
    role: &str,
    path: &str,
    method: &str,
) -> Result<bool, String> {
    enforcer
        .remove_policy(vec![role, path, method])
        .map_err(|e| e.to_string())
}

/// 授予用户角色
pub async fn add_role_for_user(
    enforcer: &Enforcer,
    user_id: &str,
    role: &str,
) -> Result<bool, String> {
    enforcer
        .add_role_for_user(user_id, role)
        .map_err(|e| e.to_string())
}
