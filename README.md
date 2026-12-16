[![Clippy check](https://github.com/leirn/nes_emu_rust/actions/workflows/clippy.yml/badge.svg)](https://github.com/leirn/nes_emu_rust/actions/workflows/clippy.yml)
[![Tests](https://github.com/leirn/nes_emu_rust/actions/workflows/tests.yml/badge.svg)](https://github.com/leirn/nes_emu_rust/actions/workflows/tests.yml)

# nes_emu_rust
NES Emulator in Rest

This repository intends to port nes_emu_py once it will be working enough.
This a sandbox to learn programming in Rust.

Current status:
- CPU : cycle accurate, official and unofficial opcodes. Passes nestest and blargg's instruction, timing and interrupt tests
- PPU : background, sprites, VBlank/NMI timing. Open bus not emulated
- APU : 5 channels, frame counter, DMC DMA, audio output
- Inputs : controller 1 and 2
- Mappers : 0 (NROM) and 1 (MMC1)


# Setup development environment

- Go to latest SDL releases : https://github.com/libsdl-org/SDL/releases/tag/release-2.24.0
- Download SDL2-devel-2.x.y-VC.zip
- Copy lib/x64/*.lib into C:\Users\\{Your Username}\\.rustup\toolchains\\{current toolchain}\lib\rustlib\\{current toolchain}\lib

More information on https://crates.io/crates/sdl2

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
