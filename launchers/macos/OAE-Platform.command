#!/bin/bash
cd "$(dirname "$0")"

if [[ ! -x "./oae" ]]; then
    echo "OAE Platform executable was not found. Extract the complete portable package first."
    read -r -p "Press Return to close this window..." _
    exit 1
fi

./oae
status=$?
echo
read -r -p "Press Return to close this window..." _
exit "$status"
