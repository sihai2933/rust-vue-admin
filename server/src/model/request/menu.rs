//! 菜单管理请求参数

use serde::{Deserialize, Serialize};

/// 菜单信息请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuInfoRequest {
    /// 菜单 ID
    pub id: String,
}

/// 菜单树查询请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuTreeRequest {
    /// 角色 ID
    pub authority_id: Option<String>,
}

/// 添加菜单请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddMenuRequest {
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
    pub sort: Option<i32>,
    /// 是否隐藏
    pub hidden: Option<bool>,
    /// 是否总是显示
    pub always_show: Option<bool>,
    /// 页面图标
    pub icon: Option<String>,
    /// 是否缓存
    pub keep_alive: Option<bool>,
    /// 是否总是启用
    pub show: Option<bool>,
}

/// 更新菜单请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMenuRequest {
    /// 菜单 ID
    pub id: String,
    /// 菜单名称
    pub menu_name: Option<String>,
    /// 菜单类型
    pub menu_type: Option<u8>,
    /// 路由路径
    pub path: Option<String>,
    /// 组件路径
    pub component: Option<String>,
    /// 父菜单 ID
    pub parent_id: Option<String>,
    /// 排序
    pub sort: Option<i32>,
    /// 是否隐藏
    pub hidden: Option<bool>,
    /// 是否总是显示
    pub always_show: Option<bool>,
    /// 页面图标
    pub icon: Option<String>,
    /// 是否缓存
    pub keep_alive: Option<bool>,
    /// 是否显示
    pub show: Option<bool>,
}

/// 删除菜单请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteMenuRequest {
    /// 菜单 ID
    pub id: String,
}
