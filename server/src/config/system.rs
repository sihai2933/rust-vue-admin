//! 系统配置

use serde::{Deserialize, Serialize};

/// 系统配置
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct System {
    /// 服务器监听地址
    pub address: String,
    /// 是否调试模式
    pub debug: bool,
    /// 运行环境
    pub environment: String,
    /// 数据库类型
    pub db_type: String,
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
