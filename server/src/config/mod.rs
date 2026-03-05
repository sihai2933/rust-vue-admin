//! 配置管理模块
//! 使用 Config crate 加载 YAML 配置文件

pub mod config;
pub mod jwt;
pub mod redis;
pub mod system;

pub use config::Config;
pub use config::CONFIG;
