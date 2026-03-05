//! 统一响应格式
//! 与 gin-vue-admin 前端兼容的响应结构

use axum::{
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

/// 统一响应结构
/// 与 gin-vue-admin 前端约定的格式完全兼容
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct R<T> {
    /// 状态码: 0 成功, 7 失败
    pub code: u32,
    /// 响应消息
    pub msg: String,
    /// 响应数据
    pub data: Option<T>,
}

impl<T> R<T> {
    /// 成功响应
    pub fn success(data: T) -> Self {
        Self {
            code: 0,
            msg: "操作成功".to_string(),
            data: Some(data),
        }
    }

    /// 失败响应
    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            code: 7,
            msg: msg.into(),
            data: None,
        }
    }

    /// 自定义错误码响应
    pub fn with_code(code: u32, msg: impl Into<String>, data: Option<T>) -> Self {
        Self {
            code,
            msg: msg.into(),
            data,
        }
    }
}

/// 分页响应结构
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResult<T> {
    /// 数据列表
    pub list: Vec<T>,
    /// 总数
    pub total: u64,
    /// 当前页
    pub page: u32,
    /// 每页大小
    pub page_size: u32,
}

impl<T> PageResult<T> {
    /// 创建分页结果
    pub fn new(list: Vec<T>, total: u64, page: u32, page_size: u32) -> Self {
        Self {
            list,
            total,
            page,
            page_size,
        }
    }
}

/// 实现 IntoResponse 以支持 axum
impl<T: Serialize> IntoResponse for R<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

/// 成功响应的便捷函数
pub fn success<T: Serialize>(data: T) -> R<T> {
    R::success(data)
}

/// 失败响应的便捷函数
pub fn error<T: Serialize>(msg: impl Into<String>) -> R<T> {
    R::error(msg)
}
