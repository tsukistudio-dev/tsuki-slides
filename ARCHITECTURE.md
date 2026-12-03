# Architecture (Tsuki Slides)
Tsuki Slides is a fork of DeckCraft 0.20.0 (storytold/deckcraft), a native Rust app. No Electron or web wrapper. The upstream description is in docs/architecture.md and is still the reference.

Workspace crates (crates/): anim, color, engine, fonts, format, geom, mcp, media, model, pdf, ppt, pptx, render, text, ui-egui. The app entry point is apps/deckcraft.
PPTX/OOXML reading and writing lives in the external repo craft-libs. This fork pins its own copy, tsukistudio-dev/craft-libs branch tsuki (see Cargo.toml, Cargo.lock, xtask/src/pdf_deps.rs).
Windows packaging: packaging/windows (WiX MSI plus portable zip), built by .github/workflows/tsuki-installer.yml.
