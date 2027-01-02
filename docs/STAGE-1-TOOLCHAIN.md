# PNOIRA Stage 1 — Rust + CEF Toolchain Spike

## Pinned starting point

- Rust: 1.101.0 (stable, exact toolchain pin).
- Target: `x86_64-pc-windows-msvc`.
- Rust CEF bindings: `cef = 156.7.0+156.0.31`, pinned in `native/Cargo.lock`.
- CEF API generation: CEF 156, Chromium branch 8078.
- CEF channel: Extended support. CEF's current branch table identifies M156 as the extended channel.
- Windows CEF bootstrap model: CEF M138+ bootstrap executable plus client DLL. Actual startup ABI remains Stage 2.

The binding was selected from the CEF 156 generation rather than CEF 158, which the current official branch table lists as legacy/unsupported. The exact resolved crate versions and registry checksums are recorded in `native/Cargo.lock`.

## Verified build

GitHub Actions run [53264724770](https://github.com/abhikmaity/pnoira-browser/actions/runs/53264724770) completed successfully on Windows x64:

- Rust 1.101.0 installed.
- MSVC x64 environment initialized.
- CEF Rust bindings and `cef-dll-sys` compiled.
- The smoke-test executable linked against the CEF import libraries and generated `libcef_dll_wrapper`.
- Rust tests passed.
- `native/Cargo.lock` is committed and CI now builds with `--locked`.

This proves the Rust binding + native CEF compile/link path works on the Windows runner. It does **not** prove the application launches a CEF window or renders a website. The smoke executable is not a browser.

## Follow-up release attestation

The CI compile proves the CEF distribution was obtained and used, but this run did not separately publish the downloaded archive's filename and SHA-256 digest. Record those details when the runtime bundle is assembled and before any public release. This is a packaging/release verification item, not a reason to misrepresent the compile/link result.

## Security boundary

- The CEF sandbox feature remains enabled in the Rust dependency.
- No `no_sandbox` flag or certificate-validation bypass is permitted.
- Stage 2 must use the CEF-supplied Windows bootstrap and pass its sandbox information pointer into both process execution and CEF initialization.
- No website content or native browser UI is implemented in this spike.

## Stage 1 result

**Compile/link gate passed.** Rust 1.101.0, the pinned CEF 156 binding, Windows x64 MSVC, and the CEF wrapper all built successfully in GitHub Actions. The project can proceed to Stage 2: native Windows CEF host and sandboxed startup.
