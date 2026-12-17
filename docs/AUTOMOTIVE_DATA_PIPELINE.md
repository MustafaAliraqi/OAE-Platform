# Automotive data foundation — implementation contract

## Record model

All imported automotive facts use `schemas/automotive-record-v1.schema.json`. A record is independently traceable to a source file and immutable revision. Unknown facts remain null or absent; they are never inferred from a model name, protocol, or nearby ECU.

The schema separates:
- vehicle applicability and ECU identity;
- diagnostic definitions, DTCs, DIDs and CAN identifiers;
- firmware artifacts and flash memory regions;
- connector pinouts and VCI model/transport compatibility;
- capability-specific evidence.

## Import pipeline stages

1. **Discover:** enumerate upstream repositories and files; do not download or redistribute yet.
2. **Pin:** resolve branch/tag to a commit SHA and store it.
3. **License gate:** inspect repository and file notices. Only approved redistributable material enters bundled datasets. Other records may retain a public source reference without copying protected content.
4. **Parse:** use format-specific parsers (DBC, JSON/YAML schemas, CDD/ARXML where supported). Parser success does not mean vehicle compatibility.
5. **Normalize:** map fields into the canonical record schema without dropping original identifiers or units.
6. **Validate:** schema, SHA-256, duplicate IDs, year range, ECU applicability, address bounds and capability/evidence consistency.
7. **Publish:** package versioned dataset snapshots with a source manifest and license notices.
8. **Verify:** promote evidence only after documented bench or vehicle tests. Simulation remains simulation.

## Capability semantics

- OBD-II PID or DTC decoding is not enhanced OEM diagnostics.
- CAN DBC definitions are not ECU programming instructions.
- UDS support in a library is not proof that a particular ECU supports a service or DID.
- A firmware file is not usable until exact ECU hardware/software applicability, integrity and redistribution rights are verified.
- Flash-layout data must be treated as ECU-specific. Never apply offsets or erase regions to an unverified target.
- VCI transport availability is distinct from verified vehicle/ECU coverage.

## Safety boundaries

The present OAE API is read-only and its virtual ECU is synthetic. Keep write/programming capabilities disabled until identity, exact compatibility, stable power, verified backup, recovery procedure, explicit authorization and hardware/vehicle test evidence are all present. A schema record alone never enables a write operation.

## Known remaining work

The repository currently has foundational Rust vehicle profile types, CAN/ISO-TP/UDS crates, firmware parsing, a simulator and a JSON app API. It does not yet have production source importers, a populated broad OEM ECU identity dataset, verified firmware/flash-map coverage, physical VCI drivers, or native Android/iOS/desktop applications. These must be delivered and tested as separate milestones.
