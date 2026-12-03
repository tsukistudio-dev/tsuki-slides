# Changelog (Tsuki Slides)
## Unreleased
- Rebrand: product name, window/title bar text, About, installer metadata, links, original icon.
- Windows: relaunch once with WGPU_BACKEND=dx12 when unset, to avoid Vulkan driver crashes (upstream #40, #59). Disable with TSUKI_NO_GPU_RELAUNCH=1. Not yet tested on affected hardware.
- Removed ArtCraft trademark logo files.
- PPTX (upstream #74): media volume, mute, Loop until Stopped, Hide While Not Playing and Play Full Screen are now written to the slide timing tree, so they survive save and reopen. Implemented in the Tsuki fork of craft-libs (github.com/tsukistudio-dev/craft-libs, branch tsuki) with a round-trip test (audio and video). The `autoplay` and `rewind` flags from the issue are NOT yet covered.
- Binaries are packaged as tsuki-slides.exe / tsuki-slides-cli.exe.
