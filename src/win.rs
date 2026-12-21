use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, IMAGE_ICON, LoadImageW, MF_GRAYED, MF_SEPARATOR,
    MF_STRING, PostMessageW, RegisterClassW, SetForegroundWindow, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_QUIT, WM_RBUTTONUP,
    WM_USER, WNDCLASSW,
};

const MUTEX_NAME: &str = "Local\\IPScan.CPUI.SingleInstance\0";
const WAKE_EVENT: &str = "Local\\IPScan.CPUI.Wake\0";
const WM_TRAY: u32 = WM_USER + 101;
const TRAY_UID: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    Show,
    Toggle,
    OpenSettings,
    Quit,
}

static TRAY_TX: OnceLock<Sender<TrayEvent>> = OnceLock::new();
static WAKE_FN: OnceLock<cpui::Waker> = OnceLock::new();

pub struct TrayHandle {
    hwnd: usize,
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        let hwnd = self.hwnd as HWND;
        if !hwnd.is_null() {
            unsafe {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = TRAY_UID;
                Shell_NotifyIconW(NIM_DELETE, &nid);
                PostMessageW(hwnd, WM_QUIT, 0, 0);
            }
        }
    }
}

/// Returns `true` if this is the first running instance; otherwise notifies the
/// existing instance to show its window and returns `false`.
pub fn claim_single_instance() -> bool {
    let name: Vec<u16> = MUTEX_NAME.encode_utf16().collect();
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
        if handle.is_null() {
            return true;
        }
        // Keep the mutex handle alive for the lifetime of the process.
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let ev_name: Vec<u16> = WAKE_EVENT.encode_utf16().collect();
            let ev = OpenEventW(EVENT_MODIFY_STATE, 0, ev_name.as_ptr());
            if !ev.is_null() {
                SetEvent(ev);
                CloseHandle(ev);
            }
            CloseHandle(handle);
            return false;
        }
        true
    }
}

/// Starts the single-instance wake listener and native Windows system tray icon.
pub fn init_tray_and_wake(tx: Sender<TrayEvent>, waker: cpui::Waker) -> TrayHandle {
    let _ = TRAY_TX.set(tx.clone());
    let _ = WAKE_FN.set(waker.clone());

    // Background thread listening for relaunch wake event from a second instance
    std::thread::spawn(move || {
        let ev_name: Vec<u16> = WAKE_EVENT.encode_utf16().collect();
        let ev = unsafe { CreateEventW(std::ptr::null(), 0, 0, ev_name.as_ptr()) };
        if ev.is_null() {
            return;
        }
        loop {
            let res = unsafe { WaitForSingleObject(ev as HANDLE, u32::MAX) };
            if res == 0 {
                let _ = tx.send(TrayEvent::Show);
                waker.wake();
            }
        }
    });

    // Dedicated message-loop thread for the tray icon
    let (hwnd_tx, hwnd_rx) = std::sync::mpsc::channel::<usize>();
    std::thread::spawn(move || unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls_name: Vec<u16> = "IPScanCpuiTrayClass\0".encode_utf16().collect();
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(tray_wndproc);
        wc.hInstance = hinst;
        wc.lpszClassName = cls_name.as_ptr();
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            cls_name.as_ptr(),
            cls_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            let _ = hwnd_tx.send(0);
            return;
        }

        let icon = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 16, 16, 0);
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_MESSAGE | NIF_TIP | if !icon.is_null() { NIF_ICON } else { 0 };
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = icon;
        let tip: Vec<u16> = "IPScan — 局域网扫描器".encode_utf16().collect();
        let copy_n = tip.len().min(nid.szTip.len() - 1);
        nid.szTip[..copy_n].copy_from_slice(&tip[..copy_n]);
        Shell_NotifyIconW(NIM_ADD, &nid);

        let _ = hwnd_tx.send(hwnd as usize);

        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Shell_NotifyIconW(NIM_DELETE, &nid);
        DestroyWindow(hwnd);
    });

    let hwnd = hwnd_rx.recv().unwrap_or(0);
    TrayHandle { hwnd }
}

unsafe extern "system" fn tray_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TRAY {
        match lparam as u32 {
            WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                if let Some(tx) = TRAY_TX.get() {
                    let _ = tx.send(TrayEvent::Toggle);
                }
                if let Some(w) = WAKE_FN.get() {
                    w.wake();
                }
            }
            WM_RBUTTONUP => unsafe { show_tray_menu(hwnd) },
            _ => {}
        }
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return;
    }
    let append = |id: u32, label: &str, flags: u32| {
        let mut text: Vec<u16> = label.encode_utf16().collect();
        text.push(0);
        unsafe { AppendMenuW(menu, flags, id as usize, text.as_ptr()) };
    };
    append(1, "显示 / 隐藏主窗口", MF_STRING);
    append(2, "设置", MF_STRING);
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null()) };
    append(0, &format!("IPScan v{}", env!("CARGO_PKG_VERSION")), MF_STRING | MF_GRAYED);
    append(3, "退出", MF_STRING);

    unsafe { SetForegroundWindow(hwnd) };
    let mut pos = POINT { x: 0, y: 0 };
    let picked = if unsafe { GetCursorPos(&mut pos) } != 0 {
        unsafe {
            TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pos.x,
                pos.y,
                0,
                hwnd,
                std::ptr::null(),
            )
        }
    } else {
        0
    };
    unsafe { DestroyMenu(menu) };

    let ev = match picked {
        1 => Some(TrayEvent::Toggle),
        2 => Some(TrayEvent::OpenSettings),
        3 => Some(TrayEvent::Quit),
        _ => None,
    };
    if let Some(e) = ev {
        if let Some(tx) = TRAY_TX.get() {
            let _ = tx.send(e);
        }
        if let Some(w) = WAKE_FN.get() {
            w.wake();
        }
    }
}
