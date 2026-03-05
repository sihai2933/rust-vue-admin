//! Redis 初始化
//! 初始化 Redis 连接池

use redis::aio::ConnectionManager;
use redis::AsyncReadCompatExt;
use tracing::info;

/// 初始化 Redis 连接
pub async fn init_redis() -> Result<ConnectionManager, redis::RedisError> {
    let redis_config = crate::config::Redis::default();

    let url = if redis_config.password.is_empty() {
        format!("redis://{}:{}", redis_config.host, redis_config.port)
    } else {
        format!(
            "redis://:{}@{}:{}",
            redis_config.password, redis_config.host, redis_config.port
        )
    };

    info!("正在连接 Redis: {}:{}", redis_config.host, redis_config.port);

    let client = redis::Client::open(url.as_str())?;
    let connection_manager = ConnectionManager::new(client).await?;

    info!("✅ Redis 连接成功!");

    Ok(connection_manager)
}

/// 创建 Redis 连接池
pub async fn create_redis_pool(
    host: &str,
    port: u16,
    password: &str,
    db: i32,
) -> Result<ConnectionManager, redis::RedisError> {
    let url = if password.is_empty() {
        format!("redis://{}:{}", host, port)
    } else {
        format!("redis://:{}@{}:{}", password, host, port)
    };

    let client = redis::Client::open(url.as_str())?;
    let connection_manager = ConnectionManager::new(client).await?;

    Ok(connection_manager)
}
