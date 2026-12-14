# Security policy

## Reporting

Do not publish exploitable vulnerabilities, credentials, private vehicle logs, or sensitive ECU access material in public issues. Use GitHub's private vulnerability reporting feature if enabled; otherwise contact the repository owner privately.

## Scope

Reports may include plugin isolation, unsafe native driver loading, parser vulnerabilities, malformed CAN/UDS input handling, API authentication, supply-chain integrity and accidental disclosure of vehicle data.

## Security principles

- No secrets in source control.
- Treat vehicle logs and firmware as untrusted input.
- Prefer memory-safe parsers and bounded allocations.
- Keep native vendor drivers isolated from the core process where practical.
- Verify plugin signatures and permissions.
- Produce an SBOM for release artifacts.
- Do not weaken vehicle security controls or expose anti-theft bypass functionality.
