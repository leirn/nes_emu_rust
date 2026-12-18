[![Clippy check](https://github.com/leirn/nes_emu_rust/actions/workflows/clippy.yml/badge.svg)](https://github.com/leirn/nes_emu_rust/actions/workflows/clippy.yml)
[![Tests](https://github.com/leirn/nes_emu_rust/actions/workflows/tests.yml/badge.svg)](https://github.com/leirn/nes_emu_rust/actions/workflows/tests.yml)

# nes_emu_rust
NES Emulator in Rest

This repository intends to port nes_emu_py once it will be working enough.
This a sandbox to learn programming in Rust.

Current status:
- CPU : cycle accurate, official and unofficial opcodes. Passes nestest and blargg's instruction, timing and interrupt tests. The core lives in its own crate, [cpu-6502](https://github.com/leirn/cpu-6502)
- PPU : background, sprites, VBlank/NMI timing. Open bus not emulated
- APU : 5 channels, frame counter, DMC DMA, audio output
- Inputs : controller 1 and 2
- Mappers : 0 (NROM) and 1 (MMC1)


# Setup development environment

- Go to latest SDL releases : https://github.com/libsdl-org/SDL/releases/tag/release-2.24.0
- Download SDL2-devel-2.x.y-VC.zip
- Copy lib/x64/*.lib into C:\Users\\{Your Username}\\.rustup\toolchains\\{current toolchain}\lib\rustlib\\{current toolchain}\lib

More information on https://crates.io/crates/sdl2

# Build on Windows

SDL2 is not stored in this repository. Download the official development libraries once,
from PowerShell:

```
./scripts/setup-sdl2-windows.ps1
```

The script checks the archive checksums, puts the import libraries in `sdl2/` (used by
`build.rs`) and `SDL2.dll` next to `Cargo.toml`, where `cargo run` finds it. Both are
ignored by git.

# Releases

Pushing a tag `v*` runs the `Release` workflow: it builds a Windows package (executable
and SDL2 DLL, with the SDL license) and a Linux package (executable using the system
`libsdl2-2.0-0`) and attaches them to a GitHub release.

# Tests

Test ROMs are not stored in the repository. Download them once, then run the tests:

```
tests/download_test_roms.sh
cargo test --release
```

- `tests/cpu.rs` compares the execution of nestest.nes with the reference log of a real NES.
- `tests/blargg.rs` runs blargg's test ROMs, which report their result in cartridge RAM at $6000.
  Tests that do not pass yet are ignored with the reason: `cargo test --release -- --ignored` lists the remaining work.

On Linux without a display, run the tests with `xvfb-run -a` and `SDL_AUDIODRIVER=dummy`, as the CI does.
The display uses the GPU through [retro-render](https://github.com/leirn/retro-render) (wgpu): without
a GPU, install a software Vulkan driver (`mesa-vulkan-drivers` on Debian/Ubuntu).
