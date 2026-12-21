//! Minimal native Win32 UI. Mutations originate only from explicit user actions.
#![deny(unsafe_op_in_unsafe_fn)]

use crate::audio::{self, ComApartment, SpotifySession};
use arctify::{adjust_volume, summarize, ChangeReport, InstallRoots, TemporaryMute};
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr;

type Handle = *mut c_void;
type Hwnd = Handle;
type WParam = usize;
type LParam = isize;
type LResult = isize;

const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_SETFONT: u32 = 0x0030;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_OVERLAPPED: u32 = 0;
const WS_CAPTION: u32 = 0x00C00000;
const WS_SYSMENU: u32 = 0x00080000;
const WS_MINIMIZEBOX: u32 = 0x00020000;
const WS_EX_CONTROLPARENT: u32 = 0x00010000;
const SW_SHOW: i32 = 5;
const COLOR_WINDOW: usize = 5;
const DEFAULT_GUI_FONT: i32 = 17;
const CW_USEDEFAULT: i32 = i32::MIN;
const MB_OK: u32 = 0;
const MB_ICONERROR: u32 = 0x10;
const MB_ICONWARNING: u32 = 0x30;
const MB_YESNO: u32 = 4;
const MB_DEFBUTTON2: u32 = 0x100;
const IDYES: i32 = 6;

const REFRESH: usize = 100;
const MUTE: usize = 101;
const RESTORE: usize = 102;
const DOWN: usize = 103;
const UP: usize = 104;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: WParam,
    lparam: LParam,
    time: u32,
    pt: Point,
    private: u32,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    window_proc: Option<unsafe extern "system" fn(Hwnd, u32, WParam, LParam) -> LResult>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn SetLastError(error: u32);
    fn CreateMutexW(attributes: Handle, initially_owned: i32, name: *const u16) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(index: i32) -> Handle;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        extended_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu_or_id: Handle,
        instance: Handle,
        param: Handle,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, message: u32, wparam: WParam, lparam: LParam) -> LResult;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, filter_min: u32, filter_max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> LResult;
    fn IsDialogMessageW(hwnd: Hwnd, msg: *mut Msg) -> i32;
    fn PostQuitMessage(exit_code: i32);
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, style: u32) -> i32;
    fn LoadCursorW(instance: Handle, cursor_name: *const u16) -> Handle;
    fn LoadIconW(instance: Handle, icon_name: *const u16) -> Handle;
    fn SendMessageW(hwnd: Hwnd, message: u32, wparam: WParam, lparam: LParam) -> LResult;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn EnableWindow(hwnd: Hwnd, enabled: i32) -> i32;
}

struct SingleInstance(Handle);

impl SingleInstance {
    fn acquire() -> Result<Self, String> {
        let name = wide("Local\\Arctify.LocalAudio.0_1");
        unsafe { SetLastError(0) };
        let handle = unsafe { CreateMutexW(ptr::null_mut(), 0, name.as_ptr()) };
        let error = unsafe { GetLastError() };
        if handle.is_null() {
            return Err(format!("Create instance guard: Windows error {error}"));
        }
        let guard = Self(handle);
        if error == 183 {
            return Err("Arctify is already running.".to_owned());
        }
        Ok(guard)
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn last_error(operation: &str) -> String {
    format!("{operation}: Windows error {}", unsafe { GetLastError() })
}

fn set_text(hwnd: Hwnd, value: &str) {
    unsafe { SetWindowTextW(hwnd, wide(value).as_ptr()) };
}

fn message_box(hwnd: Hwnd, text: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(hwnd, wide(text).as_ptr(), wide("Arctify").as_ptr(), flags) }
}

pub fn show_fatal(error: &str) {
    message_box(ptr::null_mut(), error, MB_OK | MB_ICONERROR);
}

/// Layout in logical (DPI-virtualized) pixels; Windows scales the standard widgets.
struct Widget {
    class: &'static str,
    caption: &'static str,
    id: usize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    button: bool,
}

impl Widget {
    fn create(&self, parent: Hwnd, instance: Handle) -> Result<Hwnd, String> {
        let mut style = WS_CHILD | WS_VISIBLE;
        if self.button {
            style |= WS_TABSTOP;
        }
        let hwnd = unsafe {
            CreateWindowExW(
                0, wide(self.class).as_ptr(), wide(self.caption).as_ptr(), style,
                self.x, self.y, self.width, self.height, parent, self.id as Handle,
                instance, ptr::null_mut(),
            )
        };
        if hwnd.is_null() {
            return Err(last_error("Create child control"));
        }
        // The stock GUI font is OS-owned and must not be deleted.
        let font = unsafe { GetStockObject(DEFAULT_GUI_FONT) };
        if !font.is_null() {
            unsafe { SendMessageW(hwnd, WM_SETFONT, font as usize, 1) };
        }
        Ok(hwnd)
    }
}

fn label(parent: Hwnd, instance: Handle, caption: &'static str, x: i32, y: i32, width: i32, height: i32) -> Result<Hwnd, String> {
    Widget { class: "STATIC", caption, id: 0, x, y, width, height, button: false }.create(parent, instance)
}

fn button(parent: Hwnd, instance: Handle, caption: &'static str, id: usize, x: i32, y: i32, width: i32) -> Result<Hwnd, String> {
    Widget { class: "BUTTON", caption, id, x, y, width, height: 34, button: true }.create(parent, instance)
}

struct App {
    roots: InstallRoots,
    guard: TemporaryMute<SpotifySession>,
    status: Hwnd,
    volume: Hwnd,
    feedback: Hwnd,
    restore: Hwnd,
    mute: Hwnd,
    down: Hwnd,
    up: Hwnd,
}

impl App {
    fn new(parent: Hwnd, instance: Handle) -> Result<Self, String> {
        label(parent, instance, "Spotify audio controls", 20, 18, 430, 24)?;
        label(parent, instance, "Local audio only. No login or client modification.", 20, 44, 430, 25)?;
        let status = label(parent, instance, "Checking Spotify sessions...", 20, 80, 428, 38)?;
        let volume = label(parent, instance, "Volume: --", 20, 119, 428, 24)?;
        let mute = button(parent, instance, "Temporary mute", MUTE, 20, 150, 208)?;
        let restore = button(parent, instance, "Restore sound", RESTORE, 238, 150, 208)?;
        let down = button(parent, instance, "Volume -10%", DOWN, 20, 194, 134)?;
        let up = button(parent, instance, "Volume +10%", UP, 164, 194, 134)?;
        button(parent, instance, "Refresh", REFRESH, 308, 194, 138)?;
        let feedback = label(parent, instance, "", 20, 240, 428, 48)?;
        label(parent, instance, "Manual control. No automatic ad detection.", 20, 294, 428, 25)?;
        Ok(Self {
            roots: audio::install_roots(),
            guard: TemporaryMute::default(),
            status, volume, feedback, restore, mute, down, up,
        })
    }

    fn update_buttons(&self, has_sessions: bool) {
        let enabled = if has_sessions { 1 } else { 0 };
        unsafe {
            EnableWindow(self.mute, enabled);
            EnableWindow(self.down, enabled);
            EnableWindow(self.up, enabled);
            EnableWindow(self.restore, if self.guard.pending() > 0 { 1 } else { 0 });
        }
    }

    fn refresh(&self) {
        match audio::scan(&self.roots) {
            Ok(scan) => {
                let summary = summarize(&scan.sessions);
                let status = if summary.count == 0 {
                    if scan.failures > 0 {
                        "No matching session found; scan incomplete. Play a track and refresh.".to_owned()
                    } else {
                        "No matching Spotify audio session. Play a track and refresh.".to_owned()
                    }
                } else {
                    format!(
                        "{} Spotify session(s) | {} muted, {} unknown\r\n{} active output(s) | {} scan issue(s)",
                        summary.count, summary.muted, summary.mute_unknown, scan.endpoints, scan.failures
                    )
                };
                set_text(self.status, &status);
                let volume = summary.average_volume.map(|value| format!("{value}% average")).unwrap_or_else(|| "--".to_owned());
                set_text(self.volume, &format!("Volume: {volume} | Temporary mute: {} session(s)", self.guard.pending()));
                self.update_buttons(summary.count > 0);
            }
            Err(error) => {
                set_text(self.status, &format!("Audio devices unavailable: {error}"));
                set_text(self.volume, &format!("Temporary mute: {} session(s)", self.guard.pending()));
                self.update_buttons(false);
            }
        }
    }

    fn report(&self, action: &str, report: ChangeReport, scan_issues: usize) {
        set_text(
            self.feedback,
            &format!("{action}: {} changed, {} unchanged, {} failed.\r\nScan issues: {scan_issues}.", report.changed, report.unchanged, report.failed),
        );
        self.refresh();
    }

    fn action(&mut self, id: usize) {
        match id {
            REFRESH => {
                self.refresh();
                set_text(self.feedback, "Refreshed. No audio settings changed.");
            }
            RESTORE => {
                let report = self.guard.restore();
                self.report("Restore", report, 0);
            }
            MUTE | DOWN | UP => {
                let scan = match audio::scan(&self.roots) {
                    Ok(scan) => scan,
                    Err(error) => {
                        set_text(self.feedback, &format!("Action skipped: {error}"));
                        self.refresh();
                        return;
                    }
                };
                if scan.sessions.is_empty() {
                    set_text(self.feedback, "No matching session. Start playback and refresh.");
                    self.refresh();
                    return;
                }
                let (action, report) = match id {
                    MUTE => ("Mute", self.guard.mute_current(scan.sessions)),
                    DOWN => ("Volume down", adjust_volume(&scan.sessions, -0.1)),
                    UP => ("Volume up", adjust_volume(&scan.sessions, 0.1)),
                    _ => unreachable!(),
                };
                self.report(action, report, scan.failures);
            }
            _ => (),
        }
    }

    fn prepare_close(&mut self) -> bool {
        let report = self.guard.restore();
        if report.failed > 0 {
            self.report("Restore incomplete", report, 0);
            false
        } else {
            true
        }
    }
}

thread_local! {
    // This state and all audio interface references live on the COM UI thread.
    static APP: RefCell<Option<App>> = RefCell::new(None);
}

unsafe extern "system" fn window_proc(hwnd: Hwnd, message: u32, wparam: WParam, lparam: LParam) -> LResult {
    // Prevent an unexpected Rust panic from crossing the native callback ABI.
    let result = std::panic::catch_unwind(|| match message {
        WM_COMMAND if (wparam >> 16) & 0xFFFF == 0 => {
            let id = wparam & 0xFFFF;
            APP.with(|cell| {
                if let Ok(mut state) = cell.try_borrow_mut() {
                    if let Some(app) = state.as_mut() {
                        app.action(id);
                    }
                }
            });
            0
        }
        WM_CLOSE => {
            let ready = APP.with(|cell| {
                if let Ok(mut state) = cell.try_borrow_mut() {
                    state.as_mut().map(App::prepare_close).unwrap_or(true)
                } else {
                    false
                }
            });
            if ready || message_box(
                hwnd,
                "Some sessions could not be restored. Retry with Restore sound, or exit and use Windows Volume Mixer to restore Spotify.\r\n\r\nExit anyway?",
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            ) == IDYES
            {
                unsafe { DestroyWindow(hwnd) };
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    });
    match result {
        Ok(value) => value,
        Err(_) => {
            unsafe { PostQuitMessage(1) };
            0
        }
    }
}

pub fn run() -> Result<(), String> {
    let _instance_guard = SingleInstance::acquire()?;
    let _com = ComApartment::start()?;
    let instance = unsafe { GetModuleHandleW(ptr::null()) };
    if instance.is_null() {
        return Err(last_error("Get module handle"));
    }
    let class_name = wide("ArctifyLocalAudio");
    let class = WndClassW {
        style: 0,
        window_proc: Some(window_proc),
        class_extra: 0,
        window_extra: 0,
        instance,
        icon: unsafe { LoadIconW(ptr::null_mut(), 32512usize as *const u16) },
        cursor: unsafe { LoadCursorW(ptr::null_mut(), 32512usize as *const u16) },
        background: (COLOR_WINDOW + 1) as Handle,
        menu_name: ptr::null(),
        class_name: class_name.as_ptr(),
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        return Err(last_error("Register main window"));
    }
    let window = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT, class_name.as_ptr(), wide("Arctify").as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT, CW_USEDEFAULT, 490, 380, ptr::null_mut(), ptr::null_mut(),
            instance, ptr::null_mut(),
        )
    };
    if window.is_null() {
        return Err(last_error("Create main window"));
    }
    let app = match App::new(window, instance) {
        Ok(app) => app,
        Err(error) => {
            unsafe { DestroyWindow(window) };
            return Err(error);
        }
    };
    app.refresh();
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    unsafe {
        ShowWindow(window, SW_SHOW);
        UpdateWindow(window);
    }
    // This struct starts fully initialized; GetMessageW fills all public fields.
    let mut message = Msg {
        hwnd: ptr::null_mut(), message: 0, wparam: 0, lparam: 0,
        time: 0, pt: Point { x: 0, y: 0 }, private: 0,
    };
    let loop_result = loop {
        let code = unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) };
        if code == -1 {
            break Err(last_error("GetMessageW"));
        }
        if code == 0 {
            break if message.wparam == 0 { Ok(()) } else { Err("Unexpected window error".to_owned()) };
        }
        let handled = unsafe { IsDialogMessageW(window, &mut message) };
        if handled == 0 {
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    };

    // Drop all stored COM references (best-effort restoration) before COM teardown.
    APP.with(|cell| {
        let state = cell.borrow_mut().take();
        drop(state);
    });
    loop_result
}
