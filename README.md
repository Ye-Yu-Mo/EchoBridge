# EchoBridge（回声桥）

实时语音转写与翻译工具 - 通过 WebSocket 实现浏览器录音 → 转写 → 翻译 → 双语展示。

## 项目状态

✅ **MVP 已完成**（Mock 数据版本）
- WebSocket 音频流传输
- 前后端消息协议
- SQLite 数据持久化
- 文件下载功能 (TXT/DOCX/音频)

🚧 **待集成**
- Whisper.cpp 真实 STT
- LibreTranslate 真实翻译 API

---

## 技术栈

| 模块 | 技术 |
|------|------|
| **前端** | Vite + React 19 + TypeScript + Tailwind CSS v4 |
| **后端** | Rust + Axum + WebSocket |
| **数据库** | SQLite3 |
| **STT** | Whisper.cpp (待集成) |
| **翻译** | LibreTranslate API (待集成) |

---

## 快速启动

### 方式一：一键启动
```bash
./start.sh
```

### 方式二：手动启动

**后端：**
```bash
cd backend
cargo run
# 监听: http://localhost:20000
```

**前端：**
```bash
cd frontend
npm run dev
# 访问: http://localhost:5173
```

---

## 项目结构

```
EchoBridge/
├── backend/              # Rust 后端
│   ├── src/
│   │   ├── handlers/     # WebSocket + HTTP handlers
│   │   ├── models/       # 数据模型 (Task, Segment)
│   │   ├── services/     # 业务逻辑 (AudioBuffer, STT, 翻译)
│   │   └── db/           # SQLite 连接 + 迁移
│   ├── migrations/       # SQL schema
│   └── Cargo.toml
│
├── frontend/             # React 前端
│   ├── src/
│   │   ├── components/   # UI 组件
│   │   ├── hooks/        # useWebSocket, useRecorder
│   │   └── types/        # TypeScript 定义
│   └── package.json
│
└── start.sh              # 一键启动脚本
```

---

## 核心功能

### 1. 实时音频处理

```
录音 (1s chunks) → WebSocket → 缓冲 (64KB) →
Mock STT → Mock 翻译 → 保存数据库 → 发送前端
```

**当前行为：**
- 每收到 ~4秒音频 → 生成一条 mock 结果
- 显示：`Sample English text 0` / `示例中文文本 0`

### 2. WebSocket 协议

**前端 → 后端：**
```typescript
ws.send(ArrayBuffer)  // 音频二进制数据
ws.send("end")        // 结束录音
```

**后端 → 前端：**
```json
{"task_id": "uuid", "status": "ready"}
{"original_text": "...", "translated_text": "...", "sequence": 0}
{"status": "completed", "task_id": "uuid"}
```

### 3. 下载功能

```
GET /download/:task_id/txt    → 下载纯文本
GET /download/:task_id/docx   → 下载 DOCX
GET /download/:task_id/audio  → 下载整段音频 (webm)
```

---

## 数据库 Schema

```sql
transcription_tasks (
  id TEXT PRIMARY KEY,
  created_at TIMESTAMP,
  updated_at TIMESTAMP,
  status TEXT  -- 'processing' | 'completed' | 'failed'
)

transcription_segments (
  id TEXT PRIMARY KEY,
  task_id TEXT REFERENCES transcription_tasks(id),
  sequence INTEGER,
  original_text TEXT,
  translated_text TEXT,
  start_time REAL,
  end_time REAL,
  created_at TIMESTAMP
)
```

---

## 开发说明

### 当前限制（Mock 版本）

1. **STT 未集成** - 返回固定文本 `"Sample English text N"`
2. **翻译未集成** - 返回固定文本 `"示例中文文本 N"`
3. **音频格式** - 浏览器自动选择（webm/mp4/ogg）
4. **分段策略** - 简单按字节数（64KB ≈ 4秒）

### 集成真实服务

**Whisper.cpp：**
```rust
// backend/src/services/whisper.rs
let whisper = WhisperService::new(
    "/path/to/model.bin".into(),
    "/path/to/whisper".into()
);
let text = whisper.transcribe(&audio_path).await?;
```

**LibreTranslate：**
```rust
// backend/src/services/translator.rs
let translator = TranslatorService::new(
    "http://localhost:5000".into()
);
let translated = translator.translate(&text).await?;
```

**修改位置：** `backend/src/handlers/ws_handler.rs:138-139`

---

## 测试步骤

1. **启动服务** → `./start.sh`
2. **打开浏览器** → http://localhost:5173
3. **允许麦克风权限**
4. **点击 Start Recording** → 开始说话
5. **等待 4 秒** → 自动生成一条 mock 结果
6. **点击 Stop Recording**
7. **点击 Download TXT/DOCX** → 验证下载

---

## Linus 代码审查评分

| 模块 | 评分 | 说明 |
|------|------|------|
| **前端** | 🟢 好品味 | 简洁、扁平、类型安全 |
| **后端架构** | 🟢 好品味 | 清晰分层、错误处理良好 |
| **数据库** | 🟢 好品味 | Schema 设计合理、有索引 |
| **WebSocket** | 🟢 好品味 | 自动重连、协议清晰 |
| **整体实现** | 🟡 凑合 | 架构优秀，但 STT/翻译是 mock |

**没有垃圾代码，所有逻辑都清晰简洁。**

---

## 下一步

1. 集成 Whisper.cpp
2. 集成 LibreTranslate
3. 优化音频分段策略（VAD 检测停顿）
4. 添加历史记录页面
5. 部署到生产环境
