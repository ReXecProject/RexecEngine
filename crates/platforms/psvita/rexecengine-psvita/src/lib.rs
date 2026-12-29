//! PlayStation Vita target platform implementation for RexecEngine.
//!
//! All PS Vita-specific static translation crates live alongside this crate under
//! `crates/platforms/psvita/`:
//! - [`loader`] (`rexecengine-psvita-loader`): ELF32/PRX, SCE module info, NID tables
//! - [`analyze`] (`rexecengine-psvita-analyze`): ARM/Thumb-2 function discovery
//! - [`rt`] (`rexecengine-psvita-rt`): ARMv7 guest address space & CPU state
//! - [`codegen`] (`rexecengine-psvita-codegen`): ARMv7/Thumb-2 -> Rust IR & emitter
//! - [`native`] (`rexecengine-psvita-native`): Sce* HLE & native engine replacements
//! - [`boot`] (`rexecengine-psvita-boot`): module loader, import binder, runner
//! - [`translate`] (`rexecengine-psvita-translate`): static recompilation pipeline

use std::path::Path;

pub use rexecengine_psvita_analyze as analyze;
pub use rexecengine_psvita_boot as boot;
pub use rexecengine_psvita_codegen as codegen;
pub use rexecengine_psvita_loader as loader;
pub use rexecengine_psvita_native as native;
pub use rexecengine_psvita_rt as rt;
pub use rexecengine_psvita_translate as translate;

use rexecengine_target::{
    GuestArch, LoadedImageInfo, SyscallCall, SyscallOutcome, SyscallTranslator, TargetDescriptor,
    TargetError, TargetPlatform, TargetResult, TranslateReport, TranslateRequest,
};

/// PlayStation Vita target backend registered in [`rexecengine_target::TargetRegistry`].
#[derive(Debug, Default, Clone, Copy)]
pub struct PsVitaPlatform;

impl PsVitaPlatform {
    pub const ID: &'static str = "psvita";

    pub fn new() -> Self {
        Self
    }
}

impl TargetPlatform for PsVitaPlatform {
    fn descriptor(&self) -> TargetDescriptor {
        TargetDescriptor {
            id: Self::ID.to_string(),
            display_name: "PlayStation Vita".to_string(),
            arch: GuestArch::ArmV7,
            binary_formats: vec![
                "ELF32".to_string(),
                "PRX".to_string(),
                "SELF".to_string(),
                "SUPRX".to_string(),
            ],
        }
    }

    fn supports_binary(&self, path: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        let lower = name.to_ascii_lowercase();
        lower == "eboot.bin"
            || lower.ends_with(".elf")
            || lower.ends_with(".prx")
            || lower.ends_with(".suprx")
            || lower.ends_with(".self")
    }

    fn inspect_binary(&self, path: &Path) -> TargetResult<LoadedImageInfo> {
        let bytes = std::fs::read(path)?;
        let elf = loader::elf::Elf32::parse(bytes).map_err(|e| TargetError::UnsupportedFormat {
            platform: Self::ID.to_string(),
            detail: e.to_string(),
        })?;
        Ok(LoadedImageInfo {
            path: path.to_path_buf(),
            format: "ELF32/PRX".to_string(),
            entry_point: u64::from(elf.entry),
            section_count: elf.segments.len(),
            import_count: 0,
            export_count: 0,
        })
    }

    fn translate(&self, req: &TranslateRequest) -> TargetResult<TranslateReport> {
        Err(TargetError::Translation {
            platform: Self::ID.to_string(),
            detail: format!(
                "invoke rexecengine_psvita::translate pipeline for {} -> {}",
                req.input_executable.display(),
                req.output_dir.display()
            ),
        })
    }
}

/// NID-based system call / HLE import translator entry point for PlayStation Vita.
#[derive(Debug, Default)]
pub struct PsVitaSyscallTranslator;

impl SyscallTranslator for PsVitaSyscallTranslator {
    fn platform_id(&self) -> &str {
        PsVitaPlatform::ID
    }

    fn translate_syscall(&mut self, call: SyscallCall<'_>) -> TargetResult<SyscallOutcome> {
        // NID resolution and Sce* dispatch live in `rexecengine-psvita-boot` and
        // `rexecengine-psvita-native`; this trait impl connects them to the common
        // RexecEngine target interface.
        let _ = call;
        Ok(SyscallOutcome::Unhandled)
    }
}
