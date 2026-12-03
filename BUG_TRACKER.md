# Bug tracker (Tsuki Slides)
Bugs known in this fork. Upstream issue status and what we have or have not reproduced is in USER_FEEDBACK.md. Nothing here has been reproduced on Windows hardware.

| ID | Summary | State |
|---|---|---|
| T-1 | Startup crash on some Windows GPU drivers (upstream #40, #59) | DX12 relaunch added in apps/deckcraft/src/main.rs. Untested on real GPUs. |
| T-2 | Media autoplay and rewind not read/written in PPTX (upstream #74) | Open. volume/loop/mute/hide/full-screen fixed in the craft-libs fork. |
| T-3 | SVG pictures show their PNG fallback only | Open. Real SVG rendering missing. |
| T-4 | Installer, install folder, registry keys and exe still say DeckCraft | Open. Renaming must change the install policy JSON, wxs and wxi together. |
| T-5 | Fork "Lockfile" CI job fails | Open, not investigated. The main CI gate (fmt, clippy, tests, assets, wasm) passes. |
| T-6 | Releases are not code-signed | Open. SmartScreen will warn. |
| T-7 | macOS .icns still the upstream icon | Open. |
