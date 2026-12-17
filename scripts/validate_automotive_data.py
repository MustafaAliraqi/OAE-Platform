#!/usr/bin/env python3
"""Dependency-free integrity checks for OAE's curated automotive dataset."""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data" / "automotive"

def fail(message):
    print(f"DATA VALIDATION ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)

def load(path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        fail(f"{path.relative_to(ROOT)}: {exc}")

manifest = load(DATA / "open_sources.json")
if manifest.get("schema_version") != 1:
    fail("unsupported source manifest schema_version")
source_ids = set()
for source in manifest.get("sources", []):
    sid = source.get("id")
    if not sid or sid in source_ids:
        fail(f"missing or duplicate source id: {sid!r}")
    source_ids.add(sid)
    if not source.get("url", "").startswith("https://"):
        fail(f"{sid}: source URL must use HTTPS")
    if source.get("license_status") not in {
        "approved", "declared_upstream_verify_file",
        "verify_upstream_license_before_redistribution",
        "component_level_review_required", "not_redistributable",
        "approved_with_attribution_sharealike_and_prelaunch_contact_required"
    }:
        fail(f"{sid}: explicit license review status required")

records = load(DATA / "records.json")
if records.get("schema_version") != 1 or not isinstance(records.get("records"), list):
    fail("records.json must contain schema_version=1 and a records array")

seen = set()
for record in records["records"]:
    rid = record.get("record_id")
    if not rid or rid in seen:
        fail(f"missing or duplicate record_id: {rid!r}")
    seen.add(rid)
    required = ("record_type", "applicability", "source", "license",
                "evidence_level", "capabilities")
    for field in required:
        if field not in record:
            fail(f"{rid}: missing {field}")
    src = record["source"]
    if not all(src.get(k) for k in ("name", "url", "revision", "path", "sha256")):
        fail(f"{rid}: source provenance incomplete")
    if not re.fullmatch(r"[a-fA-F0-9]{64}", src["sha256"]):
        fail(f"{rid}: source sha256 must be 64 hex characters")
    lic = record["license"]
    if lic.get("review_status") != "approved" and lic.get("redistribution_allowed") is True:
        fail(f"{rid}: redistribution cannot be enabled before license approval")
    if record["evidence_level"] in ("bench_tested", "vehicle_tested", "oem_validated"):
        if not record.get("capability_evidence"):
            fail(f"{rid}: tested claim requires capability_evidence")
    if "write_firmware" in record["capabilities"] and record["evidence_level"] not in ("vehicle_tested", "oem_validated"):
        fail(f"{rid}: firmware write cannot be claimed without vehicle/OEM evidence")

print(f"Automotive data integrity OK: {len(manifest['sources'])} sources, {len(records['records'])} records")
