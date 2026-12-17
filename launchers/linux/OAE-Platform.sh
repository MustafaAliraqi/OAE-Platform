#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ ! -x "./oae-app-server" ]]; then
  echo "OAE Platform GUI server was not found. Extract the complete package first."
  read -r -p "Press Enter to close..."
  exit 1
fi
./oae-app-server &
server_pid=$!
trap 'kill "$server_pid" 2>/dev/null || true' EXIT
sleep 1
if command -v xdg-open >/dev/null 2>&1; then
  xdg-open "http://127.0.0.1:8765" >/dev/null 2>&1 &
elif command -v open >/dev/null 2>&1; then
  open "http://127.0.0.1:8765"
else
  echo "Open http://127.0.0.1:8765 in your browser."
fi
wait "$server_pid"
