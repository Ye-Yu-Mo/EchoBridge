# syntax=docker/dockerfile:1

#############################################
# Frontend build stage
#############################################
FROM node:20-bullseye AS frontend-builder
WORKDIR /app/frontend

# 依赖层（最大化缓存）
COPY frontend/package*.json ./
RUN --mount=type=cache,target=/root/.npm npm ci

# 源码与构建
COPY frontend/ .
ARG VITE_API_URL=http://localhost:20000
ARG VITE_WS_URL=ws://localhost:20000
ENV VITE_API_URL=$VITE_API_URL \
    VITE_WS_URL=$VITE_WS_URL
RUN npm run build

#############################################
# Backend build stage  (stable apt + bundled sqlite)
#############################################
FROM rust:1.82-bookworm AS backend-builder
WORKDIR /app/backend

# 固定源并安装最小原生依赖（OpenSSL、pkg-config、git）
RUN set -eux; \
    printf '%s\n' \
      'deb http://deb.debian.org/debian bookworm main' \
      'deb http://security.debian.org/debian-security bookworm-security main' \
      'deb http://deb.debian.org/debian bookworm-updates main' \
      > /etc/apt/sources.list; \
    apt-get update -o Acquire::Retries=5 -o Acquire::http::Timeout=30; \
    apt-get install -y --no-install-recommends \
      pkg-config \
      libssl-dev \
      ca-certificates \
      git \
    ; \
    rm -rf /var/lib/apt/lists/*

# 关键：让 libsqlite3-sys 使用内置源码编译，避免系统缺 sqlite3 头文件/库导致的 101
ENV LIBSQLITE3_SYS_BUNDLED=1
# 如需强制禁用默认的系统探测，也可： ENV SQLITE3_LIB_DIR=/nonexistent

# 预热依赖缓存（占位 main）
COPY backend/Cargo.toml backend/Cargo.lock ./
RUN mkdir -p src && printf 'fn main() {}\n' > src/main.rs && cargo build --release || true

# 正式源码与构建（锁定 Cargo.lock，详细日志，缓存）
COPY backend/src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/backend/target \
    cargo build --release -vv --locked

#############################################
# Runtime stage
#############################################
FROM python:3.11-bookworm AS runtime
WORKDIR /app

ENV BACKEND_PORT=20000 \
    WHISPER_PORT=20001 \
    DATABASE_URL=sqlite:////app/data/echobridge.db \
    PYTHONUNBUFFERED=1 \
    DEBIAN_FRONTEND=noninteractive

# 运行所需系统依赖：
# - ffmpeg 给 whisper
# - libssl3 供后端动态链接到 OpenSSL
# - dumb-init 充当 PID 1
RUN set -eux; \
    apt-get update -o Acquire::Retries=5 -o Acquire::http::Timeout=30; \
    apt-get install -y --no-install-recommends \
      ffmpeg \
      ca-certificates \
      libssl3 \
      dumb-init \
    ; \
    rm -rf /var/lib/apt/lists/*

# 目录
RUN mkdir -p /app/data /app/tmp/audio

# 拷贝后端与前端产物
COPY --from=backend-builder /app/backend/target/release/echobridge-backend /app/backend/echobridge-backend
COPY --from=frontend-builder /app/frontend/dist /app/frontend/dist

# Whisper 服务与依赖（如有 requirements.txt，可改为 -r 安装）
COPY whisper-service /app/whisper-service
RUN pip install --no-cache-dir flask openai-whisper

# 入口脚本（确保脚本内部最后用 exec 交接信号）
COPY docker-entrypoint.sh /app/docker-entrypoint.sh
RUN chmod +x /app/docker-entrypoint.sh

# 非 root 账号
RUN useradd -m -u 10001 appuser && chown -R appuser:appuser /app
USER appuser

# 实际对外端口（前端静态文件由后端/代理提供，无需 5173）
EXPOSE 20000 20001

# 用 dumb-init 处理信号/僵尸进程
ENTRYPOINT ["/usr/bin/dumb-init", "--"]
CMD ["/app/docker-entrypoint.sh"]
