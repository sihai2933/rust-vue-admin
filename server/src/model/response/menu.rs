//! 菜单管理响应结构

use serde::{Deserialize, Serialize};

/// 菜单信息
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MenuInfo {
    /// 菜单 ID
    pub id: String,
    /// 菜单名称
    pub menu_name: String,
    /// 菜单类型 (1: 目录, 2: 菜单, 3: 按钮)
    pub menu_type: u8,
    /// 路由路径
    pub path: Option<String>,
    /// 组件路径
    pub component: Option<String>,
    /// 父菜单 ID
    pub parent_id: Option<String>,
    /// 排序
    pub sort: i32,
    /// 是否隐藏
    pub hidden: bool,
    /// 是否总是显示
    pub always_show: bool,
    /// 页面图标
    pub icon: Option<String>,
    /// 是否缓存
    pub keep_alive: bool,
    /// 是否显示
    pub show: bool,
    /// 权限标识
    pub permission: Option<String>,
    /// 创建时间
    pub created_at: Option<String>,
}

/// 菜单树节点 (用于前端动态路由)
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MenuTreeNode {
    /// 菜单 ID
    pub id: String,
    /// 菜单名称
    pub name: String,
    /// 路由路径
    pub path: Option<String>,
    /// 组件路径
    pub component: Option<String>,
    /// 菜单类型
    pub menu_type: u8,
    /// 页面图标
    pub icon: Option<String>,
    /// 是否隐藏
    pub hidden: bool,
    /// 是否缓存
    pub keep_alive: bool,
    /// 是否总是显示
    pub always_show: bool,
    /// 是否显示
    pub show: bool,
    /// 权限标识
    pub permission: Option<String>,
    /// 子菜单
    pub children: Vec<MenuTreeNode>,
}

/// 角色菜单响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityMenuResponse {
    /// 角色 ID
    pub authority_id: String,
    /// 菜单树
    pub menus: Vec<MenuTreeNode>,
}
