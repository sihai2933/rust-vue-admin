#!/bin/bash
# 部署脚本

set -e

echo "🚀 开始部署 Rust Vue Admin..."

# 1. 构建 Rust 后端
echo "📦 构建 Rust 后端..."
cd server
cargo build --release
cd ..

# 2. 安装前端依赖并构建
echo "📦 构建前端..."
cd web
npm install
npm run build
cd ..

echo "✅ 构建完成!"
echo ""
echo "运行以下命令启动服务:"
echo "  cd server && cargo run"
echo ""
echo "或使用 Docker:"
echo "  docker-compose up -d"
