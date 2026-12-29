# Development

## Build and test

Requires Rust **1.88 or newer**.

```sh
cargo build --release -p rexecengine-ui -p rexecengine-cli -p rexecengine-debug
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

Check cross-target builds without cross-linkers using `./scripts/cross-check.sh`.

## Packaging

```sh
./scripts/bundle-linux.sh                    # Linux AppImage
./scripts/bundle-macos.sh                    # macOS .app bundle
powershell -File scripts\bundle-windows.ps1  # Windows portable .exe
```

## Rebuilding an installed game after runtime edits

```sh
REXECENGINE_RUNTIME=/path/to/rexecengine-psvita-native rexecenginectl install --rebuild --game <divax|divaf2nd|divaf>
```

Note: avoid setting `CARGO_TARGET_DIR` globally when running `rexecenginectl install --rebuild`, because the generated game binary is also named `divax`.

## Running directly & debugging

```sh
rexecengine-debug debug --game divax
```

Or run a game binary directly with diagnostics:

```sh
REXECENGINE_LOG_FPS=1 REXECENGINE_LOG_PASSES=1 REXECENGINE_LOG_DRAWS=1 REXECENGINE_GPU_TIME=1 \
REXECENGINE_DUMP_DIR=/path/to/dumps \
Game/PCSB01007/bin/divax run \
  --file Game/PCSB01007/exec/eboot.elf \
  --app Game/PCSB01007/app0 \
  --modules Game/PCSB01007/exec/modules \
  --window
```

## Environment variables

| Variable | Effect |
|---|---|
| `REXECENGINE_DATA_DIR` | Override RexecEngine data directory |
| `REXECENGINE_RUNTIME` | Override runtime source path during `install --rebuild` |
| `REXECENGINE_SHOW_FPS=0\|1` | Override initial FPS overlay visibility (`F10` toggles in-game) |
| `REXECENGINE_LOG_FPS=1` | Print periodic `[perf]` frame summaries |
| `REXECENGINE_LOG_PASSES=1` | Print per-pass GPU timings (`all` prints every pass in order) |
| `REXECENGINE_LOG_DRAWS=1` | Print the slowest indexed draws |
| `REXECENGINE_GPU_TIME=1` | Enable GPU frame timing |
| `REXECENGINE_FEEDBACK_LOOP=1` | Use `VK_EXT_attachment_feedback_loop_layout` to avoid self-sampling pass splits/copies |
| `REXECENGINE_DUMP_DIR=<dir>` | Enable `F12` frame dump output directory |
| `REXECENGINE_SHADER_INVARIANT=0\|1` | Override vertex SPIR-V `Invariant`/`NoContraction` |
| `REXECENGINE_SHADER_FAST=0\|1` | Override half-precision sanitization shortcut |
| `REXECENGINE_MAILBOX=1` | Prefer Vulkan MAILBOX present mode |
| `REXECENGINE_FXAA=0` | Disable FXAA in the present pass |
| `REXECENGINE_ALSA_DEVICE=<dev>` | Override Linux ALSA output device |
| `REXECENGINE_VIDEO_ZERO_COPY=0` | Force CPU copies instead of DMA-BUF video import on Linux |
| `REXECENGINE_TEXTURE_MB=<n>` | Override texture cache budget (MiB) |
| `REXECENGINE_PREFETCH=0` | Disable background storage read-ahead |
| `REXECENGINE_TRACE_SOUND=1` | Trace Vorbis stream open/close and audio diagnostics |
| `REXECENGINE_TRACE_AUDIO=1` / `REXECENGINE_TRACE_VIDEO=1` / `REXECENGINE_TRACE_IO=1` | Subsystem tracing |
| `REXECENGINE_RUN_SECONDS=<n>` / `REXECENGINE_PRESS=...` | Scripted run duration and timed button injections |

## CLI developer tools

| Command | Purpose |
|---|---|
| `rexecenginectl doctor` | Inspect data directories and display capabilities |
| `rexecenginectl analyze --file eboot.elf [--json out.json]` | Inspect ELF segments, imports, and discovered functions |
| `rexecenginectl decode --file eboot.elf --at <addr> --count <n>` | Print decoded IR for guest instructions |
| `rexecenginectl dump --file eboot.elf --out words.tsv` | Export decoded instructions for cross-checks |
| `rexecenginectl census --file eboot.elf` | Count unimplemented instruction encodings |
| `rexecenginectl imports --file eboot.elf` | Show statically bound vs trapped imports |
| `rexecenginectl gpu-check`, `gxp`, `compare`, `render` | Inspect GXP shaders and validate translation |

## Contribution rules

- **Never commit game assets, firmware, Sony SDK files, or dumps.**
- **Never patch guest binaries.** Fix timing, display fit, input, and rendering strictly in the native runtime.
