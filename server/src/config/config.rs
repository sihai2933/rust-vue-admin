//! 全局配置定义
//! 从 config.yaml 加载配置

use config::{Config as ConfigLoader, ConfigBuilder, File, FileFormat};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub mod jwt;
pub mod redis;
pub mod system;

pub use jwt::JWT;
pub use redis::Redis;
pub use system::System;

/// 全局配置结构体
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// JWT 配置
    pub jwt: JWT,
    /// Redis 配置
    pub redis: Redis,
    /// 系统配置
    pub system: System,
    /// 日志配置
    pub zap: Zap,
    /// 数据库配置
    pub database: Database,
    /// Casbin 配置
    pub casbin: CasbinConfig,
    /// 验证码配置
    pub captcha: Captcha,
    /// CORS 配置
    pub cors: Cors,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Zap {
    /// 日志级别
    pub level: String,
    /// 日志目录
    pub log_dir: String,
    /// 日志格式 (json/console)
    pub format: String,
    /// 日志文件前缀
    pub prefix: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Database {
    /// 数据库类型 (mysql/postgres/sqlite)
    pub r#type: String,
    /// MySQL 配置
    pub mysql: MysqlConfig,
    /// PostgreSQL 配置
    pub pgsql: PgsqlConfig,
    /// SQLite 配置
    pub sqlite: SqliteConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MysqlConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
    pub max_idle_conns: u32,
    pub max_open_conns: u32,
    pub conn_max_lifetime: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PgsqlConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SqliteConfig {
    pub path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CasbinConfig {
    /// 模型配置文件路径
    pub model_path: String,
    /// 策略配置文件路径
    pub policy_path: String,
    /// 是否启用
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Captcha {
    /// 验证码长度
    pub length: u32,
    /// 验证码宽度
    pub width: u32,
    /// 验证码高度
    pub height: u32,
    /// 验证码字符数
    pub num_count: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cors {
    /// 是否启用
    pub enabled: bool,
    /// 允许的源
    pub allowed_origins: Vec<String>,
    /// 允许的方法
    pub allowed_methods: Vec<String>,
    /// 允许的头
    pub allowed_headers: Vec<String>,
    /// 暴露的头
    pub exposed_headers: Vec<String>,
    /// 是否允许凭据
    pub allow_credentials: bool,
    /// 最大预检请求缓存时间
    pub max_age: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            jwt: JWT::default(),
            redis: Redis::default(),
            system: System::default(),
            zap: Zap::default(),
            database: Database::default(),
            casbin: CasbinConfig::default(),
            captcha: Captcha::default(),
            cors: Cors::default(),
        }
    }
}

impl Default for JWT {
    fn default() -> Self {
        Self {
            signing_key: "rust-vue-admin-secret-key".to_string(),
            expires_key: "rust-vue-admin-expires-key".to_string(),
            issuer: "rust-vue-admin".to_string(),
            expiration: 1440, // 24 小时
        }
    }
}

impl Default for Redis {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 6379,
            password: "".to_string(),
            db: 0,
            pool_size: 10,
        }
    }
}

impl Default for System {
    fn default() -> Self {
        Self {
            address: "0.0.0.0:8080".to_string(),
            debug: true,
            environment: "development".to_string(),
            db_type: "mysql".to_string(),
        }
    }
}

impl Default for Zap {
    fn default() -> Self {
        Self {
            level: "debug".to_string(),
            log_dir: "logs".to_string(),
            format: "json".to_string(),
            prefix: "rust-vue-admin".to_string(),
        }
    }
}

impl Default for Database {
    fn default() -> Self {
        Self {
            r#type: "mysql".to_string(),
            mysql: MysqlConfig {
                host: "127.0.0.1".to_string(),
                port: 3306,
                user: "root".to_string(),
                password: "password".to_string(),
                database: "gin-vue-admin".to_string(),
                max_idle_conns: 10,
                max_open_conns: 100,
                conn_max_lifetime: 3600,
            },
            pgsql: PgsqlConfig {
                host: "127.0.0.1".to_string(),
                port: 5432,
                user: "postgres".to_string(),
                password: "password".to_string(),
                database: "gin-vue-admin".to_string(),
            },
            sqlite: SqliteConfig {
                path: "data/gin-vue-admin.db".to_string(),
            },
        }
    }
}

impl Default for CasbinConfig {
    fn default() -> Self {
        Self {
            model_path: "config/rbac_model.conf".to_string(),
            policy_path: "config/policy.csv".to_string(),
            enabled: true,
        }
    }
}

impl Default for Captcha {
    fn default() -> Self {
        Self {
            length: 4,
            width: 120,
            height: 40,
            num_count: 4,
        }
    }
}

impl Default for Cors {
    fn default() -> Self {
        Self {
            enabled: true,
            allowed_origins: vec!["*".to_string()],
            allowed_methods: vec![
                "GET".to_string(),
                "POST".to_string(),
                "PUT".to_string(),
                "DELETE".to_string(),
                "OPTIONS".to_string(),
            ],
            allowed_headers: vec!["*".to_string()],
            exposed_headers: vec!["Content-Length".to_string()],
            allow_credentials: true,
            max_age: 86400,
        }
    }
}

/// 全局配置实例 (线程安全)
pub static CONFIG: std::sync::OnceLock<Config> = std::sync::OnceLock::new();

/// 加载配置文件
pub fn init_config(config_path: &str) -> Result<Config, anyhow::Error> {
    let config = ConfigBuilder::new()
        .add_source(File::from(FileFormat::Yaml).path(config_path))
        .build()?
        .try_deserialize()?;

    // 设置全局配置
    let _ = CONFIG.set(config.clone());

    Ok(config)
}

/// 获取全局配置
pub fn get_config() -> &'static Config {
    CONFIG.get().expect("配置未初始化")
}
