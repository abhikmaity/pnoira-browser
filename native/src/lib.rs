//! Sandboxed Windows CEF host and first native PNOIRA navigation shell.

mod tabs;

use cef::*;
use std::{cell::RefCell, ffi::c_void, ptr::{null, null_mut}, sync::atomic::{AtomicIsize, Ordering}};
use windows_sys::Win32::{
    Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::{CreateSolidBrush, COLOR_WINDOW},
    Graphics::Dwm::DwmSetWindowAttribute,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Controls::SetWindowTheme, WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW,
        GetWindow, LoadCursorW, MoveWindow, PostQuitMessage, RegisterClassW, SendMessageW,
        SetWindowTextW, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW,
        CW_USEDEFAULT, GW_CHILD, GW_HWNDNEXT, IDC_ARROW, MSG, SW_SHOW, WNDCLASSW,
        WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_SIZE, WS_BORDER, WS_CHILD, WS_CLIPCHILDREN,
        WS_CLIPSIBLINGS, WS_OVERLAPPEDWINDOW, WS_TABSTOP, WS_VISIBLE, ES_AUTOHSCROLL,
        BS_PUSHBUTTON,
    }},
};

const ID_BACK: usize = 1001;
const ID_FORWARD: usize = 1002;
const ID_RELOAD: usize = 1003;
const ID_ADDRESS: usize = 1004;
const ID_GO: usize = 1005;
const ID_NEW_TAB: usize = 1006;
const ID_TAB_BASE: usize = 2000;
const ID_CLOSE_BASE: usize = 3000;
const TABBAR_HEIGHT: i32 = 38;
const TOOLBAR_HEIGHT: i32 = 54;
const CONTENT_TOP: i32 = TABBAR_HEIGHT + TOOLBAR_HEIGHT;
const TAB_BG: u32 = 0x0015_15_13;
const TAB_ACTIVE_BG: u32 = 0x0028_28_25;
const TAB_TEXT: u32 = 0x00E8_E8_E8;
static TAB_BRUSH: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_TAB_BRUSH: AtomicIsize = AtomicIsize::new(0);
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const CHROME_BG: u32 = 0x001B_1B_19;
const CHROME_TEXT: u32 = 0x00F5_F5_F5;
static CHROME_BRUSH: AtomicIsize = AtomicIsize::new(0);

static CONTENT_HWND: AtomicIsize = AtomicIsize::new(0);
static ADDRESS_HWND: AtomicIsize = AtomicIsize::new(0);
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static PLUS_TAB_HWND: AtomicIsize = AtomicIsize::new(0);
static NEXT_TAB_BUTTON_ID: AtomicIsize = AtomicIsize::new(ID_TAB_BASE as isize);

#[derive(Clone)]
struct BrowserEntry {
    browser: Browser,
    host: HWND,
    button: HWND,
    button_id: usize,
    close_button: HWND,
    close_id: usize,
}

#[derive(Default)]
struct BrowserRegistry {
    entries: Vec<BrowserEntry>,
    selected: usize,
}

impl BrowserRegistry {
    fn insert(&mut self, browser: Browser, host: HWND, button: HWND, button_id: usize, close_button: HWND, close_id: usize) {
        for entry in &self.entries { unsafe { ShowWindow(entry.host, 0); } }
        self.entries.push(BrowserEntry { browser, host, button, button_id, close_button, close_id });
        self.selected = self.entries.len().saturating_sub(1);
        unsafe { ShowWindow(host, SW_SHOW); }
        self.layout_buttons();
    }

    fn select_button(&mut self, button_id: usize) {
        if let Some(index) = self.entries.iter().position(|entry| entry.button_id == button_id) {
            self.selected = index;
            for (i, entry) in self.entries.iter().enumerate() {
                unsafe { ShowWindow(entry.host, if i == index { SW_SHOW } else { 0 }); }
            }
        }
    }

    fn layout_buttons(&self) {
        for (index, entry) in self.entries.iter().enumerate() {
            unsafe {
                MoveWindow(entry.button, 106 + index as i32 * 154, 5, 118, 28, 1);
                MoveWindow(entry.close_button, 226 + index as i32 * 154, 5, 30, 28, 1);
            }
        }
        let plus = PLUS_TAB_HWND.load(Ordering::Relaxed) as HWND;
        if !plus.is_null() {
            unsafe { MoveWindow(plus, 106 + self.entries.len() as i32 * 154, 5, 30, 28, 1); }
        }
    }

    fn browser_for_close(&self, close_id: usize) -> Option<Browser> {
        self.entries.iter().find(|entry| entry.close_id == close_id).map(|entry| entry.browser.clone())
    }

    fn update_title(&self, browser: &mut Browser, title: &str) {
        if let Some(entry) = self.entries.iter().find(|entry| entry.browser.is_same(Some(browser)) != 0) {
            let label = if title.trim().is_empty() { "New Tab" } else { title };
            let text = wide(label);
            unsafe { SetWindowTextW(entry.button, text.as_ptr()); }
        }
    }

    fn selected(&self) -> Option<Browser> {
        self.entries.get(self.selected).map(|entry| entry.browser.clone())
    }

    fn all(&self) -> Vec<Browser> { self.entries.iter().map(|entry| entry.browser.clone()).collect() }

    fn hosts(&self) -> Vec<HWND> { self.entries.iter().map(|entry| entry.host).collect() }

    fn remove(&mut self, browser: &mut Browser) -> bool {
        let Some(index) = self.entries.iter().position(|entry| entry.browser.is_same(Some(browser)) != 0) else {
            return self.entries.is_empty();
        };
        let removed = self.entries.remove(index);
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(removed.host);
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(removed.button);
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(removed.close_button);
        }
        if self.entries.is_empty() { self.selected = 0; true } else {
            if index < self.selected { self.selected -= 1; }
            else if self.selected >= self.entries.len() { self.selected = self.entries.len() - 1; }
            for (i, entry) in self.entries.iter().enumerate() {
                unsafe { ShowWindow(entry.host, if i == self.selected { SW_SHOW } else { 0 }); }
            }
            self.layout_buttons();
            false
        }
    }
}

thread_local! {
    static BROWSERS: RefCell<BrowserRegistry> = RefCell::new(BrowserRegistry::default());
    static PENDING_HOSTS: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

fn navigate_to_input(input: &str) -> String {
    let value = input.trim();
    if value.is_empty() {
        return "https://www.google.com/".to_owned();
    }
    if value.contains("://") || value.starts_with("localhost") || value.starts_with("127.0.0.1") {
        return value.to_owned();
    }
    if !value.contains(char::is_whitespace) && value.contains('.') {
        return format!("https://{value}");
    }
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("https://www.google.com/search?q={encoded}")
}

fn create_cef_browser(host: HWND, start: &str) -> bool {
    if host.is_null() { return false; }
    let url = CefString::from(start);
    let window_info = WindowInfo { runtime_style: RuntimeStyle::ALLOY, ..Default::default() }
        .set_as_child(unsafe { std::mem::transmute(host) }, &Rect { x: 0, y: 0, width: 1180, height: 686 });
    let settings = BrowserSettings::default();
    PENDING_HOSTS.with(|pending| pending.borrow_mut().push(host));
    let mut client = PnoiraClient::new();
    let created = browser_host_create_browser(Some(&window_info), Some(&mut client), Some(&url), Some(&settings), None, None);
    if created == 0 {
        PENDING_HOSTS.with(|pending| { pending.borrow_mut().retain(|item| *item != host); });
        return false;
    }
    true
}

fn create_additional_tab() {
    let parent = CONTENT_HWND.load(Ordering::Relaxed) as HWND;
    if parent.is_null() { return; }
    unsafe {
        let host = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("").as_ptr(),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0, 0, 1180, 686, parent, null_mut(), GetModuleHandleW(null_mut()), null_mut());
        if !host.is_null() { let _ = create_cef_browser(host, "about:blank"); }
    }
}

fn navigate_from_address() {
    let address = ADDRESS_HWND.load(Ordering::Relaxed) as HWND;
    if address.is_null() {
        return;
    }
    let mut buffer = [0u16; 4096];
    let length = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowTextW(address, buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 0 {
        return;
    }
    let input = String::from_utf16_lossy(&buffer[..length as usize]);
    let url_utf8 = CefStringUtf8::from(navigate_to_input(&input).as_str());
    let url = CefString::from(&url_utf8);
    BROWSERS.with(|registry| {
        if let Some(browser) = registry.borrow().selected() {
            if let Some(frame) = browser.main_frame() {
                frame.load_url(Some(&url));
            }
        }
    });
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND => {
            let id = (wparam & 0xffff) as usize;
            match id {
                ID_BACK => BROWSERS.with(|registry| {
                    if let Some(browser) = registry.borrow().selected() {
                        if browser.can_go_back() != 0 { browser.go_back(); }
                    }
                }),
                ID_FORWARD => BROWSERS.with(|registry| {
                    if let Some(browser) = registry.borrow().selected() {
                        if browser.can_go_forward() != 0 { browser.go_forward(); }
                    }
                }),
                ID_RELOAD => BROWSERS.with(|registry| {
                    if let Some(browser) = registry.borrow().selected() {
                        if browser.is_loading() != 0 { browser.stop_load(); } else { browser.reload(); }
                    }
                }),
                ID_GO => navigate_from_address(),
                ID_NEW_TAB => create_additional_tab(),
                tab_id if (ID_TAB_BASE..ID_CLOSE_BASE).contains(&tab_id) => BROWSERS.with(|registry| registry.borrow_mut().select_button(tab_id)),
                tab_id if tab_id >= ID_CLOSE_BASE => {
                    let browser = BROWSERS.with(|registry| registry.borrow().browser_for_close(tab_id));
                    if let Some(browser) = browser { if let Some(host) = browser.host() { host.close_browser(1); } }
                },
                _ => {}
            }
            0
        }
        WM_SIZE => {
            let width = (lparam as u32 & 0xffff) as i32;
            let height = ((lparam as u32 >> 16) & 0xffff) as i32;
            let address = ADDRESS_HWND.load(Ordering::Relaxed) as HWND;
            let content = CONTENT_HWND.load(Ordering::Relaxed) as HWND;
            if !address.is_null() {
                MoveWindow(address, 150, TABBAR_HEIGHT + 10, (width - 260).max(180), 32, 1);
            }
            if !content.is_null() {
                MoveWindow(content, 0, CONTENT_TOP, width, (height - CONTENT_TOP).max(1), 1);
                let mut rect = std::mem::zeroed();
                if GetClientRect(content, &mut rect) != 0 {
                    let hosts = BROWSERS.with(|registry| registry.borrow().hosts());
                    for &host in &hosts {
                        MoveWindow(host, 0, 0, rect.right - rect.left, rect.bottom - rect.top, 1);
                        let child = GetWindow(host, GW_CHILD);
                        if !child.is_null() { MoveWindow(child, 0, 0, rect.right - rect.left, rect.bottom - rect.top, 1); }
                    }
                    if hosts.is_empty() {
                        let child = GetWindow(content, GW_CHILD);
                        if !child.is_null() { MoveWindow(child, 0, 0, rect.right - rect.left, rect.bottom - rect.top, 1); }
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            let browsers = BROWSERS.with(|registry| registry.borrow().all());
            for browser in browsers {
                if let Some(host) = browser.host() { host.close_browser(1); }
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        0x0138 => {
            let brush = TAB_BRUSH.load(Ordering::Relaxed) as _;
            windows_sys::Win32::Graphics::Gdi::SetTextColor(wparam as _, TAB_TEXT);
            windows_sys::Win32::Graphics::Gdi::SetBkColor(wparam as _, TAB_BG);
            brush
        }
        0x0133 => {
            let brush = CHROME_BRUSH.load(Ordering::Relaxed) as _;
            windows_sys::Win32::Graphics::Gdi::SetTextColor(wparam as _, CHROME_TEXT);
            windows_sys::Win32::Graphics::Gdi::SetBkColor(wparam as _, CHROME_BG);
            brush
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn create_control(parent: HWND, class: &str, label: &str, style: u32, id: usize, x: i32, y: i32, width: i32) -> HWND {
    let class = wide(class);
    let label = wide(label);
    CreateWindowExW(
        0,
        class.as_ptr(),
        label.as_ptr(),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | style,
        x, y, width, 30,
        parent,
        id as *mut c_void,
        GetModuleHandleW(null_mut()),
        null_mut(),
    )
}

fn create_main_window() -> Option<HWND> {
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        let class_name = wide("PNOIRA_NATIVE_WINDOW");
        let window_title = wide("PNOIRA Browser");
        let brush = CreateSolidBrush(CHROME_BG);
        let tab_brush = CreateSolidBrush(TAB_BG);
        let active_tab_brush = CreateSolidBrush(TAB_ACTIVE_BG);
        CHROME_BRUSH.store(brush as isize, Ordering::Relaxed);
        TAB_BRUSH.store(tab_brush as isize, Ordering::Relaxed);
        ACTIVE_TAB_BRUSH.store(active_tab_brush as isize, Ordering::Relaxed);
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: brush,
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return None;
        }
        let hwnd = CreateWindowExW(
            0, class_name.as_ptr(), window_title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            CW_USEDEFAULT, CW_USEDEFAULT, 1180, 780,
            null_mut(), null_mut(), instance, null_mut(),
        );
        if hwnd.is_null() {
            return None;
        }

        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as _, std::mem::size_of_val(&dark) as u32);
        create_control(hwnd, "STATIC", "PNOIRA", 0, 0, 18, 8, 72);
        MAIN_HWND.store(hwnd as isize, Ordering::Relaxed);
        create_control(hwnd, "BUTTON", "‹", BS_PUSHBUTTON as u32, ID_BACK, 12, TABBAR_HEIGHT + 10, 34);
        create_control(hwnd, "BUTTON", "›", BS_PUSHBUTTON as u32, ID_FORWARD, 50, TABBAR_HEIGHT + 10, 34);
        create_control(hwnd, "BUTTON", "↻", BS_PUSHBUTTON as u32, ID_RELOAD, 88, TABBAR_HEIGHT + 10, 34);
        let address = create_control(hwnd, "EDIT", "", WS_BORDER | ES_AUTOHSCROLL as u32, ID_ADDRESS, 150, TABBAR_HEIGHT + 10, 820);
        ADDRESS_HWND.store(address as isize, Ordering::Relaxed);
        let theme = wide("DarkMode_Explorer");
        for control in [address] {
            let _ = SetWindowTheme(control, theme.as_ptr(), null());
        }
        create_control(hwnd, "BUTTON", "Go", BS_PUSHBUTTON as u32, ID_GO, 980, TABBAR_HEIGHT + 10, 54);
        let plus = create_control(hwnd, "BUTTON", "+", BS_PUSHBUTTON as u32, ID_NEW_TAB, 106, 5, 30);
        PLUS_TAB_HWND.store(plus as isize, Ordering::Relaxed);

        let content_class = wide("STATIC");
        let content = CreateWindowExW(
            0, content_class.as_ptr(), wide("").as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0, CONTENT_TOP, 1180, 686, hwnd, null_mut(), instance, null_mut(),
        );
        CONTENT_HWND.store(content as isize, Ordering::Relaxed);
        ShowWindow(hwnd, SW_SHOW);
        Some(content)
    }
}

wrap_life_span_handler! {
    struct PnoiraLifeSpanHandler;

    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            if let Some(browser) = browser {
                let host = PENDING_HOSTS.with(|pending| {
                    let mut pending = pending.borrow_mut();
                    if pending.is_empty() { null_mut() } else { pending.remove(0) }
                });
                if !host.is_null() {
                    let id = NEXT_TAB_BUTTON_ID.fetch_add(1, Ordering::Relaxed) as usize;
                    let parent = MAIN_HWND.load(Ordering::Relaxed) as HWND;
                    let close_id = ID_CLOSE_BASE + (id - ID_TAB_BASE);
                    let button = unsafe { create_control(parent, "BUTTON", "New Tab", BS_PUSHBUTTON as u32, id, 106, 5, 118) };
                    let close_button = unsafe { create_control(parent, "BUTTON", "×", BS_PUSHBUTTON as u32, close_id, 226, 5, 30) };
                    BROWSERS.with(|registry| registry.borrow_mut().insert(browser.clone(), host, button, id, close_button, close_id));
                }
            }
        }

        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let all_closed = if let Some(browser) = browser {
                BROWSERS.with(|registry| registry.borrow_mut().remove(browser))
            } else {
                BROWSERS.with(|registry| registry.borrow().entries.is_empty())
            };
            if all_closed { quit_message_loop(); }
        }
    }
}

wrap_display_handler! {
    struct PnoiraDisplayHandler;

    impl DisplayHandler {
        fn on_title_change(&self, browser: Option<&mut Browser>, title: Option<&CefString>) {
            if let (Some(browser), Some(title)) = (browser, title) {
                BROWSERS.with(|registry| registry.borrow().update_title(browser, &title.to_string()));
            }
        }
    }
}

wrap_client! {
    struct PnoiraClient;

    impl Client {
        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(PnoiraDisplayHandler::new())
        }

        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(PnoiraLifeSpanHandler::new())
        }
    }
}

wrap_browser_process_handler! {
    struct PnoiraBrowserProcessHandler;

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            let Some(content_hwnd) = create_main_window() else {
                quit_message_loop();
                return;
            };
            if !create_cef_browser(content_hwnd, "https://example.com/") { quit_message_loop(); }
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
    let Some(_command_line) = args.as_cmd_line() else { return 10; };
    let process_result = execute_process(Some(args.as_main_args()), None, sandbox_info);
    if process_result >= 0 { return process_result; }

    let mut app = PnoiraApp::new();
    let settings = Settings { no_sandbox: 0, ..Default::default() };
    if initialize(Some(args.as_main_args()), Some(&settings), Some(&mut app), sandbox_info) != 1 {
        return 11;
    }
    run_message_loop();
    shutdown();
    0
}

#[cfg(target_os = "windows")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RunWinMain(
    instance: sys::HINSTANCE,
    _command_line: *mut u16,
    _command_show: i32,
    sandbox_info: *mut u8,
    _version_info: *mut c_void,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_cef(instance, sandbox_info))).unwrap_or(12)
}

#[cfg(not(target_os = "windows"))]
compile_error!("PNOIRA's current native host targets Windows x64 only.");


#[cfg(test)]
mod tests {
    use super::navigate_to_input;

    #[test]
    fn address_input_preserves_explicit_urls() {
        assert_eq!(navigate_to_input("https://example.com"), "https://example.com");
    }

    #[test]
    fn address_input_adds_https_to_domains() {
        assert_eq!(navigate_to_input("example.com"), "https://example.com");
    }

    #[test]
    fn address_input_turns_plain_text_into_search() {
        assert_eq!(
            navigate_to_input("hello world"),
            "https://www.google.com/search?q=hello%20world"
        );
    }
}
