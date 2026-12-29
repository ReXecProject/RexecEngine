//! The recompilation pipeline lives in `rexecengine-psvita-translate` (see
//! `docs/native-layer.md`); this shim keeps the existing call paths working.

pub use rexecengine_psvita_translate::recompile;
