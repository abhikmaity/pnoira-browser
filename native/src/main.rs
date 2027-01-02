//! Stage 1 only: prove the pinned Rust bindings and native CEF libraries
//! compile and link on Windows x64. This is not yet a runnable browser.
//!
//! Windows sandboxed startup is intentionally deferred to Stage 2, where the
//! CEF-provided bootstrap executable and RunWinMain ABI will be integrated.

fn main() {
    // Touch the public API so this is a real linked dependency, not a manifest-only check.
    let _args = cef::args::Args::new();
    println!("PNOIRA CEF toolchain smoke test; runtime startup is not implemented yet.");
}
