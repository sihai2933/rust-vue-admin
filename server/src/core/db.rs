//! 数据库连接管理

use async_sqlx_mysql::MySqlPool;
use async_sqlx_mysql::MySqlPoolOptions;
use sea_orm::DatabaseConnection;

/// 数据库类型
#[derive(Debug, Clone)]
pub enum Database {
    /// MySQL 数据库
    MySQL(MySqlPool),
    /// SeaORM 数据库连接 (可用于迁移)
    SeaORM(DatabaseConnection),
}

impl Database {
    /// 获取 MySQL 连接池
    pub fn as_mysql(&self) -> &MySqlPool {
        match self {
            Database::MySQL(pool) => pool,
            _ => panic!("不是 MySQL 数据库连接"),
        }
    }
}

/// MySQL 数据库配置
#[derive(Debug, Clone)]
pub struct MySqlConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
    pub max_connections: u32,
}

impl MySqlConfig {
    /// 创建 MySQL 连接池
    pub async fn create_pool(&self) -> Result<MySqlPool, sqlx::Error> {
        let url = format!(
            "mysql://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database
        );

        MySqlPoolOptions::new()
            .max_connections(self.max_connections)
            .connect(&url)
            .await
    }
}
