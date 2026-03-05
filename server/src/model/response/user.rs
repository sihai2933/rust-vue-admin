//! 用户管理响应结构

use serde::{Deserialize, Serialize};

/// 登录响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    /// 用户信息
    pub user: UserInfo,
    /// JWT Token
    pub token: String,
    /// 过期时间
    pub expires_at: i64,
}

/// 用户信息
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserInfo {
    /// 用户 ID
    pub id: String,
    /// 用户名
    pub username: String,
    /// 昵称
    pub nickname: Option<String>,
    /// 邮箱
    pub email: Option<String>,
    /// 手机号
    pub phone: Option<String>,
    /// 头像
    pub avatar: Option<String>,
    /// 角色 ID
    pub authority_id: String,
    /// 角色名称
    pub authority_name: Option<String>,
    /// 状态 (0: 正常, 1: 禁用)
    pub status: u8,
    /// 创建时间
    pub created_at: Option<String>,
}

/// 用户列表项
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserListItem {
    /// 用户 ID
    pub id: String,
    /// 用户名
    pub username: String,
    /// 昵称
    pub nickname: Option<String>,
    /// 邮箱
    pub email: Option<String>,
    /// 手机号
    pub phone: Option<String>,
    /// 头像
    pub avatar: Option<String>,
    /// 角色 ID
    pub authority_id: String,
    /// 角色名称
    pub authority_name: Option<String>,
    /// 状态
    pub status: u8,
    /// 创建时间
    pub created_at: Option<String>,
}

/// 分页响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResponse<T> {
    /// 数据列表
    pub list: Vec<T>,
    /// 总数
    pub total: u64,
    /// 当前页
    pub page: u32,
    /// 每页大小
    pub page_size: u32,
}
