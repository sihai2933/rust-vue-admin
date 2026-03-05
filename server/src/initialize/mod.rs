//! 初始化模块
//! 负责数据库、Redis、Casbin 等的初始化

pub mod database;
pub mod redis;
pub mod casbin;

pub use database::init_database;
pub use redis::init_redis;
pub use casbin::init_casbin;
