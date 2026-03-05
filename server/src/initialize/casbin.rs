//! Casbin 权限管理器初始化
//! 初始化基于 RBAC 的权限控制

use casbin::{Enforcer, MgmtApi};
use tracing::info;

/// 初始化 Casbin 权限管理器
pub async fn init_casbin() -> Result<Enforcer, casbin::error::Error> {
    let casbin_config = crate::config::CasbinConfig::default();

    info!("正在初始化 Casbin 权限管理器...");

    // 使用模型文件创建 Enforcer
    // 模型文件定义 RBAC 权限模型
    let mut enforcer = Enforcer::new(&casbin_config.model_path).await?;

    // 如果存在策略文件，加载它
    if std::path::Path::new(&casbin_config.policy_path).exists() {
        enforcer
            .addPolicies_from_csv_file(&casbin_config.policy_path)
            .await?;
    }

    // 添加默认管理员角色策略 (如果不存在)
    let _ = add_default_policies(&mut enforcer).await;

    info!("✅ Casbin 权限管理器初始化成功!");

    Ok(enforcer)
}

/// 添加默认权限策略
async fn add_default_policies(enforcer: &mut Enforcer) -> Result<(), casbin::error::Error> {
    // 检查是否已有策略
    let policies = enforcer.get_policy();
    if policies.is_empty() {
        // 添加默认管理员权限
        // 格式: (角色, 路径, 方法)
        enforcer
            .add_policy(vec!["admin", "/api/v1/*", "GET"])
            .await?;
        enforcer
            .add_policy(vec!["admin", "/api/v1/*", "POST"])
            .await?;
        enforcer
            .add_policy(vec!["admin", "/api/v1/*", "PUT"])
            .await?;
        enforcer
            .add_policy(vec!["admin", "/api/v1/*", "DELETE"])
            .await?;

        // 添加默认用户权限
        enforcer
            .add_policy(vec!["user", "/api/v1/user/info", "GET"])
            .await?;
    }

    Ok(())
}

/// 创建 Casbin Enforcer (用于测试)
pub async fn create_enforcer() -> Result<Enforcer, casbin::error::Error> {
    // 使用内存模型
    let enforcer = Enforcer::new(r#"..\config\rbac_model.conf"#).await?;
    Ok(enforcer)
}
