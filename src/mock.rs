// SPDX-License-Identifier: GPL-3.0-only
//! iPair giả lập, để chạy thử app trên máy không có Bluetooth. Không nằm trong bản phát hành.
use crate::proto::{err, ok, Cmd, Out};
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::sleep;

const ID: &str = "11:22:33:44:1A:2B";
const NUS: &str = "6e400001-b5a3-f393-e0a9-e50e24dcca9e";
const RX: &str = "6e400002-b5a3-f393-e0a9-e50e24dcca9e";
const TX: &str = "6e400003-b5a3-f393-e0a9-e50e24dcca9e";

pub async fn run(mut rx: UnboundedReceiver<Cmd>, out: Out) {
    let linked = Rc::new(Cell::new(false));
    let wait = std::env::var("MOCK_WAIT").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
    let (l, o) = (linked.clone(), out.clone());
    tokio::task::spawn_local(async move {
        sleep(Duration::from_millis(wait)).await;
        loop {
            if !l.get() {
                o.send(json!({"t":"adv","id":ID,"n":"iPair - 1A2B","r":-52}));
            }
            sleep(Duration::from_millis(400)).await;
        }
    });
    while let Some(c) = rx.recv().await {
        eprintln!("{} {} {}", c.c, c.id, c.d);
        let v = match c.c.as_str() {
            "hello" => {
                out.send(json!({"t":"power","v":"on"}));
                json!(null)
            }
            "connect" => {
                sleep(Duration::from_millis(700)).await;
                linked.set(true);
                json!({"sv":[{"u":NUS,"ch":[{"u":RX,"p":12},{"u":TX,"p":16}]}]})
            }
            "disconnect" => {
                linked.set(false);
                json!(null)
            }
            "write" => {
                let line = (0..c.d.len() / 2)
                    .filter_map(|i| u8::from_str_radix(&c.d[i * 2..i * 2 + 2], 16).ok())
                    .map(|b| b as char)
                    .collect::<String>();
                for t in answer(line.trim()) {
                    let d: String = format!("{t}\n").bytes().map(|b| format!("{b:02x}")).collect();
                    out.send(json!({"t":"ntf","id":ID,"s":NUS,"ch":TX,"d":d}));
                }
                json!(null)
            }
            "sub" | "fast" => json!(null),
            _ => {
                out.send(err(c.i, "unknown command"));
                continue;
            }
        };
        if c.i != 0 {
            out.send(ok(c.i, v));
        }
    }
}

fn answer(line: &str) -> Vec<&'static str> {
    match line {
        "INFO" => vec!["INFO fw=V2.14.1 proto=1 model=pro find=1 eqf=1 ld=1"],
        "GET" => vec!["P name=eq1_g v=6", "P name=eq2_g v=3.5", "P name=eq5_g v=0.5", "P name=eq_en v=1"],
        "GET auto_off" => vec!["P name=auto_off v=600 max=1800"],
        "STATUS" => vec![
            "EVT ENC_ON fs=44100 mode=JOINT bitpool=53 kbps=328",
            "EVT VOL vol=18 max=32 src=sync",
            "ST state=A2DP mac=7A:38:80:E7:99:80 name=\"WH-1000XM4\" rssi=-58 ipod=NEW plab=0",
        ],
        _ => vec![],
    }
}
