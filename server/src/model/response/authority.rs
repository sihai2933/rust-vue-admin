//! 角色管理响应结构

use serde::{Deserialize, Serialize};

/// 角色信息
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityInfo {
    /// 角色 ID
    pub authority_id: String,
    /// 角色名称
    pub authority_name: String,
    /// 父角色 ID
    pub parent_id: Option<String>,
    /// 角色描述
    pub description: Option<String>,
    /// 排序
    pub sort: i32,
    /// 创建时间
    pub created_at: Option<String>,
    /// 更新时间
    pub updated_at: Option<String>,
}

/// 角色列表项
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityListItem {
    /// 角色 ID
    pub authority_id: String,
    /// 角色名称
    pub authority_name: String,
    /// 父角色 ID
    pub parent_id: Option<String>,
    /// 角色描述
    pub description: Option<String>,
    /// 排序
    pub sort: i32,
    /// 创建时间
    pub created_at: Option<String>,
    /// 子角色
    pub children: Vec<AuthorityListItem>,
}

/// 角色权限响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityPermissionsResponse {
    /// 角色 ID
    pub authority_id: String,
    /// 菜单权限
    pub menus: Vec<String>,
    /// API 权限
    pub apis: Vec<String>,
}
