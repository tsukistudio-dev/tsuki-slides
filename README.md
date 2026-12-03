# Tsuki Slides

A native, open-source presentation app by **Tsuki Studio**, written in Rust. It is a fork of
[DeckCraft](https://github.com/storytold/deckcraft) (MIT OR Apache-2.0), aimed at being a
trustworthy alternative to Microsoft PowerPoint for real decks. Not affiliated with Microsoft.

Status: early work in progress. See [PROJECT_STATUS.md](PROJECT_STATUS.md) for what is verified,
[USER_FEEDBACK.md](USER_FEEDBACK.md) for upstream issues we track, and
[KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) for what does not work yet. The original upstream
README is kept in [docs/UPSTREAM_README.md](docs/UPSTREAM_README.md).

Build: `cargo build --release -p deckcraft -p deckcraft-cli` (Rust 1.95+). Windows builds are
produced by the `Tsuki build` GitHub Actions workflow.

Licenses: MIT OR Apache-2.0. Upstream copyright notices are preserved in LICENSE-MIT,
LICENSE-APACHE, NOTICE and ATTRIBUTION.md. See [LICENSES.md](LICENSES.md).
