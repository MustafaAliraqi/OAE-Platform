#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

if [[ ! -x "./oae" ]]; then
    echo "OAE Platform executable was not found. Extract the complete portable package first."
    read -r -p "Press Enter to close..."
    exit 1
fi

set +e
./oae
status=$?
echo
read -r -p "Press Enter to close..."
exit "$status"
