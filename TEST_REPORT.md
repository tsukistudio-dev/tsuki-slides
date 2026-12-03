# Test report (Tsuki Slides)
Only results we actually saw in GitHub Actions on tsukistudio-dev/tsuki-slides. Nothing was run on a real Windows, macOS or Linux desktop by us.

| Check | Result | Evidence |
|---|---|---|
| Upstream CI gate: fmt, pdf-deps, clippy (-D warnings), unit/integration tests (about 2170 at the 7:59 run), doctests, assets, layers, wasm | Pass on commit 81e76b9a (SVG rendering) | CI run on that commit, workflow "CI" |
| craft-libs fork pptx tests | 31/31 pass at rev 89f9c1ca, including media options round trip | craft-libs run 47042482512 |
| New SVG tests (crates/render/src/svg.rs) | 3 pass in the gate | same CI run |
| Windows x64 and ARM64 package builds | Succeed (run 47079779299) | "Tsuki installer" workflow |
| MSI install-policy check | Pass: 24 scope cases, folder preservation, registry contract. No real installation performed | installer log |
| Fork "Lockfile" job | Fails (not investigated) | workflow "Lockfile" |

Not tested: launching or installing on any real machine, GPU/DX12 workaround, real PowerPoint decks, media playback, SVG rendering inside the app window, performance, security audit.
