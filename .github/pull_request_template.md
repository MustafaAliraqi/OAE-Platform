## What changed?
## Why is this change needed?
## Affected crates / layers
## Validation performed
- [ ] cargo fmt --all -- --check
- [ ] cargo clippy --workspace --all-targets -- -D warnings
- [ ] cargo test --workspace
- [ ] CLI smoke tests (where relevant)

## Hardware / vehicle evidence
- Adapter and driver:
- Vehicle / ECU identifiers (anonymize VIN):
- Evidence level: proposed / simulated / hardware-tested / vehicle-tested / OEM-validated

## Safety, security and data-rights review
- [ ] No unlicensed OEM material, proprietary firmware or personal vehicle data is included.
- [ ] No physical ECU write behavior is introduced without a separate safety review.
- [ ] Limitations and unsupported cases are documented.
