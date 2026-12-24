// SPDX-License-Identifier: GPL-3.0-only
//! Vài việc riêng của Windows: chỉ mở một cửa sổ, mở cài đặt Bluetooth, hộp báo lỗi.
use std::ptr::{null, null_mut};
use tao::platform::windows::IconExtWindows;
use tao::window::Icon;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, MessageBoxW, SetForegroundWindow, ShowWindow, MB_ICONWARNING, MB_OK, SW_RESTORE,
    SW_SHOWNORMAL,
};

const WEBVIEW2: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn icon() -> Option<Icon> {
    Icon::from_resource(1, None).ok()
}

/// App đang mở rồi thì đưa cửa sổ đó lên, không mở thêm (hai app tranh nhau một thiết bị).
pub fn first_instance() -> bool {
    unsafe {
        CreateMutexW(null(), 0, wide("Local\\iPairApp").as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        for title in ["iPair", "iPair Pro"] {
            let w = FindWindowW(null(), wide(title).as_ptr());
            if !w.is_null() {
                ShowWindow(w, SW_RESTORE);
                SetForegroundWindow(w);
                break;
            }
        }
    }
    false
}

pub fn webview_ready() -> bool {
    if wry::webview_version().is_ok() {
        return true;
    }
    message(
        "iPair needs Microsoft WebView2. Press OK to download it, install it, then open iPair again.\n\n\
         iPair cần Microsoft WebView2. Bấm OK để tải, cài xong thì mở lại iPair.",
    );
    open(WEBVIEW2);
    false
}

pub fn message(text: &str) {
    unsafe {
        MessageBoxW(null_mut(), wide(text).as_ptr(), wide("iPair").as_ptr(), MB_OK | MB_ICONWARNING);
    }
}

pub fn open(url: &str) {
    unsafe {
        ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(url).as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}
