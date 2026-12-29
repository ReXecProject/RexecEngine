# Linux and Steam Deck

RexecEngine runs natively on **x86-64 Linux** and **Steam Deck** (Desktop and Game Mode).

## Requirements

- x86-64 CPU with SSE4.2 (AVX2 automatically enables `x86-64-v3`).
- Vulkan 1.3 driver (Mesa 22+ for AMD/Intel, NVIDIA 515+).
- glibc 2.34 or newer.
- Rust **1.88+** when building from source.
- Runtime libraries: `libvulkan.so.1`, `libasound.so.2`, `libxkbcommon.so.0`, `libfontconfig.so.1`, `libavcodec` / `libavutil` (loaded via `dlopen`).

## Subsystems

| Subsystem | Crate | Details |
|---|---|---|
| Graphics | `crates/host/linux/rexecengine-vulkan` | Vulkan 1.3 renderer, `naga` WGSL → SPIR-V, pipeline caching |
| Audio | `crates/host/linux/rexecengine-audio-linux` | Direct ALSA output (`hw:` when available, `default` / PipeWire / PulseAudio fallback). Override via `REXECENGINE_ALSA_DEVICE` |
| Video | `crates/host/linux/rexecengine-video-linux` | H.264 decoding via `dlopen`'d `libavcodec` (DMA-BUF zero-copy or CPU fallback) |
| Input | `crates/host/linux/rexecengine-input-linux` | Native kernel `evdev` + `FF_RUMBLE` (including Steam Deck `hid-steam` and `xpad`) |
| Platform | `crates/host/linux/rexecengine-platform-linux` | `CLOCK_MONOTONIC`, thread priority, storage probing, file dialogs |

## Packaging

```sh
./scripts/bundle-linux.sh
```

Produces `target/appimage/DivaX_Native-<version>-x86_64.AppImage`.

## External disk / SD-card-friendly setup

Set `REXECENGINE_DATA_DIR` to store all games, `.build/` workspaces, saves, and logs on an external disk:

```sh
export REXECENGINE_DATA_DIR=/path/to/external-disk/divax-env/data
```
