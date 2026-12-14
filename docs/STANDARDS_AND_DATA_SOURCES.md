# Standards and data-source register

This register is a procurement and provenance checklist. It deliberately does not reproduce copyrighted standards text or imply that an external dataset is cleared for redistribution.

## Standards to obtain and pin by edition

| Domain | Standard family | Used for |
|---|---|---|
| CAN | ISO 11898-1 | CAN data link layer, frame behavior and CAN FD foundation |
| DoCAN / ISO-TP | ISO 15765-2 | Segmentation, reassembly, flow control, addressing and timing |
| UDS | ISO 14229-1, ISO 14229-2 | Diagnostic services and session-layer timing |
| DoIP | ISO 13400 series | Vehicle Ethernet diagnostics and discovery/connection behavior |
| OBD-II | SAE J1979, J1979-DA | Legislated diagnostic modes, PIDs, scaling and response formats |
| DTC | SAE J2012, J2012-DA | Standardized DTC structure and definitions |
| Pass-Thru | SAE J2534 | Windows Pass-Thru API and device behavior |
| Heavy duty | SAE J1939 series | Heavy-duty CAN network, diagnostics and parameter groups |
| Legacy K-Line | ISO 9141-2, ISO 14230-4 | Legacy vehicle diagnostic transport |
| Calibration | ASAM MCD-2 MC / ASAP2 | Calibration and measurement description files |
| Network descriptions | DBC, AUTOSAR ARXML, LIN LDF | Signal/frame/node metadata from authorized projects |

The standards owner/publisher controls edition, corrigenda, licensing and permitted use. Verify the exact current edition and purchase/use rights before coding conformance assertions.

## Public technical documentation

- ISO catalogue: https://www.iso.org/search.html
- SAE standards: https://www.sae.org/standards/
- ASAM standards: https://www.asam.net/standards/
- Linux SocketCAN: https://docs.kernel.org/networking/can.html
- RustSec: https://rustsec.org/
- GitHub dependency review: https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/about-dependency-review

## Dataset intake record

Every imported dataset must carry:
- Stable dataset ID and semantic version.
- Publisher/author and exact source URL or document identifier.
- Retrieved date and source revision/edition.
- License identifier and full license text or contractual reference.
- Redistribution permission and attribution requirements.
- Hash of the original source artifact.
- Parser/importer version and validation report.
- Applicable make/model/year/market/engine/ECU hardware/software range.
- Confidence/evidence level and reviewer.
- Known omissions, ambiguities and expiry/revalidation date.

## Do not ingest as trusted data

- Forum posts, scraped web tables or AI-generated values without primary-source evidence.
- ECU pinouts, CAN identifiers, DIDs, security algorithms or firmware compatibility inferred only from model/year.
- Paid OEM service data, calibration packs, firmware or SDKs without redistribution rights.
- Customer VINs, diagnostic logs or firmware dumps without consent and privacy review.
- A generic PID/DTC label as a substitute for manufacturer-specific meaning.

## Initial acquisition backlog

1. Acquire the current licensed J1979/J2012 data needed for the supported OBD-II jurisdiction.
2. Acquire ISO 15765-2 and ISO 14229 editions for protocol conformance and create a traceable test-vector set.
3. Select one open Linux SocketCAN adapter and one J2534 adapter with accessible SDK/API documentation.
4. Define a controlled bench fixture with current-limited supply, voltage monitoring, CAN interface and at least one non-safety-critical test ECU.
5. Collect ECU identity and diagnostic traces only with authorization; redact VINs and personal data.
6. Create the first real profile only after repeatable tests and rights review. Keep unsupported fields unknown rather than filling them from guesses.


## Open-source implementation cross-checks (not normative specifications)

The following repositories were checked as of 2026-12-15 for project identity, default branch and GitHub license metadata. They are useful for comparing edge cases and test design; they are not substitutes for ISO/SAE/ASAM standards and do not provide OEM vehicle coverage.

| Project | Scope useful to OAE | GitHub license metadata | Safe use in this project |
|---|---|---|---|
| [python-can-isotp](https://github.com/pylessard/python-can-isotp) | ISO-TP state machine, flow control, timing and addressing design cross-check | MIT | Study behavior and test cases; record exact revision before reusing code |
| [python-udsoncan](https://github.com/pylessard/python-udsoncan) | UDS service codecs, client/session behavior and NRC handling | MIT | Compare service validation and transaction lifecycle; do not treat its behavior as OEM truth |
| [python-OBD](https://github.com/brendan-w/python-OBD) | OBD-II command/PID coverage and adapter behavior | GPL-2.0 | Reference only unless project license and distribution obligations are deliberately made compatible |
| [can-utils](https://github.com/linux-can/can-utils) | SocketCAN utilities, interface operations and capture tools | File-level licensing; repository metadata did not report one single SPDX license | Inspect each file's SPDX/license header; do not assume one license for all files |
| [cantools](https://github.com/cantools/cantools) | DBC/ARXML parsing, signal scaling and database test ideas | MIT | Candidate reference for format interoperability; verify supported formats and source-file license |

No code from these projects has been copied into OAE by this audit. Before incorporating any implementation or test vector, pin a commit, inspect its exact license and notices, review dependencies, and document attribution and compatibility with the eventual OAE license. The GitHub license field is metadata, not a substitute for reading the repository's license files.

These projects also do not solve the missing proprietary data problem: they cannot provide a lawful, complete set of OEM DIDs, enhanced DTC definitions, ECU security policies, calibration maps, vehicle pinouts or recovery procedures.
