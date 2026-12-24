// SPDX-License-Identifier: GPL-3.0-only
//! Lệnh qua lại giữa trang app và phần Bluetooth.
use crate::UserEvent;
use serde_json::{json, Value};
use tao::event_loop::EventLoopProxy;

/// Tên thiết bị phát ra bắt đầu bằng một trong các chữ này.
#[cfg_attr(not(windows), allow(dead_code))]
pub const MODELS: [&str; 2] = ["iPair", "ULTRA PAIR"];

#[derive(Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Cmd {
    pub i: u64,
    pub c: String,
    pub id: String,
    pub s: String,
    pub ch: String,
    pub d: String,
    pub r: bool,
}

impl Cmd {
    pub fn parse(text: &str) -> Option<Cmd> {
        let v: Value = serde_json::from_str(text).ok()?;
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        Some(Cmd {
            i: v["i"].as_u64()?,
            c: s("c"),
            id: s("id"),
            s: s("s"),
            ch: s("ch"),
            d: s("d"),
            r: v["r"].as_bool().unwrap_or(false),
        })
    }
}

#[derive(Clone)]
pub struct Out(pub EventLoopProxy<UserEvent>);

impl Out {
    pub fn send(&self, v: Value) {
        let _ = self.0.send_event(UserEvent::Page(v.to_string()));
    }
}

pub fn ok(i: u64, v: Value) -> Value {
    json!({"t":"res","i":i,"v":v})
}

pub fn err(i: u64, e: &str) -> Value {
    json!({"t":"res","i":i,"e":e})
}
