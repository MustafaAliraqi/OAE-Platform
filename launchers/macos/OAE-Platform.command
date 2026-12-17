#!/bin/bash
cd "$(dirname "$0")"
if [[ ! -x "./oae-app-server" ]]; then
  echo "OAE Platform GUI server was not found. Extract the complete package first."
  read -r -p "Press Return to close this window..." _
  exit 1
fi
./oae-app-server &
server_pid=$!
trap 'kill "$server_pid" 2>/dev/null || true' EXIT
sleep 1
open "http://127.0.0.1:8765"
wait "$server_pid"
