//! 核心模块
//! 包含应用状态、数据库连接等核心组件

pub mod app_state;
pub mod db;
pub mod error;
pub mod response;
pub mod truster;

pub use app_state::AppState;
pub use db::Database;
pub use error::AppError;
pub use response::R;
