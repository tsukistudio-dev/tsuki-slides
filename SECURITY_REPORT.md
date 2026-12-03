# Security report (Tsuki Slides)
No security audit has been done. Facts: SVG parsing goes through craft-svg's bounded entry point (size, depth and entity limits, drawing memory budget 512 MiB). Releases are not code-signed. Dependencies are those of upstream DeckCraft and craft-libs at the pinned revision.
