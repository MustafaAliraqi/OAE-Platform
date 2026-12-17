# Automotive knowledge database

The `oae-knowledge` crate is the persistent, offline-first source of truth for normalized automotive records. It uses SQLite and versioned SQL migrations. Desktop/server storage defaults to:

- `OAE_DATA_DIR/automotive-knowledge.sqlite3` when `OAE_DATA_DIR` is configured.
- `$XDG_DATA_HOME/oae-platform/automotive-knowledge.sqlite3` on Linux when available.
- `$HOME/.local/share/oae-platform/automotive-knowledge.sqlite3` otherwise.

The Tauri shell sets `OAE_DATA_DIR` to the platform's application-data directory before dispatching API requests.

## Initial schema

The first migration creates linked tables for manufacturers, platforms, vehicle variants, ECU variants, vehicle-to-ECU applicability, network profiles, diagnostic services, DIDs, DTC definitions, firmware artifacts, flash regions, pinouts, VCI devices/capabilities, compatibility claims, source artifacts and evidence events.

The first startup seeds the 58 pinned OpenDBC files into `source_artifacts`, including SHA-256, upstream repository, immutable commit, original path, MIT license review state and source URI. The DBC file bytes remain in the versioned data pack; the SQLite database stores provenance metadata.

The OBDb SAE J1979 pack is stored separately under `data/automotive/obdb` and licensed CC BY-SA 4.0. It is not embedded into the application binary by default. Its prelaunch contact notice and ShareAlike requirements must be honored before shipping a product containing it.

## Integrity policy

- Source artifact records are immutable; corrections are new source revisions.
- Evidence events are append-only and cannot be updated or deleted.
- Unknown applicability remains unknown.
- A source record is not proof that a vehicle/ECU/operation is supported.
- A compatibility claim must carry an evidence level and applicability notes.
- Schema changes after release require a new numbered migration; never edit an already released migration.

## Current limits

This initial migration is the data foundation, not a populated worldwide ECU catalog. It currently seeds OpenDBC provenance only. OBDb content is separately attributed but has not yet been normalized into vehicle/ECU records. ECU hardware/software cross references, DID/DTC catalogs, firmware, flash regions, pinouts and VCI compatibility require additional lawful source imports and validation.
