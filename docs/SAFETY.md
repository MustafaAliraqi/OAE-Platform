# Safety and operational policy

OAE is an engineering platform. Incorrect diagnostic or programming actions can immobilize a vehicle, damage control modules, or affect safety-critical systems.

## Default-deny policy

The initial foundation exposes no physical ECU write operation. Future write workflows must be explicit, separately reviewed capabilities.

## Required controls for future programming

- Confirm vehicle and ECU identity from live evidence.
- Match hardware, software, calibration and bootloader identifiers.
- Verify file integrity and compatibility.
- Confirm stable, monitored power and an appropriate bench/vehicle setup.
- Verify backup and recovery path where technically possible.
- Require explicit user authorization for each operation.
- Record adapter, driver, profile version, file hash, operation and result.
- Validate the result after programming.
- Provide a tested recovery procedure for the exact ECU variant.

A generic backup checkbox is insufficient. A backup must be readable, attributable to the exact ECU, integrity-checked and restorable through a tested procedure.

## Restricted/high-risk areas

Safety restraint systems, braking systems, steering, immobilizers, emissions controls, odometer functions and secure gateway protections require separate legal, safety and authorization review. OAE must not provide bypass features intended to defeat anti-theft controls, disable required safety/emissions functions, or falsify vehicle records.

## Simulator boundary

Simulator success proves only that software behaves as expected against that simulator. It does not prove that a physical ECU will respond identically or that a physical operation is safe.
