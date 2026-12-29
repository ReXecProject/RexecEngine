//! Generic target-platform abstractions for RexecEngine.
//!
//! RexecEngine separates **common static binary translation infrastructure**
//! (host OS backends, GPU/audio/video/input facades, UI/CLI, diagnostics, and
//! syscall translation contracts) from **guest platform implementations**
//! under `crates/platforms/<platform>/`.
//!
//! Adding a new console target (for example, PS2) only requires adding a new
//! crate under `crates/platforms/ps2/` that implements [`TargetPlatform`] and
//! [`SyscallTranslator`], then registering its descriptor with [`TargetRegistry`].

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Supported guest CPU architectures.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GuestArch {
    /// ARMv7-A / Thumb-2 (e.g. PlayStation Vita).
    ArmV7,
    /// MIPS R5900 Emotion Engine (future PlayStation 2 target).
    MipsR5900,
    /// MIPS R4000 / Allegrex (future PSP target).
    MipsR4000,
    /// Other custom or experimental architecture.
    Custom(String),
}

/// Static metadata describing a guest platform supported by RexecEngine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetDescriptor {
    /// Stable lowercase identifier (e.g. `"psvita"`, `"ps2"`).
    pub id: String,
    /// Human-readable platform name (e.g. `"PlayStation Vita"`).
    pub display_name: String,
    /// Primary guest CPU architecture.
    pub arch: GuestArch,
    /// Executable formats recognized by this platform (e.g. `["ELF32", "PRX", "SELF"]`).
    pub binary_formats: Vec<String>,
}

/// Error returned by platform loading, analysis, translation, or syscall dispatch.
#[derive(Debug, Error)]
pub enum TargetError {
    #[error("unsupported binary format for platform {platform}: {detail}")]
    UnsupportedFormat { platform: String, detail: String },
    #[error("translation failed on {platform}: {detail}")]
    Translation { platform: String, detail: String },
    #[error("unhandled guest syscall 0x{id:08x} ({name}) on {platform}")]
    UnhandledSyscall {
        platform: String,
        id: u32,
        name: String,
    },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Other(String),
}

/// Result alias for target-platform operations.
pub type TargetResult<T> = Result<T, TargetError>;

/// Summary of a guest binary loaded and analyzed by a platform backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadedImageInfo {
    pub path: PathBuf,
    pub format: String,
    pub entry_point: u64,
    pub section_count: usize,
    pub import_count: usize,
    pub export_count: usize,
}

/// Request passed to a platform's static recompilation pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub input_executable: PathBuf,
    pub output_dir: PathBuf,
    pub module_dirs: Vec<PathBuf>,
    pub title_id: Option<String>,
}

/// Output summary produced by a platform's static recompilation pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateReport {
    pub platform_id: String,
    pub output_dir: PathBuf,
    pub function_count: usize,
    pub generated_files: usize,
}

/// Common representation of a guest system call / HLE import invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyscallCall<'a> {
    /// Platform-specific numeric identifier (e.g. PS Vita NID, PS2 syscall id).
    pub id: u32,
    /// Optional resolved symbolic name.
    pub name: Option<&'a str>,
    /// Up to 8 register arguments normalized to `u64`.
    pub args: [u64; 8],
}

/// Result of translating a guest system call into host runtime behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallOutcome {
    /// Handled cleanly with a scalar return value.
    Handled(i64),
    /// Guest requested process/thread exit with code.
    Exit(i32),
    /// Syscall is not yet implemented by this platform backend.
    Unhandled,
}

/// Common contract for translating guest OS / firmware system calls into
/// host runtime services provided by RexecEngine.
pub trait SyscallTranslator {
    /// Short platform identifier matching [`TargetDescriptor::id`].
    fn platform_id(&self) -> &str;

    /// Dispatch a single guest syscall or imported firmware function.
    fn translate_syscall(&mut self, call: SyscallCall<'_>) -> TargetResult<SyscallOutcome>;
}

/// Primary contract implemented by each guest platform crate under
/// `crates/platforms/<platform>/`.
pub trait TargetPlatform {
    /// Static platform metadata.
    fn descriptor(&self) -> TargetDescriptor;

    /// Check whether this platform can inspect or translate the given binary path.
    fn supports_binary(&self, path: &Path) -> bool;

    /// Parse metadata for a guest executable without running full code generation.
    fn inspect_binary(&self, path: &Path) -> TargetResult<LoadedImageInfo>;

    /// Statically translate a guest executable and its modules into native Rust output.
    fn translate(&self, req: &TranslateRequest) -> TargetResult<TranslateReport>;
}

/// Registry of available guest platform backends compiled into RexecEngine.
#[derive(Default)]
pub struct TargetRegistry {
    platforms: Vec<Box<dyn TargetPlatform>>,
}

impl TargetRegistry {
    pub fn new() -> Self {
        Self {
            platforms: Vec::new(),
        }
    }

    pub fn register<P: TargetPlatform + 'static>(&mut self, platform: P) {
        self.platforms.push(Box::new(platform));
    }

    pub fn descriptors(&self) -> Vec<TargetDescriptor> {
        self.platforms.iter().map(|p| p.descriptor()).collect()
    }

    pub fn find(&self, id: &str) -> Option<&dyn TargetPlatform> {
        self.platforms
            .iter()
            .find(|p| p.descriptor().id == id)
            .map(|p| p.as_ref())
    }

    pub fn detect(&self, path: &Path) -> Option<&dyn TargetPlatform> {
        self.platforms
            .iter()
            .find(|p| p.supports_binary(path))
            .map(|p| p.as_ref())
    }
}
