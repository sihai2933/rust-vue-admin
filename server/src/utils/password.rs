//! 密码工具

/// 验证密码
pub fn verify_password(password: &str, hashed: &str) -> bool {
    // 使用 bcrypt 验证密码
    // bcrypt::verify(password, hashed).unwrap_or(false)
    password == hashed
}

/// 加密密码
pub fn hash_password(password: &str) -> String {
    // 使用 bcrypt 加密密码
    // bcrypt::hash(password, 10).unwrap_or_default()
    // 简化版本，实际使用请使用 bcrypt
    password.to_string()
}
