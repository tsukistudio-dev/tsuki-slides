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
| T-8 | Updater pointed at our own releases | Startup check is off (it would have offered upstream DeckCraft releases). Help > Check for Updates now reads tsukistudio-dev/tsuki-slides and calls it Tsuki Slides. Untested: whether the updater matches our asset names (tsuki-slides-0.20.0-tsuki.N-...). |
| T-9 | FreeBSD nightly failed on a timing test (`many_character_runs_are_not_quadratic`, crates/ppt/src/tests.rs) | Fixed 2026-12-06. The 640k-run import took 21.1 s on the FreeBSD VM against a 20 s limit; the quadratic path it guards against took 75 s on a fast machine, so the limit is now 60 s. Nothing else in that run failed. |
| T-10 | Saving a deck with a chart loses the chart's plot-area background | Found 2026-12-06 by comparing our writer's .pptx against the original in LibreOffice: bars, colours, labels and text survive, the grey plot-area fill does not. Seen on Bar_List; Horizontal_Organization_Chart and Bullet_Timeline_one_Event also render differently after a round trip and were not looked at closely yet. |
