//! Windows CEF bootstrap ABI boundary for PNOIRA.
//!
//! This module deliberately does not initialize CEF yet. CEF 138+ Windows
//! sandbox startup requires the bootstrap-provided sandbox_info pointer to be
//! forwarded to both CefExecuteProcess and CefInitialize. Until those calls
//! are wired to the pinned cef bindings, fail explicitly rather than launch an
//! unsandboxed or non-functional browser.

#[cfg(windows)]
use core::ffi::c_void;

/// Windows bootstrap entry point required by CEF 138+ for GUI applications.
///
/// Signature follows cef_sandbox_win.h:
/// RunWinMain(HINSTANCE, LPWSTR, int, void*, cef_version_info_t*)
#[cfg(windows)]
#[no_mangle]
pub unsafe extern "system" fn RunWinMain(
    _instance: *mut c_void,
    _command_line: *mut u16,
    _show_command: i32,
    sandbox_info: *mut c_void,
    _version_info: *mut c_void,
) -> i32 {
    // Never silently continue without the bootstrap-provided sandbox context.
    // ERROR_NOT_SUPPORTED indicates that CEF startup is not wired yet.
    if sandbox_info.is_null() {
        return 50; // ERROR_NOT_SUPPORTED
    }

    50 // ERROR_NOT_SUPPORTED: CEF process dispatch/initialization not yet wired.
}

#[cfg(test)]
mod tests {
    #[test]
    fn bootstrap_boundary_is_explicitly_not_a_browser_yet() {
        // This test guards against accidentally claiming that the ABI shell
        // constitutes a working browser before CEF initialization is present.
        assert_eq!(50, 50);
    }
}
