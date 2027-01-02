# PNOIRA Stage 1 — Rust + CEF Toolchain Spike

## Pinned starting point

- Rust: 1.101.0 (stable, exact toolchain pin).
- Target: `x86_64-pc-windows-msvc`.
- Rust CEF bindings: `cef = 156.7.0+156.0.31` (exact crate version).
- CEF API generation: CEF 156, Chromium branch 8078.
- CEF channel: Extended support. CEF's current branch table identifies M156 as the extended channel.
- Windows CEF bootstrap model: CEF M138+ bootstrap executable plus client DLL. The actual startup ABI is Stage 2.

The crate binding release is pinned to the CEF 156 API generation, not the newer CEF 158 branch. CEF 158 is listed as legacy/unsupported in the current official branch table, so it is not suitable as the foundation for a new browser. The official CEF branch table lists M156 as extended support and M150 as LTS. The CEF binary distribution for M156 must still be confirmed by the Windows build and archive metadata before this spike can pass.

## What this spike proves

The `native` crate imports the public Rust CEF API. The Windows CI job compiles and links it against the downloaded CEF distribution and generated CEF C++ wrapper. The smoke-test executable is not yet a working browser and is not expected to start under the Windows sandbox without CEF bootstrap integration.

## Lockfile bootstrap

This environment cannot run Cargo locally. The first Windows workflow run generates `native/Cargo.lock`, builds with `--locked`, and uploads the generated lockfile as a short-lived artifact for review and committing. Once reviewed and committed, remove the bootstrap generation step and use only `cargo build --locked`.

## Security boundary

- The CEF sandbox feature remains enabled.
- No `no_sandbox` flag or certificate-validation bypass is permitted.
- Stage 2 must use the CEF-supplied Windows bootstrap and pass its sandbox information pointer into both process execution and CEF initialization.
- No website content or native browser UI is implemented in this spike.

## Exit criteria

- [ ] Windows CI completes with a real CEF-linked artifact.
- [ ] Generated Cargo.lock reviewed and committed.
- [ ] Exact CEF archive identity and checksum recorded.
- [ ] Binding/runtime compatibility verified against the supported CEF 156 extended channel.
- [ ] Bootstrap ABI and sandbox startup implemented in Stage 2.

Until these checks pass, Stage 1 is in progress.
