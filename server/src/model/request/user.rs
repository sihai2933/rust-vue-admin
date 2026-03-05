//! 用户管理请求参数

use serde::{Deserialize, Serialize};

/// 登录请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    /// 用户名
    pub username: String,
    /// 密码 (MD5 加密)
    pub password: String,
    /// 验证码 ID
    pub captcha_id: Option<String>,
    /// 验证码值
    pub captcha_code: Option<String>,
}

/// 注册请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
    /// 确认密码
    pub confirm_password: String,
    /// 昵称
    pub nickname: Option<String>,
    /// 邮箱
    pub email: Option<String>,
    /// 手机号
    pub phone: Option<String>,
}

/// 修改密码请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    /// 旧密码
    pub old_password: String,
    /// 新密码
    pub new_password: String,
    /// 确认新密码
    pub confirm_password: String,
}

/// 用户信息请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInfoRequest {
    /// 用户 ID
    pub id: String,
}

/// 设置用户角色请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetUserAuthorityRequest {
    /// 用户 ID
    pub user_id: String,
    /// 角色 ID
    pub authority_id: String,
}

/// 用户列表查询请求
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserListRequest {
    /// 关键词 (用户名/昵称/手机号)
    pub keyword: Option<String>,
    /// 角色 ID
    pub authority_id: Option<String>,
    /// 页码
    pub page: Option<u32>,
    /// 每页大小
    pub page_size: Option<u32>,
}
