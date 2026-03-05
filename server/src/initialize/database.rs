//! 数据库初始化
//! 初始化 MySQL 连接池

use async_sqlx_mysql::MySqlPool;
use async_sqlx_mysql::MySqlPoolOptions;
use tracing::info;

/// 初始化 MySQL 数据库连接池
pub async fn init_database() -> Result<MySqlPool, sqlx::Error> {
    let db_config = crate::config::Database::default();

    let mysql_config = db_config.mysql;

    let url = format!(
        "mysql://{}:{}@{}:{}/{}?charset=utf8mb4",
        mysql_config.host,
        mysql_config.port,
        mysql_config.user,
        mysql_config.password,
        mysql_config.database
    );

    info!("正在连接数据库: {}:{}", mysql_config.host, mysql_config.port);

    let pool = MySqlPoolOptions::new()
        .max_connections(mysql_config.max_open_conns)
        .min_connections(mysql_config.max_idle_conns)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(&url)
        .await?;

    info!("✅ 数据库连接成功!");

    Ok(pool)
}

/// 测试数据库连接
pub async fn test_connection(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await?;

    tracing::info!("数据库连接测试成功!");
    Ok(())
}
