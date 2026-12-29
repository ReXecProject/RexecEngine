# Architecture

RexecEngine splits cleanly into a **platform-independent core** (recompiler, runtime, Vita HLE, shader translation) and **per-OS backends** under `crates/platform/<os>/` for the three supported desktop platforms: **Linux**, **macOS**, and **Windows**.

## Data flow

```text
Decrypted game folder (app0/, exec/eboot.elf, sce_sys/param.sfo)
        │
        ▼
  rexecengine-psvita-loader / rexecengine-psvita-analyze   (ELF segments, imports, function discovery)
        │
        ▼
  rexecengine-psvita-codegen / rexecengine-psvita-translate (ARMv7 Thumb-2 / VFP / NEON -> sharded Rust g00..g47)
        │
        ▼
  cargo build --release          (links g00..g47 + rexecengine-psvita-rt + rexecengine-psvita-native + rexecengine-vulkan)
        │
        ▼
  Native game binary             (Linux ELF, macOS .app, or Windows .exe)
```

`rexecenginectl install` runs this pipeline natively for the host operating system.

## Workspace crates

| Crate | Role |
|---|---|
| `rexecengine-core` | Game catalog (`RexecEngine`, `DivaF2nd`, `DivaF`), `param.sfo` reader, TOML settings, data paths, install stages, toolchain detection |
| `rexecengine-psvita-loader` | ELF/PRX segment loader, `sceModuleInfo` parser, NID map (`nidmap.tsv`) |
| `rexecengine-psvita-analyze` | Static ARM/Thumb-2 control-flow discovery and function range solver |
| `rexecengine-psvita-codegen` | Thumb-2 / VFPv3 / NEON decoder, IR builder, reference IR executor, sharded Rust code generator |
| `rexecengine-psvita-translate` | Emits the generated Cargo workspace (`g00` … `g47` + `divax`) for a game |
| `rexecengine-psvita-rt` | 4 GiB guest memory, CPU register state, ALU/VFP/NEON semantics, atomics, write watches |
| `rexecengine-psvita-native` | Clean-room PS Vita OS/library HLE, `SceLibc` routines, `gfx` overrides, `vorbis_hook`, and optional DIVA X fast paths (`__PROTECT_GAME_REXECENGINE_HYPHEN__`) |
| `rexecengine-sound` | Shared `sceNgs`/`sceAudioOut` HLE, HEVAG/PCM DSP, pure-Rust Symphonia Vorbis streaming |
| `rexecengine-psvita-boot` | Process bootstrap, module loader, frame pacer, movie pacing, storage prefetcher |
| `rexecengine-engine` | GXP shader parser, USSE → WGSL/MSL translators, texture decoders, shader cache, `FrameClock` |
| `rexecengine-gpu` | Common renderer facade selecting `rexecengine-vulkan` (Linux, macOS via KosmicKrisp, Windows) or software fallback |
| `rexecengine-audio` | Audio output facade selecting `rexecengine-audio-{linux,macos,windows}` |
| `rexecengine-video` | Shared H.264 picture types and Vulkan video decode helpers |
| `rexecengine-input` / `rexecengine-input-core` | Controller facade, remapping, layouts, and haptics |
| `rexecengine-platform` | OS services facade (high-res clock, thread priority, storage probing, file dialogs) |
| `rexecengine-cli` | `rexecenginectl` CLI, game host `main_with_game`, installer, and shared game window |
| `rexecengine-debug` | Diagnostic runner (`trace`, `debug`, `profile`, `save`, `analyze`) |
| `rexecengine-ui` | Slint desktop launcher (`RexecEngine`) |

## Per-OS backends (`crates/platform/`)

| OS | Crates |
|---|---|
| `linux/` | `rexecengine-vulkan`, `rexecengine-platform-linux`, `rexecengine-audio-linux`, `rexecengine-video-linux`, `rexecengine-input-linux` |
| `macos/` | `rexecengine-platform-macos`, `rexecengine-audio-macos`, `rexecengine-video-macos`, `rexecengine-input-macos` (uses `rexecengine-vulkan` via KosmicKrisp) |
| `windows/` | `rexecengine-platform-windows`, `rexecengine-audio-windows`, `rexecengine-video-windows`, `rexecengine-input-windows` (uses `rexecengine-vulkan`) |
