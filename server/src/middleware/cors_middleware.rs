//! CORS 中间件
//! 处理跨域请求

use axum::{
    http::{header, Method},
    routing::MethodRouter,
    Router,
};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

/// 创建 CORS 中间件层
pub fn cors_layer() -> CorsLayer {
    let cors_config = crate::config::Cors::default();

    // 如果启用 CORS
    if cors_config.enabled {
        let allowed_origins: Vec<&str> = cors_config
            .allowed_origins
            .iter()
            .map(|s| s.as_str())
            .collect();

        let allow_origin = if allowed_origins.contains(&"*") {
            AllowOrigin::any()
        } else {
            AllowOrigin::list(allowed_origins)
        };

        let allowed_methods: Vec<Method> = cors_config
            .allowed_methods
            .iter()
            .filter_map(|m| m.parse().ok())
            .collect();

        let allowed_headers: Vec<header::HeaderName> = cors_config
            .allowed_headers
            .iter()
            .filter_map(|h| h.parse().ok())
            .collect();

        CorsLayer::new()
            .allow_origin(allow_origin)
            .allow_methods(allowed_methods)
            .allow_headers(allowed_headers)
            .expose_headers(Any)
            .allow_credentials(cors_config.allow_credentials)
            .max_age(std::time::Duration::from_secs(cors_config.max_age))
    } else {
        // 如果禁用 CORS，返回一个空的 CorsLayer
        CorsLayer::new()
    }
}

/// 为特定路由添加 CORS 中间件的辅助函数
pub fn add_cors_to_router(router: Router) -> Router {
    router.layer(cors_layer())
}
