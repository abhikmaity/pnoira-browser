# PNOIRA Stage 2 — Windows CEF bootstrap host

## Target

Build a real Windows x64 client DLL for the pinned CEF 156 runtime, launch it through CEF's official bootstrap executable, forward the bootstrap-owned sandbox context to both process execution and browser-process initialization, and create a first browser window at an HTTPS URL.

## ABI verification

The CEF 156.0.1 headers document this exact Windows entry point:

```c
int RunWinMain(
    HINSTANCE hInstance,
    LPWSTR lpCmdLine,
    int nCmdShow,
    void* sandbox_info,
    cef_version_info_t* version_info
);
```

The fifth parameter is included in the Rust export. Some upstream Rust example code currently shows a four-parameter form; PNOIRA intentionally follows the pinned CEF 156 header instead.

## Runtime design

- The package is a Windows `cdylib`, not a standalone executable.
- CEF's official `bootstrap.exe` is renamed to `pnoira.exe` and loads `pnoira.dll`.
- The bootstrap-provided sandbox pointer is forwarded to `execute_process` and `initialize`.
- `no_sandbox` remains false.
- The same bootstrap executable is used for browser and child processes; no custom browser subprocess path is set.
- The first browser window opens `https://example.com/`.
- Closing the browser window quits the CEF message loop.
- HTTPS certificate validation is not overridden.

## Automated verification

GitHub Actions will:
1. Format-check, compile and test the Rust project on Windows x64.
2. Build and package the CEF client DLL with the official bootstrap and runtime files.
3. Verify the expected files and exported `RunWinMain` symbol.
4. Launch the packaged bootstrap and verify that the process remains alive through the startup window.
5. Upload the bundle as a short-lived CI artifact for local testing.

A successful process smoke test is not proof of visual rendering or a completed website load. The next acceptance check is a real interactive run on Windows and confirmation that the HTTPS test page appears.

## Stage 2 acceptance status

Pending Windows CI. Do not mark this stage complete until the build, packaging, ABI check and launch smoke test pass. A local visual confirmation is still required for full acceptance.
