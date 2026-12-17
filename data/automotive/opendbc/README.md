# Imported OpenDBC dataset

OAE vendors a pinned snapshot of the top-level DBC files from
[commaai/opendbc](https://github.com/commaai/opendbc), commit
`8ce7a970bc461da138aa5e54239afcfd02d5b4ca`.

- **58 DBC files**, 3,516,827 bytes at import time.
- The upstream MIT license is included in this directory.
- `index.json` records the upstream commit, original paths, file sizes,
  Git blob object IDs and local paths.
- `python scripts/validate_opendbc_bundle.py` verifies every imported file
  against its pinned upstream Git blob SHA and counts CAN messages/signals.

## What this data provides

These DBC files define selected CAN message identifiers, signal layouts,
scaling, units and related metadata for specific vehicle platforms and
subsystems. They can support decoding recorded CAN traffic when the correct
DBC is selected for the exact vehicle/network.

## What this data does not provide

This is not a universal vehicle catalog and does not provide ECU hardware or
software part-number cross references, UDS service coverage, OEM diagnostic
sessions, security access algorithms, firmware images, flash maps, immobilizer
data, or ECU programming procedures. A DBC filename alone is not proof of
model-year, market, trim, ECU, or network compatibility. Do not transmit
decoded or encoded signals to a live vehicle without separate validation and
a safe, vehicle-specific procedure.
