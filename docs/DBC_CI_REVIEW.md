# DBC engine CI review

Run the full Rust CI matrix for the DBC engine feature head. It must parse all 58 pinned OpenDBC sources and decode the BYD Atto 3 wheel-speed fixture. CI is software verification, not hardware or vehicle qualification.

Latest branch is rustfmt-formatted; rerun the full cross-platform CI suite after this commit.

DBC signal unit parsing now uses absolute quote offsets; rerun all source fixtures.
