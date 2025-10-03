# EchoBridge Backend

Rust backend for EchoBridge real-time speech transcription and translation.

## Architecture

```
src/
├── main.rs              # Entry point, server setup
├── models/              # Data structures
│   └── mod.rs          # TranscriptionTask, TranscriptionSegment
├── handlers/            # HTTP/WebSocket handlers
│   ├── mod.rs
│   ├── ws_handler.rs   # WebSocket transcription handler
│   └── download.rs     # File export handler
├── services/            # Business logic
│   ├── whisper.rs      # Whisper HTTP integration
│   ├── translator.rs   # Baidu translation client
│   └── exporter.rs     # TXT/DOCX export helpers
└── db/                  # Database layer
    └── mod.rs          # SQLite connection & migrations
```

## API Endpoints

### WebSocket

- `GET /ws/transcribe` - Real-time audio transcription
  - Accepts binary audio chunks
  - Returns JSON messages with transcription results

### HTTP

- `GET /download/:task_id/:format` - Download transcription assets
  - Formats: `txt`, `docx`, `audio`

## Setup

1. Install dependencies:
```bash
cargo build
```

2. Setup Whisper.cpp:
```bash
# Clone and build whisper.cpp
git clone https://github.com/ggerganov/whisper.cpp.git
cd whisper.cpp
make

# Download model
bash ./models/download-ggml-model.sh base.en
```

3. Setup LibreTranslate (optional, or use public API):
```bash
docker run -d -p 5000:5000 libretranslate/libretranslate
```

4. Configure environment:
```bash
cp .env.example .env
# Edit .env with your paths
```

5. Run server:
```bash
cargo run
```

## Database Schema

### transcription_tasks
- `id` (TEXT, PK)
- `created_at` (TIMESTAMP)
- `updated_at` (TIMESTAMP)
- `status` (TEXT: processing/completed/failed)

### transcription_segments
- `id` (TEXT, PK)
- `task_id` (TEXT, FK)
- `sequence` (INTEGER)
- `original_text` (TEXT)
- `translated_text` (TEXT)
- `start_time` (REAL, nullable)
- `end_time` (REAL, nullable)
- `created_at` (TIMESTAMP)

## Development

Check code:
```bash
cargo check
```

Run tests:
```bash
cargo test
```

Build for production:
```bash
cargo build --release
```
