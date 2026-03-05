//! 路由定义
//! 创建和管理所有 API 路由

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;

use crate::core::AppState;
use crate::middleware::cors_middleware::cors_layer;
use crate::middleware::jwt_middleware::JwtMiddleware;

/// API 版本
pub const API_V1: &str = "/api/v1";

/// 创建主路由
pub async fn create_router(app_state: AppState) -> Router {
    // 中间件栈
    let middleware = ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer())
        .into_inner();

    // 构建路由
    Router::new()
        .layer(middleware)
        // 健康检查
        .route("/health", get(health_check))
        // API v1 路由
        .nest(API_V1, create_api_v1_router(app_state.clone()))
        .with_state(app_state)
}

/// 健康检查接口
async fn health_check() -> &'static str {
    "OK"
}

/// 创建 API v1 路由
fn create_api_v1_router(app_state: AppState) -> Router {
    Router::new()
        // 公开接口 (不需要认证)
        .route("/login", post(crate::api::v1::user::login))
        .route("/register", post(crate::api::v1::user::register))
        .route("/captcha", get(crate::api::v1::captcha::get_captcha))
        .route("/logout", post(crate::api::v1::user::logout))
        // 需要认证的接口
        .route("/user/info", get(crate::api::v1::user::get_user_info))
        .route("/user/list", get(crate::api::v1::user::get_user_list))
        .route("/user", post(crate::api::v1::user::create_user))
        .route("/user/:id", put(crate::api::v1::user::update_user))
        .route("/user/:id", delete(crate::api::v1::user::delete_user))
        .route("/user/changePassword", post(crate::api::v1::user::change_password))
        .route("/user/setAuthority", post(crate::api::v1::user::set_user_authority))
        // 菜单管理
        .route("/menu/list", get(crate::api::v1::menu::get_menu_list))
        .route("/menu/tree", get(crate::api::v1::menu::get_menu_tree))
        .route("/menu", post(crate::api::v1::menu::create_menu))
        .route("/menu/:id", put(crate::api::v1::menu::update_menu))
        .route("/menu/:id", delete(crate::api::v1::menu::delete_menu))
        // 角色管理
        .route("/authority/list", get(crate::api::v1::authority::get_authority_list))
        .route("/authority", post(crate::api::v1::authority::create_authority))
        .route("/authority/:id", put(crate::api::v1::authority::update_authority))
        .route("/authority/:id", delete(crate::api::v1::authority::delete_authority))
        .route("/authority/menu", post(crate::api::v1::authority::set_authority_menu))
        .with_state(app_state)
}
