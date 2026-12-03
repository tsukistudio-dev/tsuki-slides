# User feedback tracked (upstream storytold/deckcraft)
Status checked live via the GitHub API on 2026-12-03. "Reproduced" is only claimed where we ran it.

| Issue | Title | Reported | Upstream | Reproduced here | Plan |
|---|---|---|---|---|---|
| #40 | Won't start on Windows 11 (AMD driver crash, v0.3.0) | 2026-10-09 | open | no (no Windows/GPU) | DX12 relaunch (implemented, untested on hardware) |
| #59 | Crash at startup, Intel UHD, igvk64.dll (v0.4.0). Reporter workaround: WGPU_BACKEND=dx12 | 2026-10-10 | open | no | same as #40 |
| #60 | Close discards edited deck without prompt | 2026-10-10 | closed | not checked | add regression test later |
| #1414 | Ctrl+V external images fails on Windows | 2026-10-26 | closed | not checked | needs Windows retest |
| #53 | Can't copy/paste images | 2026-10-10 | closed | not checked | - |
| #56 | PowerPoint icons don't transfer | 2026-10-10 | open | not reproduced (no PowerPoint icon deck to test) | Code review (craft-libs drawingml/src/read.rs): the PPTX reader keeps the SVG (svgBlip) and uses the PNG fallback as the picture, and the writer re-emits both, so icons should show as their bitmap. Likely fixed upstream since the report; needs a real icon deck to confirm. Real SVG rendering is still missing (docs/gaps.md #4) |
| #69 | Font weights other than Regular/Bold/Italic (points to wordcraft#219) | 2026-10-10 | open | not reproduced (no runtime) | Code review: crates/fonts/src/fontdb.rs already has per-family style lists (FontDb::styles), weight names from Thin to Black and variable-axis styles, so docs/gaps.md looks stale. Needs a runtime check with a multi-weight family before closing |
| #70 | Comment reply threads/resolved state lost on round trip | 2026-10-10 | closed | not checked | - |
| #74 | Audio/video playback options reset on PPTX round trip | 2026-10-10 | open | partly fixed (see CHANGELOG) | volume/loop/hide/full-screen now round-trip (craft-libs fork, CI test passes); autoplay and rewind are not read or written at all (Review 2026-12-03: PPTX already has a Play animation class (craft-libs crates/pptx/src/anim.rs, maps.rs, write/timing.rs), so autoplay is probably carried by that effect and MediaClip.autoplay is a redundant flag; not confirmed. The XML for rewind-after-playing was not verified against PowerPoint output, so I did not guess it. Needs a real PowerPoint sample.) (MediaClip.autoplay is never wired to the PPTX timing tree; PowerPoint models it as a Play effect in the main sequence, so wiring it needs a design decision about the Animation Pane list) |
| #77 | Animation rewind setting dropped | 2026-10-10 | closed | not checked | - |
| #78 | Tab key in text box | 2026-10-10 | closed | not checked | - |
| #91 | Video does not play in edit mode, slow in show mode (Ubuntu) | 2026-10-10 | open | not yet | investigate |

Not yet reviewed: Reddit, Hacker News, reviews, PRs, discussions, the other open issues (919 open upstream), and the rest of docs/gaps.md.
