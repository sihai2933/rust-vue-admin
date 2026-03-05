//! 验证码响应结构

use serde::{Deserialize, Serialize};

/// 验证码响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptchaResponse {
    /// 验证码 ID
    pub captcha_id: String,
    /// 验证码图片 (Base64)
    pub captcha_image: String,
}

/// 验证码配置响应
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptchaConfigResponse {
    /// 是否启用验证码
    pub enabled: bool,
    /// 验证码长度
    pub length: u32,
    /// 验证码宽度
    pub width: u32,
    /// 验证码高度
    pub height: u32,
}
