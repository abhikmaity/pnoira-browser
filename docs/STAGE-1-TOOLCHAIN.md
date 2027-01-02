# PNOIRA Stage 1 — Rust + CEF Toolchain Spike

## Pinned starting point

- Rust: 1.101.0 (stable, exact toolchain pin).
- Target: `x86_64-pc-windows-msvc`.
- Rust CEF bindings: `cef = 158.1.1+158.0.7` (exact crate version).
- CEF/Chromium API generation: CEF 158 / Chromium 158.0.8127.108.
- Windows CEF bootstrap model: CEF M138+ bootstrap executable plus client DLL. The actual startup ABI is Stage 2, not this smoke test.

The selected binding release matches the CEF 158.0.7 generation. CEF's official branch page currently classifies branch 158 as legacy/unsupported, while the active supported channels are 160 beta, 156 extended and 150 LTS. This is therefore a compatibility spike only, not a release-engine recommendation. Before shipping, Stage 1 must move to a supported CEF channel and matching binding once that binding/runtime pair is published and verified.

## What this spike proves

The `native` crate imports the public Rust CEF API. The Windows CI job compiles and links it against the downloaded CEF distribution and the generated CEF C++ wrapper. The smoke-test executable is not yet a working browser and is not expected to start under the Windows sandbox without the CEF bootstrap integration.

## Why the lockfile is bootstrapped in CI

This environment cannot run Cargo locally. The first Windows workflow run generates `native/Cargo.lock`, builds with `--locked`, and uploads the generated lockfile as a short-lived artifact for review and committing. Subsequent commits must keep the reviewed lockfile in source control and remove the bootstrap generation step.

## Security boundary

- The CEF sandbox feature remains enabled.
- No `no_sandbox` flag or certificate-validation bypass is permitted.
- Stage 2 must use the CEF-supplied Windows bootstrap and pass its sandbox information pointer into both process execution and CEF initialization.
- No website content or native browser UI is implemented in this spike.

## Exit criteria

- [ ] Windows CI completes with a real CEF-linked artifact.
- [ ] Generated Cargo.lock reviewed and committed.
- [ ] Exact CEF archive identity and checksum recorded.
- [ ] Binding/runtime compatibility verified against the chosen supported CEF channel.
- [ ] Bootstrap ABI and sandbox startup implemented in Stage 2.

Until these checks pass, Stage 1 is in progress.
