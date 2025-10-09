# EchoBridge

> 实时语音上云，转写 + 翻译 + 双语展示，一条 WebSocket 走到底。

EchoBridge 是一个面向浏览器的实时语音转写工具：前端以 1 秒分片推送音频，Rust/Axum 后端串联 Whisper STT 与可选翻译服务，结果即时回传并写入 SQLite，可随时导出 TXT、DOCX 以及原始音频。

## 项目现状

- ✅ Whisper `base.en` 模型通过独立 Python 服务实时转写
- ✅ Axum 后端处理 WebSocket 双向流并持久化转写结果
- ✅ TXT / DOCX / WebM 下载接口可用
- ✅ `start.sh` 一键拉起 Whisper、后端、前端
- 🚧 规划中：基于 VAD 的分段策略、多语言配置、生产部署脚本

## 功能亮点

- 实时处理：音频片段落地后立即调用 Whisper，几秒内即可收到首条结果（取决于模型与硬件）。
- 可选翻译：内置 Baidu Translation 客户端，未配置凭据时自动回落为原文，流程不中断。
- 持久化：所有任务与分段元数据写入 SQLite，方便检索、审计与导出。
- 导出能力：支持 TXT、DOCX、整段音频下载，满足对外交付或备份需求。
- 开发体验：`start.sh` 负责依赖检查、端口探测与子进程生命周期，Ctrl+C 即可干净退出。

## 架构概览

```
浏览器 (Web Audio)
    │ 1s PCM/WebM 分片
    ▼
Rust / Axum WebSocket 服务
    ├─ WhisperService  →  Python Whisper HTTP (openai-whisper)
    ├─ TranslatorService →  Baidu 翻译 API (可选)
    └─ SeaORM + SQLite
    ▼
React 前端渲染 + 下载接口
```

## 快速开始

### 先决条件

- macOS / Linux（开发环境已在 macOS Sonoma 验证）
- Rust 1.76+（包含 `cargo`）
- Node.js 20+ 与 `npm`
- Python 3.10+，推荐安装 [uv](https://github.com/astral-sh/uv) 以便启动 Whisper 服务
- `ffmpeg`（Whisper 需要音频转码）
- `curl`（`start.sh` 用于健康检查）

### 方式一：一键启动（推荐）

1. 首次运行前安装前端依赖：
   ```bash
   cd frontend && npm install && cd ..
   ```
   Whisper 服务由 `uv run` 自动创建虚拟环境并下载模型，首次运行会耗时较久。
2. 根据需要配置环境变量（见下文《配置》）。
3. 在项目根目录执行：
   ```bash
   ./start.sh
   ```
   脚本会依次启动 Whisper 服务 → Rust 后端（默认 `http://localhost:20000`）→ React 前端（默认 `http://localhost:5173`）。若已在其他地方运行 Whisper，可设置 `START_WHISPER=0` 跳过该步骤。

### 方式二：手动启动

1. 启动 Whisper 服务（默认端口 `20001`）：
   ```bash
   cd whisper-service
   uv run app.py  # 或自行创建 virtualenv 并运行
   ```
   环境变量：`WHISPER_MODEL`（默认 `base.en`）、`PORT`（默认 `20001`）。
2. 配置并启动 Rust 后端：
   ```bash
   cd backend
   cat <<'EOF' > .env
   DATABASE_URL=sqlite:./echobridge.db?mode=rwc
   PORT=20000
   WHISPER_API_URL=http://127.0.0.1:20001
   BAIDU_APPID=
   BAIDU_SECRET=
   EOF
   cargo run
   ```
   将 `BAIDU_APPID`/`BAIDU_SECRET` 填入有效凭据即可启用翻译；留空则自动禁用。
3. 启动前端：
   ```bash
   cd frontend
   echo "VITE_API_URL=http://localhost:20000" > .env.local
   npm run dev -- --host 127.0.0.1 --port 5173
   ```

## 配置

- **Whisper 服务**
  - `PORT`：监听端口，默认 `20001`
  - `WHISPER_MODEL`：模型名称，默认 `base.en`。首次使用会下载到 `~/.cache/whisper`
- **后端（`backend/.env`）**
  - `DATABASE_URL`：默认 `sqlite:./echobridge.db?mode=rwc`
  - `PORT`：Axum 服务端口，默认 `20000`
  - `WHISPER_API_URL`：Whisper HTTP 地址，默认 `http://127.0.0.1:20001`
  - `BAIDU_APPID` / `BAIDU_SECRET`：启用翻译所需，任一缺失则自动禁用
  - 可选：`RUST_LOG=info` 控制日志级别
- **前端（`frontend/.env.local`）**
  - `VITE_API_URL`：后端地址，默认 `http://localhost:20000`

## WebSocket 协议与下载接口

- 客户端发送：
  - 二进制 ArrayBuffer：1 秒音频分片（浏览器自动选择 WebM/OGG/MP4 等容器）
  - 文本 `"end"`：通知后端处理剩余缓冲并关闭任务
- 服务端发送：
  ```json
  {"task_id":"<uuid>","status":"ready"}
  {"status":"processing","bytes":12345}
  {"original_text":"...","translated_text":"...","sequence":0}
  {"status":"completed","task_id":"<uuid>"}
  ```
  当翻译被禁用或出错时，`translated_text` 会回退为原文。
- 下载接口：
  ```
  GET /download/:task_id/txt    # 纯文本
  GET /download/:task_id/docx   # DOCX
  GET /download/:task_id/audio  # 原始 WebM 音频
  ```

## 数据模型

```sql
transcription_tasks (
  id TEXT PRIMARY KEY,
  created_at TIMESTAMP,
  updated_at TIMESTAMP,
  status TEXT  -- 'processing' | 'completed' | 'failed'
);

transcription_segments (
  id TEXT PRIMARY KEY,
  task_id TEXT REFERENCES transcription_tasks(id),
  sequence INTEGER,
  original_text TEXT,
  translated_text TEXT,
  start_time REAL,
  end_time REAL,
  created_at TIMESTAMP
);
```

## 项目结构

```
EchoBridge/
├── backend/              # Rust 后端
│   ├── src/
│   │   ├── handlers/     # WebSocket / HTTP handler
│   │   ├── models/       # Task / Segment 数据结构
│   │   ├── services/     # Whisper、Baidu、导出等业务逻辑
│   │   └── db/           # SeaORM 连接与迁移
│   ├── migrations/       # 数据库迁移
│   └── Cargo.toml
├── frontend/             # React + Vite + TypeScript
│   ├── src/components    # UI
│   ├── src/hooks         # WebSocket / Recorder hooks
│   └── package.json
├── whisper-service/      # Python Whisper HTTP 封装
│   ├── app.py
│   └── pyproject.toml
├── start.sh              # 开发环境一键脚本
├── Dockerfile            # 容器构建入口
└── README.md
```

## 开发与测试

- Rust
  - `cargo fmt --all`
  - `cargo clippy --all-targets --all-features`
  - `cargo test`
- 前端
  - `npm run lint`
  - `npm run build`
- 端到端演示：`./start.sh`，在浏览器访问 `http://localhost:5173`

## 故障排除

- `start.sh` 提示缺少 `uv`：安装 `uv`（`curl -LsSf https://astral.sh/uv/install.sh | sh`）或设置 `START_WHISPER=0` 并手动运行 `whisper-service`。
- Whisper 首次运行会下载模型，若网络不通请预先将模型放入 `~/.cache/whisper`。
- Baidu 翻译返回错误码：检查 `BAIDU_APPID`/`BAIDU_SECRET` 是否正确以及账号余额。
- 端口冲突：调整 `BACKEND_PORT`、`FRONTEND_PORT`、`WHISPER_PORT` 环境变量，脚本会拒绝启动占用端口的服务。

## 下一步

1. 集成基于 VAD 的智能分段
2. 提供多语言转写/翻译配置
3. 增加历史任务检索与筛选
4. 完善部署脚本与容器化流程
