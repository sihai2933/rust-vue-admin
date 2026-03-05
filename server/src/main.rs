//! Rust Vue Admin 主入口文件
//! 基于 Axum 框架的高性能 Rust 后端服务

#![allow(clippy::derive_hash_xor_eq)]

use std::net::SocketAddr;
use std::str::FromStr;

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use rust_vue_admin::{
    config::CONFIG,
    core::{app_state::AppState, truster::TrustedProxies},
    middleware::{
        casbin_middleware::CasbinMes,
        cors_middleware::cors_layer,
        jwt_middleware::JwtMiddleware,
        log_middleware::LogMiddleware,
    },
    router::create_router,
};
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// 程序入口点
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 初始化日志系统
    init_logging()?;

    // 2. 打印启动banner
    print_banner();

    // 3. 初始化数据库连接
    let db = rust_vue_admin::initialize::init_database().await?;

    // 4. 初始化 Redis 连接
    let redis = rust_vue_admin::initialize::init_redis().await?;

    // 5. 初始化 Casbin 权限管理器
    let casbin = rust_vue_admin::initialize::init_casbin().await?;

    // 6. 创建应用状态
    let app_state = AppState::new(db, redis, casbin);

    // 7. 创建路由
    let app = create_router(app_state).await?;

    // 8. 启动服务器
    let addr = SocketAddr::from_str(&CONFIG.system.address)?;
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("🚀 服务器启动成功: http://{}", addr);
    tracing::info!("📚 Swagger 文档: http://{}/swagger", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

/// 初始化日志系统
fn init_logging() -> anyhow::Result<()> {
    // 创建日志目录
    let log_dir = std::path::Path::new(&CONFIG.zap.log_dir);
    std::fs::create_dir_all(log_dir)?;

    // 创建文件 appender
    let file_appender = tracing_appender::rolling::daily(&CONFIG.zap.log_dir, "rust-vue-admin.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    // 初始化 tracing subscriber
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_vue_admin=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(non_blocking))
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stdout))
        .init();

    // 将 guard 保存为全局 static，确保日志写入
    std::mem::forget(_guard);

    Ok(())
}

/// 打印启动 banner
fn print_banner() {
    println!(
        r#"
    ██████╗  ██████╗  ██████╗ ████████╗    ██████╗ ██╗   ██╗██╗     ███████╗███████╗
    ██╔══██╗██╔═══██╗██╔═══██╗╚══██╔══╝    ██╔══██╗██║   ██║██║     ██╔════╝██╔════╝
    ██████╔╝██║   ██║██║   ██║   ██║       ██████╔╝██║   ██║██║     ███████╗█████╗
    ██╔══██╗██║   ██║██║   ██║   ██║       ██╔══██╗██║   ██║██║     ╚════██║██╔══╝
    ██║  ██║╚██████╔╝╚██████╔╝   ██║       ██║  ██║╚██████╔╝███████╗███████║███████╗
    ╚═╝  ╚═╝ ╚═════╝  ╚═════╝    ╚═╝       ╚═╝  ╚═╝ ╚═════╝ ╚══════╝╚══════╝╚══════╝

    ⚡ 基于 Axum + Vue3 的全栈管理框架 (Rust 版)
    🌐 https://github.com/flipped-aurora/rust-vue-admin
    "#
    );
}
