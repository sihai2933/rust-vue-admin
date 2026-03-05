//! Redis 配置

use serde::{Deserialize, Serialize};

/// Redis 配置
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Redis {
    /// Redis 主机地址
    pub host: String,
    /// Redis 端口
    pub port: u16,
    /// Redis 密码
    pub password: String,
    /// Redis 数据库编号
    pub db: i32,
    /// 连接池大小
    pub pool_size: u32,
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
