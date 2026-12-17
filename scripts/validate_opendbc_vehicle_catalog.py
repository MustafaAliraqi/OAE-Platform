#!/usr/bin/env python3
"""Validate provenance and shape of the OpenDBC vehicle-label catalogue."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AUTOMOTIVE = ROOT / "data" / "automotive"
CATALOG_PATH = ROOT / "mobile-app" / "assets" / "opendbc-vehicle-catalog.json"


def fail(message):
    print(f"VEHICLE CATALOG VALIDATION ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


try:
    catalog = json.loads(CATALOG_PATH.read_text(encoding="utf-8"))
    dbc_index = json.loads(
        (AUTOMOTIVE / "opendbc" / "index.json").read_text(encoding="utf-8")
    )
    source_manifest = json.loads(
        (AUTOMOTIVE / "open_sources.json").read_text(encoding="utf-8")
    )
except (OSError, json.JSONDecodeError) as exc:
    fail(f"cannot load catalogue provenance: {exc}")

source = catalog.get("source", {})
dbc_source = dbc_index.get("source", {})
if source.get("repository") != "commaai/opendbc":
    fail("catalogue must identify commaai/opendbc as its source")
if source.get("commit") != dbc_source.get("commit"):
    fail("vehicle labels and DBC definitions must use the same pinned revision")
if source.get("license") != "MIT" or source.get("license_path") != "LICENSE":
    fail("catalogue must retain the upstream MIT license declaration")
if "not OAE diagnostic" not in source.get("scope", ""):
    fail("catalogue must explicitly state that labels are not OAE diagnostic support")

upstream_source = next(
    (
        entry
        for entry in source_manifest.get("sources", [])
        if entry.get("id") == "commaai-opendbc"
    ),
    None,
)
if not upstream_source or upstream_source.get("revision") != source.get("commit"):
    fail("automotive source manifest does not match the catalogue revision")

metadata_files = source.get("metadata_paths")
if not isinstance(metadata_files, list) or not metadata_files:
    fail("catalogue must record source-file Git blob identities")
source_hashes = {}
for metadata in metadata_files:
    path = metadata.get("path", "")
    digest = metadata.get("git_blob_sha", "")
    if not path.startswith("opendbc/car/") or not path.endswith("/values.py"):
        fail(f"unexpected source metadata path: {path!r}")
    if not re.fullmatch(r"[a-f0-9]{40}", digest):
        fail(f"{path}: invalid Git blob SHA")
    if path in source_hashes:
        fail(f"duplicate metadata source path: {path}")
    source_hashes[path] = digest

entries = catalog.get("entries")
if not isinstance(entries, list) or not entries:
    fail("catalogue must contain vehicle labels")
labels = set()
previous_label = None
for entry in entries:
    label = entry.get("label")
    path = entry.get("source_path")
    digest = entry.get("source_git_blob_sha")
    if not isinstance(label, str) or not label.strip() or len(label) > 200:
        fail(f"invalid vehicle label: {label!r}")
    if label in labels:
        fail(f"duplicate vehicle label: {label}")
    labels.add(label)
    if path not in source_hashes or digest != source_hashes.get(path):
        fail(f"{label}: source file and Git blob provenance do not match")
    if previous_label is not None and label.casefold() < previous_label.casefold():
        fail("vehicle labels are not sorted deterministically")
    previous_label = label

print(
    f"OpenDBC vehicle-label catalogue OK: {len(entries)} labels from "
    f"{len(source_hashes)} pinned source files; revision {source['commit']}"
)
