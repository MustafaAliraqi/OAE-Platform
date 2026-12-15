# Release policy

## Release channels

- **Experimental:** early APIs and incomplete capability coverage; breaking changes are expected.
- **Preview:** a bounded feature set is usable, with hardware and vehicle support explicitly qualified.
- **Stable:** API compatibility policy, supported adapter/vehicle matrix, security review and release evidence are published.

## Versioning

Use Semantic Versioning for public crates and plugin API contracts. During the experimental phase, the workspace may move together. Once external plugins exist, the plugin API version must be versioned independently from the application release.

## Automated release workflow

Pushing a version tag matching `v*.*.*` starts the release workflow. The quality gate must pass formatting, Clippy, tests and smoke checks on Linux, Windows and macOS before the CLI assets are built on their target systems. The workflow collects the executables, generates SHA-256 checksums and publishes a GitHub Release with generated notes.

The repository now contains an MIT `LICENSE` and matching Cargo workspace metadata for original project code. The release workflow still checks that a root license exists and that Cargo metadata is not `UNLICENSED`. This does not grant rights to third-party dependencies, OEM standards/data, firmware or vendor SDKs.

## Release gates

A release candidate must pass:
- Formatting, Clippy with warnings denied, all workspace tests and release builds.
- CLI example profile/plugin validation and simulator smoke tests.
- A committed Cargo.lock, dependency/license review and an SBOM.
- Documentation review and changelog update.
- Cross-platform build checks for declared platforms and the declared Rust 1.85 MSRV.
- Verification that support claims match recorded test evidence.

Any release containing physical adapter or programming support must additionally publish adapter firmware/driver versions, hardware test setup, supported ECU variants, known failure modes and recovery validation.

## Release artifacts

- CLI executables for supported build targets.
- Source archive and matching tag (provided by GitHub Releases).
- SHA-256 checksums.
- Release notes and exact source revision.
- SBOM, dependency license notices, signed binaries and build provenance remain required before stable distribution.

Do not label the platform production-ready or universally compatible while required capabilities remain simulator-only or unverified.
