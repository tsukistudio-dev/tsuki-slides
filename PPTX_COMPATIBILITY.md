# PPTX compatibility (Tsuki Slides)
Tsuki Slides does not claim PowerPoint parity. Everything below comes from upstream documentation or from our own CI, and none of it was measured by us against real PowerPoint output.

- Upstream's own estimate for file formats is about 58% of PowerPoint parity (estimated, not measured). Details: docs/file-format-parity.md, docs/parity-checklist.md, docs/gaps.md (parts are stale).
- Upstream tests read and write an owned corpus of decks it authored (crates/pptx/tests/it). That corpus is not decks from outside the repo.
- Verified by us in CI: the craft-libs pptx test suite passes (31/31 at fork rev 89f9c1ca), including media options volume, mute, loop, hide and full-screen surviving a write and read.
- Known gaps: media autoplay and rewind are not written or read; SVG pictures render as their PNG fallback; macro-enabled (.pptm) and .odp are not supported; writing legacy .ppt is not supported.
- Not tested: any real-world PowerPoint deck round trip, opening our output in PowerPoint.
