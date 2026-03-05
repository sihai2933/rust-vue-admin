//! 菜单实体
//! 对应 sys_menu 表

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

/// 菜单实体
#[derive(Entity, Clone)]
pub struct Menu {
    /// 菜单 ID
    #[column(name = "id", primary_key)]
    pub id: String,
    /// 菜单名称
    #[column(name = "menu_name")]
    pub menu_name: String,
    /// 菜单类型 (1: 目录, 2: 菜单, 3: 按钮)
    #[column(name = "menu_type")]
    pub menu_type: i8,
    /// 路由路径
    #[column(name = "path", nullable)]
    pub path: Option<String>,
    /// 组件路径
    #[column(name = "component", nullable)]
    pub component: Option<String>,
    /// 父菜单 ID
    #[column(name = "parent_id", nullable)]
    pub parent_id: Option<String>,
    /// 排序
    #[column(name = "sort")]
    pub sort: i32,
    /// 是否隐藏
    #[column(name = "hidden")]
    pub hidden: i8,
    /// 是否总是显示
    #[column(name = "always_show")]
    pub always_show: i8,
    /// 页面图标
    #[column(name = "icon", nullable)]
    pub icon: Option<String>,
    /// 是否缓存
    #[column(name = "keep_alive")]
    pub keep_alive: i8,
    /// 是否显示
    #[column(name = "show")]
    pub show: i8,
    /// 权限标识
    #[column(name = "permission", nullable)]
    pub permission: Option<String>,
    /// 创建时间
    #[column(name = "created_at")]
    pub created_at: Option<DateTime<Utc>>,
    /// 更新时间
    #[column(name = "updated_at")]
    pub updated_at: Option<DateTime<Utc>>,
}
