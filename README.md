<div align="center">
  <h1>RexecProject Engine</h1>
  <p><strong>Multiplatform static recompilation engine built in Rust.</strong></p>
</div>

---

**RexecEngine** statically recompiles console executables ahead of time into native Rust binaries.
It cleanly separates **common translation and host runtime infrastructure** from **guest console platform crates**, so adding a new system (for example, PS2) only requires adding a new folder under `crates/platforms/<platform>/` implementing `rexecengine-target`.

The first platform backend is **PlayStation Vita** (`crates/platforms/psvita/`).

---

## Architecture

```text
RexecEngine/
├── crates/
│   ├── rexecengine-target/        # TargetPlatform, SyscallTranslator, TargetRegistry traits
│   ├── rexecengine-core/          # Shared settings, paths, display, library & toolchain model
│   ├── rexecengine-platform/      # Host OS facade (clock, threads, storage, display, process)
│   ├── rexecengine-audio/         # Host audio output facade
│   ├── rexecengine-video/         # Shared video picture types
│   ├── rexecengine-input-core/    # Shared controller & haptics types
│   ├── rexecengine-input/         # Host gamepad/input facade
│   ├── rexecengine-gpu/           # Host GPU renderer facade (Vulkan)
│   ├── rexecengine-engine/        # Draw stream, frame clock, shader cache, raster helpers
│   ├── rexecengine-sound/         # Pure-Rust Vorbis & DSP audio pipeline
│   ├── rexecengine-debug/         # Diagnostics & `.rexecsave` container tools
│   ├── rexecengine-cli/           # CLI (`rexecenginectl`)
│   ├── rexecengine-ui/            # Desktop launcher UI (`rexecengine`)
│   ├── platforms/
│   │   └── psvita/                # PlayStation Vita backend
│   │       ├── rexecengine-psvita/            # Facade implementing rexecengine-target
│   │       ├── rexecengine-psvita-loader/     # ELF32/PRX, SCE module info, NID tables
│   │       ├── rexecengine-psvita-analyze/    # ARM/Thumb-2 function discovery
│   │       ├── rexecengine-psvita-rt/         # ARMv7 guest address space & CPU state
│   │       ├── rexecengine-psvita-codegen/    # ARMv7/Thumb-2 -> Rust IR & emitter
│   │       ├── rexecengine-psvita-native/     # Sce* HLE & native replacements
│   │       ├── rexecengine-psvita-boot/       # Module loader, import binder & runner
│   │       └── rexecengine-psvita-translate/  # Static recompilation pipeline
│   └── host/                      # Host OS backends
│       ├── linux/
│       ├── macos/
│       └── windows/
└── docs/
```

---

## Adding a New Target Platform (e.g. PS2)

1. Create `crates/platforms/ps2/` containing its loader, analyzer, runtime, codegen, and syscall translation crates.
2. Add `crates/platforms/ps2/rexecengine-ps2` implementing `rexecengine_target::TargetPlatform` and `rexecengine_target::SyscallTranslator`.
3. Register the crates in the root [Cargo.toml](Cargo.toml).
4. Register the platform in `rexecengine_cli::default_registry()`.

All host OS services (`rexecengine-platform`, `rexecengine-gpu`, `rexecengine-audio`, `rexecengine-input`), UI (`rexecengine-ui`), CLI (`rexecengine-cli`), and diagnostics (`rexecengine-debug`) stay shared.

---

## Building

Requires Rust **1.88 or newer**.

```bash
cargo build --release -p rexecengine-ui -p rexecengine-cli -p rexecengine-debug
```

Outputs under `target/release/`:
- `rexecengine` — desktop launcher UI (Slint)
- `rexecenginectl` — CLI installer, target registry (`rexecenginectl targets`), and recompiler
- `rexecengine-debug` — diagnostic runner

---

## License

AGPL-3.0-only.
