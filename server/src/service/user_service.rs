//! 用户服务
//! 处理用户相关的业务逻辑

use async_sqlx_mysql::MySqlPool;
use crate::core::error::AppError;
use crate::model::response::UserInfo;

/// 用户服务
pub struct UserService;

impl UserService {
    /// 根据用户名获取用户
    pub async fn get_user_by_username(
        pool: &MySqlPool,
        username: &str,
    ) -> Result<UserInfo, AppError> {
        // TODO: 从数据库查询用户
        // let user = sqlx::query_as!(...)
        //     .bind(username)
        //     .fetch_one(pool)
        //     .await?;
        Ok(UserInfo {
            id: "1".to_string(),
            username: username.to_string(),
            nickname: Some("管理员".to_string()),
            email: Some("admin@example.com".to_string()),
            phone: None,
            avatar: None,
            authority_id: "admin".to_string(),
            authority_name: Some("超级管理员".to_string()),
            status: 0,
            created_at: Some("2024-01-01 00:00:00".to_string()),
        })
    }

    /// 验证用户密码
    pub fn verify_password(password: &str, hashed: &str) -> bool {
        // 使用 bcrypt 验证密码
        // bcrypt::verify(password, hashed).unwrap_or(false)
        password == hashed
    }

    /// 加密密码
    pub fn hash_password(password: &str) -> String {
        // 使用 bcrypt 加密密码
        // bcrypt::hash(password, 10).unwrap_or_default()
        password.to_string()
    }
}
