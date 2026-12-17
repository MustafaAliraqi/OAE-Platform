# Real vehicle, ECU and adapter data acquisition

This document distinguishes public vehicle facts from ECU-specific service data.
A VIN decoder is not an ECU database, and a DTC list is not proof that a
particular ECU supports a diagnostic or programming operation.

## Public sources that can be integrated

| Source | Real data available | Important limitation |
|---|---|---|
| [NHTSA vPIC](https://vpic.nhtsa.dot.gov/api/) | Manufacturer, make/model, model year and vehicle attributes decoded from VIN; manufacturer and model reference data | Primarily US-market reporting; it does not provide ECU part numbers, wiring, security access or OEM programming procedures |
| [NHTSA Recalls API](https://www.nhtsa.gov/nhtsa-datasets-and-apis) | Published safety recalls associated with vehicles | Recall coverage is not diagnostic coverage |
| [FuelEconomy.gov web services](https://www.fueleconomy.gov/feg/ws/index.shtml) | US-market model-year vehicle catalog, engine/fuel/transmission and economy attributes | Not a global fitment catalogue and not an ECU/VCI database |
| [OBDb project](https://github.com/OBDb) | Community-maintained, vehicle-specific diagnostic definitions where contributors have published them | Coverage is uneven; each definition must retain its upstream license, revision and tested vehicle scope |

These are useful real data sources, but none is a universal public database of
all manufacturers' ECUs, hardware/software numbers, pinouts, security routines,
flash maps and VCI compatibility.

## OEM and commercial information

OEM workshop portals, wiring diagrams, enhanced diagnostic definitions,
ECU programming/calibration datasets and many supplier databases are licensed
or contract-controlled. The project must not scrape, redistribute or bundle
those materials without permission. A user may configure a locally installed
licensed provider, but the app must record provider identity and access scope.

## Adapter and driver sources

- Linux SocketCAN is the open kernel networking interface for CAN-capable
  hardware. It is an OS transport, not a universal USB adapter driver.
- J2534 Pass-Thru requires the relevant vendor's installed implementation and
  device support. OAE must load/use a documented vendor interface rather than
  copying proprietary DLLs or claiming generic support.
- USB, Bluetooth, Ethernet/DoIP and K-Line adapters need per-device protocol
  documentation, permission handling and conformance tests. A VID/PID match
  alone is not proof of a working driver.

## Required ingestion record

Every imported item must carry:
- source name and exact source URL or upstream repository/revision;
- retrieval timestamp and content hash;
- license/terms and redistribution decision;
- market, model year, trim, engine and region applicability when known;
- evidence level (proposed, reviewed, simulated, hardware-tested,
  vehicle-tested or OEM-validated);
- reviewer and test evidence for any claimed ECU operation.

Never infer ECU hardware/software numbers, CAN identifiers, UDS DIDs, memory
maps, security algorithms or programming support from a make/model alone.
Unknown values remain unknown. Conflicting records must be retained as
conflicts until reviewed rather than silently merged.

## Initial integration order

1. Import NHTSA vPIC vehicle/make/model reference results with source metadata.
2. Add FuelEconomy.gov attributes as a separately attributed US-market dataset.
3. Add OBDb definitions only after validating each upstream license and record.
4. Add OEM/aftermarket ECU datasets through authorized provider agreements.
5. Publish per-record coverage and evidence, not a single misleading
   "supported vehicle count".
