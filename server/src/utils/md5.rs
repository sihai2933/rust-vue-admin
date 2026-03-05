//! MD5 工具

/// 计算 MD5
pub fn md5(input: &str) -> String {
    use md5::{Md5, Digest};
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 计算 MD5 (32位小写)
pub fn md5_32(input: &str) -> String {
    md5(input)
}

/// 计算 MD5 (32位大写)
pub fn md5_32_upper(input: &str) -> String {
    md5(input).to_uppercase()
}
