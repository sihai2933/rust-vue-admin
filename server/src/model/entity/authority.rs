//! 角色实体
//! 对应 sys_authority 表

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

/// 角色实体
#[derive(Entity, Clone)]
pub struct Authority {
    /// 角色 ID
    #[column(name = "authority_id", primary_key)]
    pub authority_id: String,
    /// 角色名称
    #[column(name = "authority_name")]
    pub authority_name: String,
    /// 父角色 ID
    #[column(name = "parent_id", nullable)]
    pub parent_id: Option<String>,
    /// 角色描述
    #[column(name = "description", nullable)]
    pub description: Option<String>,
    /// 排序
    #[column(name = "sort")]
    pub sort: i32,
    /// 创建时间
    #[column(name = "created_at")]
    pub created_at: Option<DateTime<Utc>>,
    /// 更新时间
    #[column(name = "updated_at")]
    pub updated_at: Option<DateTime<Utc>>,
}
