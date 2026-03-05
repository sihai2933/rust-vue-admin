//! 用户实体
//! 对应 sys_user 表

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

/// 用户实体
#[derive(Entity, Clone)]
pub struct User {
    /// 用户 ID (UUID)
    #[column(name = "id", primary_key)]
    pub id: String,
    /// 用户名
    #[column(name = "username", unique)]
    pub username: String,
    /// 密码 (加密存储)
    #[column(name = "password")]
    pub password: String,
    /// 昵称
    #[column(name = "nick_name", nullable)]
    pub nick_name: Option<String>,
    /// 邮箱
    #[column(name = "email", nullable)]
    pub email: Option<String>,
    /// 手机号
    #[column(name = "phone", nullable)]
    pub phone: Option<String>,
    /// 头像
    #[column(name = "avatar", nullable)]
    pub avatar: Option<String>,
    /// 角色 ID
    #[column(name = "authority_id")]
    pub authority_id: String,
    /// 状态 (0: 正常, 1: 禁用)
    #[column(name = "status")]
    pub status: i8,
    /// 是否删除
    #[column(name = "deleted")]
    pub deleted: i8,
    /// 创建时间
    #[column(name = "created_at")]
    pub created_at: Option<DateTime<Utc>>,
    /// 更新时间
    #[column(name = "updated_at")]
    pub updated_at: Option<DateTime<Utc>>,
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
