# Rust 后端 Dockerfile

# 构建阶段
FROM rust:1.75 as builder

WORKDIR /app

# 复制依赖文件
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# 下载依赖
RUN cargo fetch

# 构建
RUN cargo build --release

# 运行阶段
FROM debian:bookworm-slim

WORKDIR /app

# 安装运行时依赖
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

# 复制构建产物
COPY --from=builder /app/target/release/rust-vue-admin .

# 复制配置文件
COPY config.yaml ./
COPY config/ ./config/

# 创建日志目录
RUN mkdir -p logs

# 暴露端口
EXPOSE 8080

# 启动命令
CMD ["./rust-vue-admin"]
