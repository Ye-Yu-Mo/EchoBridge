# 项目设计文档

## 1. 项目名称

**EchoBridge（回声桥）**
寓意：连接语言的桥梁，帮助使用者通过语音实时沟通。

---

## 2. 项目简介

EchoBridge 是一个**实时语音翻译与转写工具**，用户可以通过网页直接录音，系统会自动将语音转写为英文，再翻译为中文，同时展示双语字幕。结束录音时可将结果保存为文本文件或字幕文件并下载。

主要特性：

* 浏览器端录音，无需额外软件
* 实时转写 + 翻译 + 双语展示
* SQLite 持久化存储，支持历史记录
* 一键导出 TXT / docx 文件

---

## 3. 技术栈选型

* **前端**：Vite + React + Tailwind CSS v4
* **后端**：Rust（Axum 框架）
* **数据库**：SQLite3
* **语音识别引擎**：Whisper.cpp (CPU 支持良好)
* **翻译引擎**：LibreTranslate（可自建 API） 或 Hugging Face 模型

---

## 4. 系统架构

### 前端

* **录音功能**

  * MediaRecorder API 录音，实时发送音频块到后端
* **数据展示**

  * WebSocket 实时接收后端的转写+翻译结果
  * 双语字幕流式显示
* **下载功能**

  * 前端触发后端导出接口，返回 `.txt` 或 `.srt` 文件

### 后端

* **服务接口**

  * `/ws/transcribe`：WebSocket，接收音频流，返回转写/翻译结果
  * `/download/:id`：下载指定任务的结果（TXT/SRT）
* **语音识别**

  * Whisper.cpp（通过 Rust FFI 或命令行调用）
* **翻译**

  * LibreTranslate API（HTTP 请求）或 Hugging Face 模型
* **存储**

  * SQLite 存储任务记录（原文、译文、时间戳）

### 数据库设计

---

## 5. 模块划分

### 前端模块

1. **Recorder 组件**

   * 开始/停止录音按钮
   * 调用 MediaRecorder，推送音频到后端

2. **Transcript 组件**

   * 实时显示英文 + 中文字幕

3. **History 页面**

   * 展示历史转写结果（调用后端 API）
   * 支持下载

---

### 后端模块

1. **音频接收模块**

   * WebSocket 接收音频流
   * 保存临时文件

2. **STT 模块**

   * 调 Whisper.cpp → 输出英文文本

3. **翻译模块**

   * 调 LibreTranslate API → 输出中文文本

4. **数据库模块**

   * SQLite3 增删查改接口

5. **导出模块**

   * 按任务 ID 导出 TXT 或 SRT 文件

---

## 6. 流程示意

**实时转写流程：**

```
用户录音 → 前端上传音频流 → Rust 后端 → Whisper.cpp 转写英文 →
LibreTranslate 翻译 → 返回前端 → 前端展示双语字幕
```

**保存与下载流程：**

```
录音结束 → 后端存入 SQLite → 用户点击下载 → 后端生成文件 → 返回前端
```

---
