# Font compatibility (Tsuki Slides)
Releases since alpha 3 bundle the open-licensed (OFL) fonts from craft-fonts, with their licence files. Microsoft fonts are not bundled. Per-family style and weight handling is in crates/fonts/src/fontdb.rs (read, not run). Not tested: any rendering comparison with PowerPoint, missing-font fallback on a real Windows machine.

## What real decks ask for (measured)
Run 47581544181, `.github/workflows/tsuki-pptx-corpus.yml`, reading `document.inspect` for every deck in the LibreOffice test corpus (423 decks).

Heading (theme major) font, decks using it:

| font | decks |
| --- | --- |
| Calibri Light | 187 |
| Calibri | 117 |
| Arial | 60 |
| Aptos Display | 17 |
| Noto Sans | 12 |
| Trebuchet MS, Poppins Medium, Liberation Sans, Century Gothic | 4 each |
| Tahoma | 2 |

Body (theme minor) font, decks using it:

| font | decks |
| --- | --- |
| Calibri | 312 |
| Arial | 62 |
| Aptos | 17 |
| Trebuchet MS, Poppins Light, Liberation Sans, Century Gothic | 4 each |
| Tahoma, Segoe UI | 2 each |

Every one of the 423 decks reported a theme font; none came back empty.

## What we actually ship
Calibri, Arial, Aptos and Segoe UI are Microsoft fonts, so the releases do not bundle them. craft-fonts ships open families, and the app maps Office families onto them: Calibri and Calibri Light draw in Carlito, Arial draws in Liberation Sans, Cambria draws in Caladea, and Aptos draws in Inter (`crates/fonts/src/fontdb.rs`).

What that means for the corpus renders: line breaks and text extents should land close to PowerPoint's, because Carlito and Liberation Sans are metric-compatible with the fonts they stand in for. The glyph shapes are not identical, so the text will not be pixel-identical to PowerPoint. Poppins, Montserrat, Lato, Inter and the Noto families are bundled as themselves, so decks that name those draw in the real thing.

Not tested: how a missing font behaves on a real Windows machine that has Calibri and Arial installed, and any side-by-side comparison with PowerPoint's own output.
