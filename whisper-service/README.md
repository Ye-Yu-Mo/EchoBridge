# Whisper Service

本地 Whisper STT 服务，支持 HTTP API。

## 模型

支持的英语模型（按精度和速度排序）：
- `tiny.en` - 最快，精度最低（39M 参数）
- `base.en` - 平衡（74M 参数，**默认**）
- `small.en` - 较高精度（244M 参数）
- `medium.en` - 最高精度，较慢（769M 参数）

## 启动服务

```bash
# 使用默认模型 (base.en)
uv run python app.py

# 使用其他模型
WHISPER_MODEL=tiny.en uv run python app.py
WHISPER_MODEL=small.en uv run python app.py
WHISPER_MODEL=medium.en uv run python app.py
```

## API

### Health Check
```bash
curl http://localhost:5000/health
```

### 转录音频
```bash
curl -X POST http://localhost:5000/transcribe \
  -F "file=@audio.wav"
```

**响应示例**：
```json
{
  "text": "Hello, this is a test.",
  "language": "en",
  "segments": [
    {
      "start": 0.0,
      "end": 2.5,
      "text": "Hello, this is a test."
    }
  ]
}
```

## 性能对比

| 模型 | 参数量 | 相对速度 | 英语 WER |
|------|--------|----------|----------|
| tiny.en | 39M | ~32x | ~5.4% |
| base.en | 74M | ~16x | ~3.5% |
| small.en | 244M | ~6x | ~2.5% |
| medium.en | 769M | ~2x | ~1.9% |

WER = Word Error Rate (单词错误率，越低越好)
