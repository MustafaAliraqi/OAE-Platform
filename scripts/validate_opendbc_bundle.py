#!/usr/bin/env python3
"""Verify the pinned OpenDBC bundle against upstream Git blob identities."""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BUNDLE = ROOT / "data" / "automotive" / "opendbc"
INDEX_PATH = BUNDLE / "index.json"


def fail(message):
    print(f"OPENDDBC VALIDATION ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


try:
    index = json.loads(INDEX_PATH.read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as exc:
    fail(f"cannot read index.json: {exc}")

source = index.get("source", {})
if source.get("repository") != "commaai/opendbc":
    fail("unexpected upstream repository")
revision = source.get("commit", "")
if not re.fullmatch(r"[a-f0-9]{40}", revision):
    fail("upstream revision must be a full commit SHA")

license_path = BUNDLE / "LICENSE"
try:
    license_text = license_path.read_text(encoding="utf-8")
except OSError as exc:
    fail(f"missing upstream license: {exc}")
if "Permission is hereby granted" not in license_text or "MIT" not in source.get("license", ""):
    fail("upstream MIT license text or index declaration is missing")

entries = index.get("files")
if not isinstance(entries, list) or not entries:
    fail("index must contain imported files")

seen = set()
total_bytes = 0
total_messages = 0
total_signals = 0
for entry in entries:
    local_path = entry.get("local_path", "")
    if not local_path.startswith("data/automotive/opendbc/dbc/") or ".." in Path(local_path).parts:
        fail(f"unsafe local path: {local_path!r}")
    if local_path in seen:
        fail(f"duplicate local path: {local_path}")
    seen.add(local_path)
    path = ROOT / local_path
    try:
        content = path.read_bytes()
    except OSError as exc:
        fail(f"missing DBC file {local_path}: {exc}")
    if len(content) != entry.get("bytes"):
        fail(f"{local_path}: byte length differs from pinned upstream index")
    git_blob = hashlib.sha1(b"blob " + str(len(content)).encode("ascii") + b"\\0" + content).hexdigest()
    if git_blob != entry.get("git_blob_sha"):
        fail(f"{local_path}: Git blob SHA does not match pinned upstream file")
    text = content.decode("utf-8-sig", errors="replace")
    messages = len(re.findall(r"^BO_\\s+\\d+\\s+", text, re.MULTILINE))
    signals = len(re.findall(r"^\\s+SG_\\s+", text, re.MULTILINE))
    if messages == 0:
        fail(f"{local_path}: no DBC message definitions found")
    total_bytes += len(content)
    total_messages += messages
    total_signals += signals

print(
    "OpenDBC bundle OK: "
    f"{len(entries)} DBC files, {total_bytes} bytes, "
    f"{total_messages} CAN messages, {total_signals} signals; "
    f"upstream commit {revision}"
)
