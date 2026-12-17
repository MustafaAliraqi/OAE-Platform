# Open automotive data sources

This catalog is the first curated source registry for OAE. It is deliberately conservative: a repository's existence is not proof that it contains a complete ECU database, and a protocol parser is not vehicle data.

## What is actually available

| Source | Useful content | What it does not establish |
|---|---|---|
| [commaai/opendbc](https://github.com/commaai/opendbc) | DBC files, CAN message definitions, selected vehicle interfaces and support metadata. Upstream README declares MIT. | Universal ECU IDs, flash maps, firmware images, OEM programming procedures. |
| [OBDb/SAEJ1979](https://github.com/OBDb/SAEJ1979) | A pinned snapshot is imported at `data/automotive/obdb/SAEJ1979/`: 205 standard OBD-II requests and 1,095 signal definitions. CC BY-SA 4.0. | Manufacturer-specific enhanced diagnostics or ECU flashing. Upstream asks products shipping OBDb data to contact `obdb@clutch.engineering` before launch; preserve attribution and ShareAlike obligations. |
| [OBDb vehicle repositories](https://github.com/OBDb) | Community diagnostic definitions for selected models, including [Honda Accord](https://github.com/OBDb/Honda-Accord), [Mazda 3](https://github.com/OBDb/Mazda-3), [Toyota Prius](https://github.com/OBDb/Toyota-Prius), and other repositories in the organization. | Complete coverage across all generations, markets, ECUs or model years; each repository must be inspected. |
| [rusEFI](https://github.com/rusefi/rusefi) | Open ECU firmware, hardware designs, tuning software, simulator and tests for the rusEFI ecosystem. | Production OEM ECU firmware for arbitrary cars. |
| [python-OBD](https://github.com/brendan-w/python-OBD) | OBD-II live data commands and adapter communication; upstream README says GPL v2. | OEM-level programming, flash maps or guaranteed PID support on every car. |
| [SavvyCAN](https://github.com/collin80/SavvyCAN) | CAN capture, logging, visualization and reverse-engineering workflows. | A ready-made vehicle diagnostic database. |
| [cantools](https://github.com/cantools/cantools) | DBC/ARXML/CDD parsing, CAN encoding/decoding and DID codecs. | Vehicle-specific definitions unless supplied separately. |

## Ingestion rules

1. Pin every imported source to an immutable commit SHA before a production import. Branch names in the manifest are discovery references, not reproducible versions.
2. Record upstream repository, commit, original path, file SHA-256, retrieval timestamp and license evidence for every imported artifact.
3. Do not redistribute a source until its exact license and file-level notices have been checked. OBDb's prelaunch contact request must be honored before shipping a product containing its data. A public GitHub repository is not automatically public-domain or freely redistributable.
4. Preserve vehicle applicability exactly as the source states it: make, model, generation, year range, engine, market, ECU and protocol. Unknown means `null`, never a guessed value.
5. Store each data item with an evidence level: `unverified`, `source_documented`, `bench_tested`, `vehicle_tested`, or `oem_validated`.
6. Keep CAN/DBC, standard OBD PIDs, enhanced diagnostics, ECU identification, firmware, flash layout, security access, programming procedure, pinout and VCI compatibility as separate capabilities.
7. Never infer write/programming support from read-only diagnostics, a DBC file, a successful VIN decode or a simulator.
8. Firmware and memory-layout artifacts must additionally carry origin, hash, target ECU identifiers, exact applicability, integrity/checksum metadata and redistribution rights. Reject unknown or mismatched targets.

## Current honest coverage boundary

These sources provide useful building blocks, not the complete database requested. The catalog does **not** claim a universal free dataset for OEM ECU hardware/software numbers, flash maps, firmware binaries, security access or programming routines. Those areas need individually sourced, licensed or independently measured records. OAE must show coverage gaps explicitly.

## Next ingestion milestones

- Build source-specific importers for OBDb schema/repositories and opendbc DBC + vehicle metadata.
- Add parser-backed validation for DBC/CDD/ARXML and standard OBD-II definitions.
- Add ECU identity and firmware-artifact records only when source evidence exists.
- Add a compatibility matrix for VCI transports separately from vehicle/ECU data.
- Add CI checks for provenance completeness, license status, duplicate hashes, applicability conflicts and unsupported capability claims.
