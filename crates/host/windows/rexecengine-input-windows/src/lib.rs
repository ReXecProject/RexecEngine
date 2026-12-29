//! Windows XInput + WinRT gamepad backend for `rexecengine-input`.

#[cfg(windows)]
mod imp;
#[cfg(windows)]
pub use imp::*;

#[cfg(not(windows))]
pub use stub::*;

#[cfg(not(windows))]
mod stub {
    use rexecengine_core::GamepadLayout;
    use rexecengine_input_core::{Controller, Pulse, Target};

    pub fn monitor_background() {}

    pub fn controllers(_layout: GamepadLayout) -> Vec<Controller> {
        Vec::new()
    }

    pub fn rumble(_target: Target, _pulse: Pulse) -> bool {
        false
    }

    pub fn stop(_target: Target) {}
}
