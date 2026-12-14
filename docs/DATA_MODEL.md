# Vehicle and ECU data model

## Entity hierarchy

Manufacturer -> Vehicle Platform -> Model/Year/Variant -> ECU Instance -> ECU Hardware/Software Profile -> Capabilities and Test Evidence

VIN is useful for identification but must not be treated as proof of installed ECU hardware/software. Modules may have been replaced, updated, cloned, or configured independently of the original vehicle build.

## ECU profile fields

A profile should include:
- Stable profile ID and schema version.
- Manufacturer, vehicle platform, model year range and powertrain variant.
- ECU supplier, logical name, hardware number, software number, calibration ID and bootloader ID (where known).
- Physical/network addressing and transport requirements.
- Protocol and OEM behavior profile references.
- Supported operations with individual support status.
- Required adapter capabilities.
- Evidence references, test setup, timestamps and reviewer.
- Known limitations and recovery notes.

## Evidence and confidence

Every claim must carry provenance. Suggested evidence states:
- proposed
- reviewed
- simulated
- hardware_tested
- vehicle_tested
- oem_validated

Evidence states apply per operation, not to the vehicle as a whole. A vehicle may be vehicle-tested for DTC reading but untested for programming. Dates are validated as real YYYY-MM-DD calendar dates. Reviewed claims require reviewer and review date; simulated claims require simulator identity, code commit, date and method; hardware/vehicle claims require adapter, test method, date and exact ECU/vehicle identifiers. Evidence IDs and protocol declarations must be unique within their relevant profile scope. These fields validate structure and provenance completeness; they do not authenticate the source or independently prove the claim.

## Plugin manifest

Plugins declare a reverse-domain identifier, semantic version, OAE API version, execution kind, requested permissions, supported platforms and hardware capabilities. A manifest is metadata, not proof of safety. The eventual runtime must enforce permissions and isolate native driver code from the application core.

## Data rights

Contributions must be original, redistributable, or explicitly licensed for the intended use. Do not upload proprietary firmware, paid calibration packs, private VINs, or OEM documents without permission. VINs and logs can contain personal information and should be anonymized before sharing.
