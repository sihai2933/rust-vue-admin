//! 角色管理请求参数

use serde::{Deserialize, Serialize};

/// 角色信息请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityInfoRequest {
    /// 角色 ID
    pub authority_id: String,
}

/// 添加角色请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddAuthorityRequest {
    /// 角色名称
    pub authority_name: String,
    /// 角色标识
    pub authority_id: String,
    /// 父角色 ID
    pub parent_id: Option<String>,
    /// 角色描述
    pub description: Option<String>,
    /// 排序
    pub sort: Option<i32>,
}

/// 更新角色请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAuthorityRequest {
    /// 角色 ID
    pub authority_id: String,
    /// 角色名称
    pub authority_name: Option<String>,
    /// 角色描述
    pub description: Option<String>,
    /// 排序
    pub sort: Option<i32>,
}

/// 删除角色请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteAuthorityRequest {
    /// 角色 ID
    pub authority_id: String,
}

/// 设置角色菜单请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetAuthorityMenuRequest {
    /// 角色 ID
    pub authority_id: String,
    /// 菜单 ID 列表
    pub menu_ids: Vec<String>,
}

/// 设置角色 API 权限请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetAuthorityApiRequest {
    /// 角色 ID
    pub authority_id: String,
    /// API 路径列表
    pub api_paths: Vec<String>,
}

/// 角色列表查询请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityListRequest {
    /// 关键词 (角色名称)
    pub keyword: Option<String>,
    /// 父角色 ID
    pub parent_id: Option<String>,
    /// 页码
    pub page: Option<u32>,
    /// 每页大小
    pub page_size: Option<u32>,
}
