#!/usr/bin/env bash
set -euo pipefail

mkdir -p /app/tmp/audio

start_http_server() {
    local port="$1"
    python -m http.server "$port" --directory /app/frontend/dist &
    echo $!
}

start_backend() {
    PORT="${BACKEND_PORT:-20000}" \
    DATABASE_URL="${DATABASE_URL:-sqlite:/app/data/echobridge.db}" \
    WHISPER_API_URL="${WHISPER_API_URL:-http://127.0.0.1:${WHISPER_PORT:-20001}}" \
    /app/backend/echobridge-backend &
    echo $!
}

start_whisper() {
    local port="${WHISPER_PORT:-20001}"
    PORT="$port" python /app/whisper-service/app.py &
    echo $!
}

FRONT_PID=$(start_http_server "${FRONTEND_PORT:-5173}")
BACK_PID=$(start_backend)
WHISPER_PID=$(start_whisper)

cleanup() {
    for pid in "$FRONT_PID" "$BACK_PID" "$WHISPER_PID"; do
        if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
            kill "$pid" 2>/dev/null || true
            wait "$pid" 2>/dev/null || true
        fi
    done
}

trap cleanup EXIT INT TERM

wait -n "$FRONT_PID" "$BACK_PID" "$WHISPER_PID"
