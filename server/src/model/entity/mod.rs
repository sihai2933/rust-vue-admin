//! 数据实体模型
//! 对应数据库表结构

// 注意: 实际项目中应使用 SeaORM 从数据库反向工程生成实体
// 这里提供简化版实体定义作为参考

pub mod user;
pub mod menu;
pub mod authority;

pub use user::*;
pub use menu::*;
pub use authority::*;
