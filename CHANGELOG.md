# Changelog (Tsuki Slides)
## Unreleased
- Rebrand: product name, window/title bar text, About, installer metadata, links, original icon.
- Windows: relaunch once with WGPU_BACKEND=dx12 when unset, to avoid Vulkan driver crashes (upstream #40, #59). Disable with TSUKI_NO_GPU_RELAUNCH=1. Not yet tested on affected hardware.
- Removed ArtCraft trademark logo files.
