//! Sandboxed Windows CEF host for PNOIRA.
//!
//! CEF 156's bootstrap ABI supplies the sandbox context and version info.
//! Keep the context alive for the entire CEF process startup sequence.

use cef::*;

wrap_life_span_handler! {
    struct PnoiraLifeSpanHandler;

    impl LifeSpanHandler {
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            quit_message_loop();
        }
    }
}

wrap_client! {
    struct PnoiraClient;

    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(PnoiraLifeSpanHandler::new())
        }
    }
}

wrap_browser_process_handler! {
    struct PnoiraBrowserProcessHandler;

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            let window_info = WindowInfo {
                // CEF DEFAULT uses Chromium browser chrome. PNOIRA owns its
                // navigation UI, so use the Alloy runtime style instead.
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            }
            .set_as_popup(Default::default(), "PNOIRA Browser");
            let browser_settings = BrowserSettings::default();
            let start_url = CefString::from("https://example.com/");
            let mut client = PnoiraClient::new();

            let created = browser_host_create_browser(
                Some(&window_info),
                Some(&mut client),
                Some(&start_url),
                Some(&browser_settings),
                None,
                None,
            );
            if created == 0 {
                quit_message_loop();
            }
        }
    }
}

wrap_app! {
    struct PnoiraApp;

    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(PnoiraBrowserProcessHandler::new())
        }
    }
}

fn run_cef(instance: sys::HINSTANCE, sandbox_info: *mut u8) -> i32 {
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);

    let main_args = MainArgs { instance };
    let args = args::Args::from(main_args);
    let Some(_command_line) = args.as_cmd_line() else {
        return 10;
    };

    // The same bootstrap executable is used for browser and child processes.
    let process_result = execute_process(Some(args.as_main_args()), None, sandbox_info);
    if process_result >= 0 {
        return process_result;
    }

    let mut app = PnoiraApp::new();
    let settings = Settings {
        no_sandbox: 0,
        ..Default::default()
    };

    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        sandbox_info,
    ) != 1
    {
        return 11;
    }

    run_message_loop();
    shutdown();
    0
}

/// CEF 156's official Windows bootstrap ABI has five parameters. Some older
/// Rust examples omit the final version-info pointer; PNOIRA follows the
/// header shipped with the pinned CEF generation.
#[cfg(target_os = "windows")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RunWinMain(
    instance: sys::HINSTANCE,
    _command_line: *mut u16,
    _command_show: i32,
    sandbox_info: *mut u8,
    _version_info: *mut std::ffi::c_void,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_cef(instance, sandbox_info)
    }))
    .unwrap_or(12)
}

#[cfg(not(target_os = "windows"))]
compile_error!("PNOIRA's current native host targets Windows x64 only.");
