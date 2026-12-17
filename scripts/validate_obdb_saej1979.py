#!/usr/bin/env python3
"""Validate the pinned, separately licensed OBDb SAE J1979 data pack."""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "data" / "automotive" / "obdb"
MANIFEST = json.loads((BASE / "index.json").read_text(encoding="utf-8"))
ARTIFACT = BASE / "SAEJ1979" / "signalsets" / "v3" / "default.json"
LICENSE = BASE / "SAEJ1979" / "LICENSE"
UPSTREAM_README = BASE / "SAEJ1979" / "UPSTREAM_README.md"


def fail(message):
    print(f"OBDb validation error: {message}", file=sys.stderr)
    raise SystemExit(1)


raw = ARTIFACT.read_bytes()
if len(raw) != MANIFEST["artifact"]["bytes"]:
    fail("artifact byte length differs from pinned manifest")
git_blob = hashlib.sha1(b"blob " + str(len(raw)).encode("ascii") + b"\0" + raw).hexdigest()
if git_blob != MANIFEST["artifact"]["git_blob_sha"]:
    fail("artifact Git blob SHA does not match upstream")
license_text = LICENSE.read_text(encoding="utf-8")
if (
    "Creative Commons Attribution-ShareAlike 4.0 International Public License"
    not in license_text
    and "Attribution-ShareAlike 4.0 International" not in license_text
):
    fail("CC BY-SA 4.0 license text is missing")
upstream_notice = UPSTREAM_README.read_text(encoding="utf-8")
if "obdb@clutch.engineering" not in upstream_notice:
    fail("upstream prelaunch contact notice is missing")
if not MANIFEST["source"].get("prelaunch_contact_required"):
    fail("prelaunch contact requirement is not recorded")

data = json.loads(raw)
notice = data.get("notice", "")
if "obdb@clutch.engineering" not in notice or "CC BY-SA 4.0" not in notice:
    fail("upstream JSON notice is missing or was altered")
commands = data.get("commands")
if not isinstance(commands, list) or not commands:
    fail("commands array is empty or invalid")
signal_count = 0
for index, command in enumerate(commands):
    if not all(key in command for key in ("hdr", "rax", "cmd", "signals")):
        fail(f"command {index} is missing required request/response fields")
    if not isinstance(command["cmd"], dict) or not isinstance(command["signals"], list):
        fail(f"command {index} has invalid command or signals structure")
    for signal in command["signals"]:
        if not isinstance(signal.get("id"), str) or not isinstance(signal.get("fmt"), dict):
            fail(f"command {index} contains a signal without ID/format metadata")
        signal_count += 1

if len(commands) != MANIFEST["artifact"]["commands"]:
    fail("command count differs from pinned manifest")
if signal_count != MANIFEST["artifact"]["signals"]:
    fail("signal count differs from pinned manifest")

print(
    "OBDb SAE J1979 OK: "
    f"{len(commands)} commands, {signal_count} signals; "
    "CC BY-SA 4.0, pinned upstream hash and prelaunch notice verified"
)
