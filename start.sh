#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

BACKEND_PORT="${BACKEND_PORT:-20000}"
FRONTEND_PORT="${FRONTEND_PORT:-5173}"
WHISPER_PORT="${WHISPER_PORT:-20001}"
START_WHISPER="${START_WHISPER:-1}"

FRONTEND_PID=""
BACKEND_PID=""
WHISPER_PID=""

cleanup() {
  local exit_code=$?
  trap - EXIT INT TERM

  echo ""
  echo "Stopping EchoBridge services..."

  for pid_var in FRONTEND_PID BACKEND_PID WHISPER_PID; do
    local pid="${!pid_var:-}"
    if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
    fi
  done

  exit "$exit_code"
}

trap cleanup EXIT INT TERM

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "❌ Missing required command: $1"
    echo "   Please install it and retry."
    exit 1
  fi
}

port_in_use() {
  local port="$1"
  python3 - "$port" <<'PY'
import socket
import sys

port = int(sys.argv[1])

with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
    sock.settimeout(0.2)
    if sock.connect_ex(("127.0.0.1", port)) == 0:
        sys.exit(0)

sys.exit(1)
PY
}

ensure_alive() {
  local pid="$1"
  local name="$2"
  sleep 0.5
  if ! kill -0 "$pid" 2>/dev/null; then
    wait "$pid" 2>/dev/null || true
    echo "❌ ${name} exited immediately. Check the logs above."
    exit 1
  fi
}

wait_for_http() {
  local url="$1"
  local retries="${2:-20}"
  local delay="${3:-0.5}"

  if ! command -v curl >/dev/null 2>&1; then
    return 0
  fi

  for ((i=0; i<retries; i++)); do
    if curl --silent --head --max-time 2 "$url" >/dev/null 2>&1; then
      return 0
    fi
    sleep "$delay"
  done

  return 1
}

echo "Starting EchoBridge..."
echo ""

require_command cargo
require_command npm
require_command curl
require_command python3
require_command ffmpeg

if [[ "$START_WHISPER" == "1" ]]; then
  if port_in_use "$WHISPER_PORT"; then
    if wait_for_http "http://127.0.0.1:${WHISPER_PORT}/health" 5 0.5; then
      echo "ℹ️  Detected existing Whisper service on port ${WHISPER_PORT}, reusing it."
      START_WHISPER="external"
    else
      echo "❌ Whisper port ${WHISPER_PORT} is already in use by another process."
      echo "   Stop the other service or set START_WHISPER=0/adjust WHISPER_PORT."
      exit 1
    fi
  fi

  if [[ "$START_WHISPER" == "external" ]]; then
    WHISPER_PID=""
    echo "✓ Using existing Whisper service on http://localhost:${WHISPER_PORT}"
    echo ""
  elif command -v uv >/dev/null 2>&1; then
    echo "[1/3] Starting Whisper service..."
    (
      cd whisper-service
      WHISPER_PORT="$WHISPER_PORT" uv run app.py
    ) &
    WHISPER_PID=$!
    ensure_alive "$WHISPER_PID" "Whisper service"

    if ! wait_for_http "http://127.0.0.1:${WHISPER_PORT}/health"; then
      echo "❌ Whisper service failed health check on port ${WHISPER_PORT}."
      exit 1
    fi

    echo "✓ Whisper running on http://localhost:${WHISPER_PORT}"
    echo ""
  else
    echo "⚠️  'uv' not found. Skipping Whisper service startup."
    echo "    Set START_WHISPER=0 to silence this warning."
    echo ""
  fi
else
  echo "Skipping Whisper service startup (START_WHISPER=0)."
  echo ""
fi

echo "[2/3] Starting Rust backend..."
if port_in_use "$BACKEND_PORT"; then
  echo "❌ Backend port ${BACKEND_PORT} is already in use."
  echo "   Stop the other process or set BACKEND_PORT to a free port."
  exit 1
fi
(
  cd backend
  PORT="$BACKEND_PORT" cargo run
) &
BACKEND_PID=$!
ensure_alive "$BACKEND_PID" "Rust backend"

wait_for_http "http://127.0.0.1:${BACKEND_PORT}" 20 0.5 || {
  echo "❌ Backend did not become ready on port ${BACKEND_PORT}."
  exit 1
}

echo "✓ Backend running on http://localhost:${BACKEND_PORT}"
echo "" 

echo "[3/3] Starting React frontend..."
if port_in_use "$FRONTEND_PORT"; then
  echo "❌ Frontend port ${FRONTEND_PORT} is already in use."
  echo "   Stop the other process or set FRONTEND_PORT to a free port."
  exit 1
fi
(
  cd frontend
  CI=true VITE_API_URL="${VITE_API_URL:-http://localhost:${BACKEND_PORT}}" npm run dev -- --host 127.0.0.1 --port "$FRONTEND_PORT"
) &
FRONTEND_PID=$!
ensure_alive "$FRONTEND_PID" "React frontend"

echo "✓ Frontend running on http://localhost:${FRONTEND_PORT}"
echo ""
echo "Press Ctrl+C to stop all services"

# Monitor background processes; exit if any of them terminate.
while true; do
  if [[ -n "$WHISPER_PID" ]] && ! kill -0 "$WHISPER_PID" 2>/dev/null; then
    wait "$WHISPER_PID" 2>/dev/null || true
    echo "Whisper service terminated."
    break
  fi

  if ! kill -0 "$BACKEND_PID" 2>/dev/null; then
    wait "$BACKEND_PID" 2>/dev/null || true
    echo "Rust backend terminated."
    break
  fi

  if ! kill -0 "$FRONTEND_PID" 2>/dev/null; then
    wait "$FRONTEND_PID" 2>/dev/null || true
    echo "React frontend terminated."
    break
  fi

  sleep 1
done
