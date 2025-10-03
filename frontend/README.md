# EchoBridge Frontend

Real-time speech transcription and translation web interface.

## Tech Stack

- **Vite 7.1.8** - Fast build tool
- **React 19** - UI library
- **TypeScript** - Type safety
- **Tailwind CSS v4** - Styling

## Features

- Real-time audio recording via MediaRecorder API
- WebSocket connection to backend
- Live display of English transcription + Chinese translation
- Download results as TXT or DOCX files

## Development

```bash
# Install dependencies
npm install

# Start dev server (http://localhost:5173)
npm run dev

# Build for production
npm run build
```

## Backend Connection

- **WebSocket**: ws://localhost:20000/ws/transcribe
- **Download API**: http://localhost:20000/download/:task_id/:format
