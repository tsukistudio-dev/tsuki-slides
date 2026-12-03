# Bug tracker (Tsuki Slides)
Bugs known in this fork. Upstream issue status and what we have or have not reproduced is in USER_FEEDBACK.md. Nothing here has been reproduced on Windows hardware.

| ID | Summary | State |
|---|---|---|
| T-1 | Startup crash on some Windows GPU drivers (upstream #40, #59) | DX12 relaunch added in apps/deckcraft/src/main.rs. Untested on real GPUs. |
| T-2 | Media autoplay and rewind not read/written in PPTX (upstream #74) | Open. volume/loop/mute/hide/full-screen fixed in the craft-libs fork. |
| T-3 | SVG pictures show their PNG fallback only | Open. Real SVG rendering missing. |
| T-4 | Installer, install folder, registry keys and exe still say DeckCraft | Open. Renaming must change the install policy JSON, wxs and wxi together. |
| T-5 | Fork "Lockfile" CI job fails | Cause found: the Tsuki workflows (tsuki-build.yml, tsuki-installer.yml) use actions (swatinem/rust-cache@v2, actions/upload-artifact@v4, etc.) that are not pinned in .github/workflows/actions.lock. Build and test results are unaffected. Open: pin them with the gh-actions-lock tool. |
| T-6 | Releases are not code-signed | Open. SmartScreen will warn. |
| T-7 | macOS .icns still the upstream icon | Open. |
| T-8 | Startup update check disabled (it would offer upstream DeckCraft releases). Help > Check for Updates still runs on request and still reads the upstream feed, so it may name upstream releases. | Open |
