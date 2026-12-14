# Release policy

## Release channels

- **Experimental:** early APIs and incomplete capability coverage; breaking changes are expected.
- **Preview:** feature set is usable within a documented scope; hardware and vehicle support remain explicitly qualified.
- **Stable:** API compatibility policy, supported adapter/vehicle matrix, security review and release evidence are published.

## Versioning

Use Semantic Versioning for public crates and plugin API contracts. The workspace may move together during the early experimental phase. Once external plugins exist, the plugin API version must be versioned independently from the application release.

## Release gates

A release candidate must pass:
- Formatting, Clippy with warnings denied, all workspace tests and release builds.
- CLI example profile/plugin validation and simulator smoke tests.
- Dependency/license review and an SBOM.
- Documentation review and changelog update.
- Cross-platform build checks for declared platforms.
- Verification that support claims match recorded test evidence.

Any release containing physical adapter or programming support must additionally publish adapter firmware/driver versions, hardware test setup, supported ECU variants, known failure modes and recovery validation.

## Release artifacts

- CLI and desktop binaries (when desktop exists).
- Source archive and matching tag.
- Checksums and provenance.
- SBOM and license notices.
- Documentation for exact release version.

Do not label the platform production-ready or universally compatible while any required capability remains simulator-only or unverified.
