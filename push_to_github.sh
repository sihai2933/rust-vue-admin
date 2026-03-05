#!/bin/bash
# 推送到 GitHub 脚本

set -e

echo "🚀 准备推送到 GitHub..."

# 初始化 Git 仓库 (如果尚未初始化)
if [ ! -d ".git" ]; then
    echo "📂 初始化 Git 仓库..."
    git init
fi

# 配置 Git 用户
echo "⚙️ 配置 Git..."
git config user.name "Rust Vue Admin"
git config user.email "86743794@qq.com"

# 添加所有文件
echo "📦 添加文件到 Git..."
git add -A

# 提交
echo "💾 提交代码..."
git commit -m "feat: 初始化 Rust Vue Admin 项目

- 使用 Rust Axum 框架重构后端
- 保持与 gin-vue-admin 前端的兼容性
- 实现 JWT 认证和 Casbin 权限控制
- 包含完整的 API 接口和中间件"

# 添加远程仓库
echo "🔗 添加远程仓库..."
# 注意: 请将下面的 URL 替换为您实际的 GitHub 仓库地址
# 例如: git remote add origin https://github.com/yourusername/rust-vue-admin.git

echo ""
echo "✅ 准备完成!"
echo ""
echo "请执行以下命令推送到 GitHub:"
echo ""
echo "  1. 如果还没有创建 GitHub 仓库，请先在 GitHub 上创建"
echo "  2. 运行以下命令添加远程仓库:"
echo "     git remote add origin https://github.com/YOUR_USERNAME/rust-vue-admin.git"
echo "  3. 推送到 GitHub:"
echo "     git push -u origin main"
echo ""
echo "或者您可以使用 GitHub CLI:"
echo "  gh repo create rust-vue-admin --public --source=. --push"
echo ""
