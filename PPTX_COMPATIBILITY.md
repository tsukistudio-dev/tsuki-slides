# PPTX compatibility (Tsuki Slides)
Tsuki Slides does not claim PowerPoint parity. Everything below comes from upstream documentation or from our own CI, and none of it was measured by us against real PowerPoint output.

- Upstream's own estimate for file formats is about 58% of PowerPoint parity (estimated, not measured). Details: docs/file-format-parity.md, docs/parity-checklist.md, docs/gaps.md (parts are stale).
- Upstream tests read and write an owned corpus of decks it authored (crates/pptx/tests/it). That corpus is not decks from outside the repo.
- Verified by us in CI: the craft-libs pptx test suite passes (31/31 at fork rev 89f9c1ca), including media options volume, mute, loop, hide and full-screen surviving a write and read.
- Known gaps: media autoplay and rewind are not written or read; SVG pictures render as their PNG fallback; macro-enabled (.pptm) and .odp are not supported; writing legacy .ppt is not supported.
- Not tested: any real-world PowerPoint deck round trip, opening our output in PowerPoint.

## Real-deck corpus sweep (measured)
Run 47559427959, 5 December 2026, `.github/workflows/tsuki-pptx-corpus.yml`.

- Corpus: the LibreOffice test deck collection, `sd/qa/unit/data/pptx` at LibreOffice core commit `318aa2bc87902f156e1185eb2c4446d8b4f42942`. 423 `.pptx` files, 18 MB, downloaded at run time from a pinned commit and never committed here. These are decks people filed bugs about, so they lean toward odd cases rather than typical decks.
- Method: `deckcraft-cli render FILE --all OUT` for every deck on Ubuntu 24.04, with fonts from the pinned craft-fonts checkout. Each deck's exit status, rendered slide count, and the `file.open` report of dropped slides, unreadable media and import warnings were recorded in `results.tsv`.
- Result: 423 of 423 decks opened and rendered every slide. 552 slides in total. Zero dropped slides, zero unreadable pictures or media, zero import warnings, zero non-zero exits.
- Time: the slowest deck took 1.1 s to open and render (3columns); the next four were 0.27 s or less. These are CI runner timings, not desktop timings.

What this does not show: that the slides look like PowerPoint's. Nothing was compared against PowerPoint's own rendering, pixel by pixel or by eye, and nothing was opened in PowerPoint afterwards. The sweep proves the app does not crash on these decks and does not silently lose content, which is what the P0 integrity priority asks for. Visual fidelity is still unmeasured, and the export direction (our .pptx opened in PowerPoint) is still untested.

### Looking at the renders
A count says nothing about whether a slide came out looking right, so the sweep also keeps the PNGs of the five longest decks and the first five by name (run 47560918180, 61 images from 10 decks), and they were looked at.

- A three-column text slide draws its three columns with the text wrapped inside each one.
- An organization chart draws its boxes, colours and elbow connectors.
- A bar chart draws its bars with the right colours, and its labels wrap inside the bars.
- A text-autofit deck draws its title and its six lines.
- A PowerPoint template deck (numbered-circle graphics, drop shadows, footer, background) comes out looking like the deck.
- A deck that exists to test number formats shows the same date in two different formats on two slides, which is what that deck is for.

This is still not a comparison against PowerPoint. Nobody has rendered these same files in PowerPoint and put the two side by side, so "looks like the deck" here means it looks like a slide of that kind, not that it matches PowerPoint's pixels.

### Round trip through our own writer
Same corpus, run 47563772957. Every deck was opened, saved as .pptx with our writer (`deckcraft-cli convert`), then opened again and rendered.

Result: 423 of 423 decks wrote without an error, opened again without an error, and came back with the same number of slides. Nothing was dropped on the second open and nothing was unreadable.

What this does not show: that PowerPoint opens our .pptx. The file went out of our writer and back into our reader, so this proves the writer produces something we can read faithfully, not that PowerPoint accepts it. Opening our output in real PowerPoint is still untested.

## Our writer's output read by two independent readers (measured)
Run 47632139444 for the first measurement, 47636861365 for the measurement after the diagram fix. The sweep keeps the .pptx our writer produced for ten of the corpus decks, next to the originals (`written/` in the run's artifact).

Method, on a Linux box outside CI:
- **LibreOffice** (`soffice --headless --convert-to pdf`) opened both files and rendered them, then the PDFs were compared page by page.
- **python-pptx** opened both files and reported slide count, shape count per slide and text length.

Result on those ten decks:

| check | result |
| --- | --- |
| LibreOffice opens our file | 10 of 10 |
| same page count | 10 of 10 |
| python-pptx opens our file | 10 of 10 |
| same slide count, same shape count per slide, same text length | 10 of 10 |
| same text extracted from LibreOffice's PDF | 10 of 10 (numfmt differs only in a live clock field: 11:21:40 vs 11:21:41) |
| pixel-identical page render | 54 of 61 pages (49 of 61 before the diagram fixes) |

The 7 pages that still differ are 2 pages of numfmt and 5 of slide-section-test, and in every one the only difference is the deck's own live clock field in the footer: the two PDFs were rendered a second apart, so it reads 13:01:42 in one and 13:01:43 in the other. That is the deck's content, not our writer.

The diagram pages had three causes, all found and fixed on 2026-12-06. The writer rebuilt a diagram's data part from its text outline, which drops PowerPoint's presentation points, the links between them, the per-point layout variables and the diagram background (craft-libs 0d6f9ce). It numbered the cached drawing's relationship ahead of the data part, which made LibreOffice ignore the drawing and lay the diagram out itself (same commit). And its rebuilt drawing left out each shape's text rectangle (`dsp:txXfrm`) and vertical anchor, so every centred label was top-aligned (craft-libs 72934a6, tsuki-slides a3e81fa). The data part and the cached drawing are now written back unchanged while they still describe the diagram, and the drawing's relationship is numbered last. Differing pixels at 60 dpi against the original:

| deck | before | data part and numbering fixed | drawing kept as well |
| --- | --- | --- | --- |
| Bar_List | 19107 | 145 | 0 |
| Bullet_Timeline_one_Event | 11244 | 265 | 0 |
| Horizontal_Organization_Chart | 28893 | 3494 | 0 |

All three diagram decks now render identically to the original, page for page. Recorded as T-10 and T-11 in BUG_TRACKER.

One note for anyone re-measuring. The diagnosis first came from substituting parts between the original file and ours by hand, a spliced file. That predicted 145, 2005 and 41779 differing pixels. Those are diagnostics, not measurements of the product: the numbers in the table are the writer's own output, from runs 47636861365 and 47640115534, and where the two disagree the writer's output is the one that counts.

What this does and does not prove: two implementations that are not ours accept our .pptx and read the same slides, the same shapes and the same text out of it, so the package is structurally sound. It still does not prove PowerPoint opens it, and it says nothing about the drawing fidelity of what PowerPoint would show. Untested remains untested.
