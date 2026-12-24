// SPDX-License-Identifier: GPL-3.0-only
//! iPair cho Windows: cùng giao diện với web app, nhưng tự tìm và tự nối thiết bị.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod proto;

#[cfg(all(windows, not(feature = "mock")))]
#[path = "ble.rs"]
mod backend;
#[cfg(any(not(windows), feature = "mock"))]
#[path = "mock.rs"]
mod backend;

#[cfg(windows)]
mod win;

use proto::{Cmd, Out};
use std::borrow::Cow;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::http::{header, Response};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

pub enum UserEvent {
    /// Gửi một gói JSON vào trang.
    Page(String),
    /// Trang đã sẵn sàng, hiện cửa sổ.
    Ready,
    Title(String),
}

const PAGE: &str = include_str!("../web/index.html");
const NATIVE: &str = include_str!("native.js");
const START: &str = "ipair://localhost/";
const CSP: &str = "default-src 'self' data: blob:; script-src 'unsafe-inline'; \
    style-src 'unsafe-inline'; connect-src https: data: blob:; object-src 'none'; base-uri 'none'";

fn asset(path: &str) -> Option<(&'static str, &'static [u8])> {
    macro_rules! font {
        ($n:literal) => {
            Some(("font/woff2", include_bytes!(concat!("../web/fonts/", $n)).as_slice()))
        };
    }
    match path {
        "/" | "/index.html" => Some(("text/html; charset=utf-8", PAGE.as_bytes())),
        "/fonts/latin-400.woff2" => font!("latin-400.woff2"),
        "/fonts/latin-500.woff2" => font!("latin-500.woff2"),
        "/fonts/latin-600.woff2" => font!("latin-600.woff2"),
        "/fonts/latin-700.woff2" => font!("latin-700.woff2"),
        "/fonts/vietnamese-400.woff2" => font!("vietnamese-400.woff2"),
        "/fonts/vietnamese-500.woff2" => font!("vietnamese-500.woff2"),
        "/fonts/vietnamese-600.woff2" => font!("vietnamese-600.woff2"),
        "/fonts/vietnamese-700.woff2" => font!("vietnamese-700.woff2"),
        _ => None,
    }
}

fn serve(path: &str) -> Response<Cow<'static, [u8]>> {
    let (code, kind, body) = match asset(path) {
        Some((kind, body)) => (200, kind, body),
        None => (404, "text/plain", b"not found".as_slice()),
    };
    Response::builder()
        .status(code)
        .header(header::CONTENT_TYPE, kind)
        .header(header::CONTENT_SECURITY_POLICY, CSP)
        .body(Cow::Borrowed(body))
        .unwrap()
}

/// Trang của app: ipair://localhost/ (Windows đổi thành https://ipair.localhost/).
fn is_app_page(url: &str) -> bool {
    ["ipair://localhost/", "https://ipair.localhost/"].iter().any(|p| url.starts_with(p))
}

fn open_outside(url: &str) {
    if !url.starts_with("https://") && url != "ms-settings:bluetooth" {
        return;
    }
    #[cfg(windows)]
    win::open(url);
    #[cfg(not(windows))]
    eprintln!("open {url}");
}

fn main() {
    #[cfg(windows)]
    if !win::first_instance() || !win::webview_ready() {
        return;
    }

    log(&format!(
        "--- iPair {} / WebView {}",
        env!("CARGO_PKG_VERSION"),
        wry::webview_version().unwrap_or_default()
    ));
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // Vừa màn hình: đủ rộng thì mở đúng bố cục máy tính, màn hình nhỏ thì phóng to.
    let (mut w, mut h, mut max) = (1180.0, 760.0, false);
    if let Some(m) = event_loop.primary_monitor() {
        let s: LogicalSize<f64> = m.size().to_logical(m.scale_factor());
        max = s.width < 1200.0;
        w = f64::min(w, s.width * 0.94);
        h = f64::min(h, s.height * 0.86);
    }
    let mut wb = WindowBuilder::new()
        .with_title("iPair")
        .with_inner_size(LogicalSize::new(w, h))
        .with_min_inner_size(LogicalSize::new(400.0, 560.0))
        .with_maximized(max)
        .with_visible(false);
    #[cfg(windows)]
    {
        wb = wb.with_window_icon(win::icon());
    }
    #[cfg(not(windows))]
    {
        wb = wb.with_decorations(true);
    }
    let window = wb.build(&event_loop).expect("window");
    if !max {
        if let Some(m) = window.current_monitor() {
            let (s, o, p, k) = (m.size(), window.outer_size(), m.position(), m.scale_factor());
            let (ow, oh) = (o.width.max((w * k) as u32) as i32, o.height.max((h * k) as u32) as i32);
            window.set_outer_position(tao::dpi::PhysicalPosition::new(
                p.x + (s.width as i32 - ow) / 2,
                p.y + ((s.height as i32 - oh) * 2 / 5).max(0),
            ));
        }
    }

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Cmd>();
    let out = Out(proxy.clone());
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        tokio::task::LocalSet::new().block_on(&rt, backend::run(rx, out));
    });

    let mut context = WebContext::new(app_dir().map(|d| d.join("WebView")));
    let (ready, title) = (proxy.clone(), proxy);
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("ipair".into(), |_, req| serve(req.uri().path()))
        .with_initialization_script(NATIVE)
        .with_ipc_handler(move |req| {
            if !is_app_page(&req.uri().to_string()) {
                return;
            }
            let Some(cmd) = Cmd::parse(req.body()) else { return };
            match cmd.c.as_str() {
                "btset" => open_outside("ms-settings:bluetooth"),
                _ => {
                    let _ = tx.send(cmd);
                }
            }
        })
        .with_navigation_handler(|url| {
            let own = is_app_page(&url) || url.starts_with("blob:") || url == "about:blank";
            if !own {
                open_outside(&url);
            }
            own
        })
        .with_new_window_req_handler(|url, _| {
            open_outside(&url);
            NewWindowResponse::Deny
        })
        .with_on_page_load_handler(move |e, _| {
            if matches!(e, wry::PageLoadEvent::Finished) {
                let _ = ready.send_event(UserEvent::Ready);
            }
        })
        .with_document_title_changed_handler(move |t| {
            let _ = title.send_event(UserEvent::Title(t));
        })
        .with_hotkeys_zoom(false)
        .with_url(START);

    #[cfg(windows)]
    let webview = {
        use wry::WebViewBuilderExtWindows;
        builder
            .with_https_scheme(true)
            .with_browser_accelerator_keys(false)
            .with_default_context_menus(false)
            .build(&window)
    };
    #[cfg(not(windows))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(window.default_vbox().unwrap())
    };
    let webview = match webview {
        Ok(w) => w,
        Err(e) => {
            log(&format!("webview: {e}"));
            #[cfg(windows)]
            win::message(&format!("iPair could not start / iPair không mở được:\n{e}"));
            #[cfg(not(windows))]
            eprintln!("{e}");
            return;
        }
    };

    // Trang lỡ tải chậm thì vẫn hiện cửa sổ, không để người dùng tưởng app không mở.
    let show_by = Instant::now() + Duration::from_secs(3);
    let mut shown = false;
    event_loop.run(move |event, _, flow| {
        *flow = if shown { ControlFlow::Wait } else { ControlFlow::WaitUntil(show_by) };
        let mut show = false;
        match event {
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => show = true,
            Event::UserEvent(UserEvent::Ready) => show = true,
            Event::UserEvent(UserEvent::Page(json)) => {
                let _ = webview.evaluate_script(&format!("window.__ipn&&__ipn({json})"));
            }
            Event::UserEvent(UserEvent::Title(t)) if !t.is_empty() => window.set_title(&t),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *flow = ControlFlow::Exit;
            }
            _ => {}
        }
        if show && !shown {
            shown = true;
            *flow = ControlFlow::Wait;
            window.set_visible(true);
            window.set_focus();
        }
    });
}

fn app_dir() -> Option<PathBuf> {
    let base = std::env::var_os(if cfg!(windows) { "LOCALAPPDATA" } else { "TMPDIR" })?;
    Some(PathBuf::from(base).join("iPair"))
}

/// Nhật ký ngắn ở %LOCALAPPDATA%\iPair\iPair.log, để khách gửi khi không nối được.
pub fn log(line: &str) {
    static FILE: OnceLock<Option<Mutex<File>>> = OnceLock::new();
    static START_AT: OnceLock<Instant> = OnceLock::new();
    let t = START_AT.get_or_init(Instant::now).elapsed().as_secs_f32();
    let file = FILE.get_or_init(|| {
        let dir = app_dir()?;
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join("iPair.log");
        let small = std::fs::metadata(&path).map(|m| m.len() < 200_000).unwrap_or(true);
        let f = OpenOptions::new().create(true).write(true).append(small).truncate(!small).open(path);
        f.ok().map(Mutex::new)
    });
    if let Some(Ok(mut f)) = file.as_ref().map(|f| f.lock()) {
        let _ = writeln!(f, "{t:9.2} {line}");
    }
}
