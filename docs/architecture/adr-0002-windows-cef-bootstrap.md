# ADR-0002: Windows CEF bootstrap and sandbox

- Status: Accepted for Stage 2
- Date: 2027-01-01
- Scope: Windows x64 runtime entry point and CEF process startup

## Context

The Stage 1 CI result proves that the pinned Rust binding can be checked and tested by Cargo on a Windows runner. It does not prove that a CEF runtime is bundled, that a browser window can be created, or that renderer processes are sandboxed.

PNOIRA targets CEF 158. CEF's Windows sandbox integration changed in M138: the supported distribution provides bootstrap executables, and the client application is built as a DLL exporting RunWinMain or RunConsoleMain. The bootstrap executable supplies the sandbox information pointer. The client must pass that pointer to both CEF execute-process and initialize calls.

A plain Rust executable that passes a null sandbox pointer or sets no_sandbox would not satisfy PNOIRA's security requirement. We will not disable the Chromium sandbox to simplify the first launch.

## Decision

1. Keep the cef Rust binding pinned to the matching CEF 158 API line.
2. Build the Rust browser host as a Windows DLL with the documented bootstrap entry point ABI.
3. Package the matching CEF-provided Windows bootstrap executable and CEF runtime/resources alongside the client DLL.
4. Use the sandbox information pointer supplied by the bootstrap for both subprocess dispatch and browser-process initialization.
5. Keep the CEF runtime version pinned to the Rust bindings and record its Chromium version in release metadata.
6. Use a native child browser window hosted inside a native PNOIRA window. Do not use software off-screen rendering for the initial Windows path because it adds a frame-copy/compositing cost and is unnecessary for this target.
7. Do not add browser-chrome JavaScript/native bridges until a narrow, typed message boundary and origin policy are designed.

## Stage 2 implementation sequence

1. Verify the exact CEF 158 Windows binary distribution and its bootstrap executable names, runtime files and licenses.
2. Add the Rust DLL crate target and exported bootstrap ABI, with compile-time ABI checks where practical.
3. Add a Windows CI job that builds the DLL and validates exported symbols.
4. Add runtime bundling and verify required files are present in the packaged artifact.
5. Implement the native top-level window and CEF child browser view.
6. Exercise a real HTTPS page, close/shutdown lifecycle, and subprocess startup on a Windows runner or interactive Windows test machine.

## Acceptance criteria

Stage 2 is not complete until a Windows package starts through the supported bootstrap, initializes CEF with sandbox information, renders a real HTTPS page with normal certificate validation, and shuts down cleanly. A successful cargo check alone is not sufficient.

## References

- CEF sandbox setup: https://chromiumembedded.github.io/cef/sandbox_setup
- CEF Rust bindings: https://docs.rs/cef/158.1.1/cef/
- CEF general usage: https://chromiumembedded.github.io/cef/general_usage
