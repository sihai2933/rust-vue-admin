//! Rust Vue Admin 核心库
//! 提供所有模块的公共接口

pub mod api;
pub mod config;
pub mod core;
pub mod initialize;
pub mod middleware;
pub mod model;
pub mod router;
pub mod service;
pub mod utils;

// Re-export commonly used types
pub use config::CONFIG;
