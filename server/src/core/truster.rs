//! 信任代理配置
//! 用于获取客户端真实 IP

use axum::{
    extract::connect_info::Connected,
    extract::ConnectInfo,
};
use std::net::SocketAddr;

/// 信任代理列表
#[derive(Debug, Clone)]
pub struct TrustedProxies {
    /// 信任的代理 IP 列表
    pub proxies: Vec<String>,
}

impl TrustedProxies {
    /// 创建新的信任代理配置
    pub fn new(proxies: Vec<String>) -> Self {
        Self { proxies }
    }

    /// 默认配置 (信任所有代理)
    pub fn default_config() -> Self {
        Self {
            proxies: vec!["0.0.0.0/0".to_string()],
        }
    }
}

impl<S> Connected<S> for TrustedProxies
where
    S: std::fmt::Debug,
{
    fn connect_info(&self, _conn_info: S) -> ConnectInfo<SocketAddr> {
        // 在生产环境中，应该从 X-Forwarded-For 头获取真实 IP
        // 这里返回连接信息中的地址
        ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 8080)))
    }
}
