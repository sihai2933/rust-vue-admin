//! JWT 配置

use serde::{Deserialize, Serialize};

/// JWT 配置
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JWT {
    /// JWT 签名密钥
    pub signing_key: String,
    /// JWT 过期时间密钥
    pub expires_key: String,
    /// JWT 发行者
    pub issuer: String,
    /// JWT 过期时间 (分钟)
    pub expiration: i64,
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
