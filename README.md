# Rust Vue Admin

基于 Vite + Vue3 + Rust (Axum) 的全栈后台管理系统。

## 项目介绍

Rust Vue Admin 是对 [gin-vue-admin](https://github.com/flipped-aurora/gin-vue-admin) 项目的 Rust 后端重构版本。
采用 Rust 生态中最成熟的技术栈，提供高性能、内存安全的 Web 后端服务。

## 技术栈

### 前端

- Vue 3
- Vite
- Element Plus
- Pinia
- Vue Router

### 后端 (Rust)

- **Web 框架**: Axum
- **ORM**: SeaORM
- **权限控制**: Casbin
- **数据库**: MySQL
- **缓存**: Redis
- **配置管理**: Config + YAML
- **日志**: Tracing
- **JWT**: Jsonwebtoken

## 项目结构

```
rust-vue-admin/
├── server/                 # Rust 后端
│   ├── src/
│   │   ├── api/            # API 处理器
│   │   ├── config/         # 配置管理
│   │   ├── core/           # 核心模块
│   │   ├── initialize/     # 初始化
│   │   ├── middleware/     # 中间件
│   │   ├── model/         # 数据模型
│   │   ├── router/        # 路由
│   │   ├── service/       # 业务逻辑
│   │   ├── utils/         # 工具函数
│   │   ├── main.rs        # 入口
│   │   └── lib.rs         # 库
│   ├── config/            # 配置文件
│   │   ├── config.yaml    # 主配置
│   │   ├── rbac_model.conf # Casbin 模型
│   │   └── policy.csv     # 权限策略
│   └── Cargo.toml         # 依赖
├── web/                   # Vue 前端
│   ├── src/              # 前端源码
│   ├── .env.development  # 开发配置
│   └── .env.production   # 生产配置
└── README.md
```

## 功能特性

- ✅ JWT 认证
- ✅ RBAC 权限控制
- ✅ 动态菜单
- ✅ 验证码
- ✅ 用户管理
- ✅ 角色管理
- ✅ 菜单管理
- ✅ 操作日志

## 快速开始

### 前置要求

- Rust 1.70+
- Node.js 16+
- MySQL 5.7+
- Redis 6.0+

### 后端启动

```bash
cd server

# 配置数据库和 Redis
# 编辑 config.yaml 文件

# 编译并运行
cargo run
```

### 前端启动

```bash
cd web

# 安装依赖
npm install

# 启动开发服务器
npm run dev
```

### 访问

- 前端: http://localhost:5173
- 后端: http://localhost:8080

## API 文档

### 认证接口

| 方法 | 路径 | 描述 |
|------|------|------|
| POST | /api/v1/login | 用户登录 |
| POST | /api/v1/register | 用户注册 |
| POST | /api/v1/logout | 用户登出 |
| GET | /api/v1/captcha | 获取验证码 |

### 用户接口

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | /api/v1/user/info | 获取用户信息 |
| GET | /api/v1/user/list | 获取用户列表 |
| POST | /api/v1/user | 创建用户 |
| PUT | /api/v1/user/:id | 更新用户 |
| DELETE | /api/v1/user/:id | 删除用户 |

### 菜单接口

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | /api/v1/menu/list | 获取菜单列表 |
| GET | /api/v1/menu/tree | 获取菜单树 |

### 角色接口

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | /api/v1/authority/list | 获取角色列表 |
| POST | /api/v1/authority | 创建角色 |
| PUT | /api/v1/authority/:id | 更新角色 |
| DELETE | /api/v1/authority/:id | 删除角色 |

## 配置说明

### config.yaml

```yaml
jwt:
  signing-key: "your-secret-key"
  expiration: 1440  # 分钟

redis:
  host: "127.0.0.1"
  port: 6379

database:
  type: "mysql"
  mysql:
    host: "127.0.0.1"
    port: 3306
    user: "root"
    password: "password"
    database: "gin-vue-admin"

system:
  address: "0.0.0.0:8080"
```

## 响应格式

与 gin-vue-admin 前端完全兼容：

```json
{
  "code": 0,
  "msg": "操作成功",
  "data": {}
}
```

## 开发计划

- [ ] 完善数据库操作
- [ ] 添加单元测试
- [ ] 添加 Docker 支持
- [ ] 优化性能

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

MIT License
