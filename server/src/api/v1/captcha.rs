//! 验证码 API
//! 生成和验证验证码

use axum::{extract::State, Json};
use base64::{engine::general_purpose::STANDARD, Engine};
use captcha::{Captcha, Noise, Math};
use uuid::Uuid;

use crate::{
    core::{error::AppError, AppState, R},
    model::response::CaptchaResponse,
};

/// 获取验证码
/// GET /api/v1/captcha
pub async fn get_captcha(
    State(state): State<AppState>,
) -> Result<R<CaptchaResponse>, AppError> {
    // 1. 生成验证码
    let mut captcha = Captcha::new();
    captcha
        .add_char(4)
        .height(40)
        .width(120)
        .noise(Noise::Low)
        .apply_options(Default::default());

    // 2. 生成验证码 ID
    let captcha_id = Uuid::new_v4().to_string();

    // 3. 获取验证码图片
    let captcha_image = captcha.image_base64();

    // 4. 保存验证码到 Redis (有效期 5 分钟)
    let redis = state.redis.read().await;
    let key = format!("captcha:{}", captcha_id);
    let _ = redis.set_ex(
        key,
        captcha.chars().as_str(),
        300, // 5 分钟
    );
    drop(redis);

    // 5. 返回验证码
    Ok(R::success(CaptchaResponse {
        captcha_id,
        captcha_image: format!("data:image/png;base64,{}", captcha_image),
    }))
}

/// 验证验证码
/// POST /api/v1/captcha/verify
pub async fn verify_captcha(
    State(state): State<AppState>,
    Json(req): Json<VerifyCaptchaRequest>,
) -> Result<R<bool>, AppError> {
    // 1. 从 Redis 获取验证码
    let redis = state.redis.read().await;
    let key = format!("captcha:{}", req.captcha_id);

    let stored_captcha: Option<String> = redis.get(key).await?;

    // 2. 删除已使用的验证码
    let _ = redis.del(key).await;
    drop(redis);

    // 3. 验证
    match stored_captcha {
        Some(c) if c.to_lowercase() == req.captcha_code.to_lowercase() => {
            Ok(R::success(true))
        }
        _ => Ok(R::success(false)),
    }
}

/// 验证验证码请求
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyCaptchaRequest {
    pub captcha_id: String,
    pub captcha_code: String,
}
