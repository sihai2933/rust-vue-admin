//! 应用状态管理
//! 包含数据库连接、Redis 连接、Casbin 权限管理器等

use std::sync::Arc;

use async_sqlx_mysql::MySqlPool;
use casbin::Enforcer;
use redis::AsyncCommands;
use tokio::sync::RwLock;

/// 应用状态
/// 包含所有全局共享的资源
pub struct AppState {
    /// MySQL 数据库连接池
    pub db: MySqlPool,
    /// Redis 异步连接池
    pub redis: Arc<RwLock<redis::aio::ConnectionManager>>,
    /// Casbin 权限管理器
    pub casbin: Arc<RwLock<Enforcer>>,
}

impl AppState {
    /// 创建新的应用状态
    pub fn new(
        db: MySqlPool,
        redis: redis::aio::ConnectionManager,
        casbin: Enforcer,
    ) -> Self {
        Self {
            db,
            redis: Arc::new(RwLock::new(redis)),
            casbin: Arc::new(RwLock::new(casbin)),
        }
    }

    /// 获取数据库连接池
    pub fn get_db(&self) -> &MySqlPool {
        &self.db
    }

    /// 获取 Redis 连接 (异步)
    pub async fn get_redis(&self) -> redis::aio::ConnectionManager {
        self.redis.read().await.clone()
    }

    /// 获取 Casbin 权限管理器 (异步)
    pub async fn get_casbin(&self) -> Enforcer {
        self.casbin.read().await.clone()
    }
}

/// 扩展 AppState 以支持更多功能
impl AppState {
    /// 检查用户是否在线 (通过 Redis)
    pub async fn check_user_online(&self, user_id: &str) -> bool {
        let redis = self.redis.read().await;
        let key = format!("user:online:{}", user_id);
        redis.exists(key).await.unwrap_or(false)
    }

    /// 设置用户在线状态
    pub async fn set_user_online(&self, user_id: &str, token: &str, expire: i64) -> bool {
        let redis = self.redis.read().await;
        let key = format!("user:online:{}", user_id);
        redis
            .set_ex(key, token, expire as usize)
            .await
            .is_ok()
    }

    /// 删除用户在线状态
    pub async fn del_user_online(&self, user_id: &str) -> bool {
        let redis = self.redis.read().await;
        let key = format!("user:online:{}", user_id);
        redis.del(key).await.is_ok()
    }
}
