// SPDX-License-Identifier: GPL-3.0-only
//! Bluetooth của Windows: tự quét tìm iPair, nối, gửi và nhận dữ liệu.
use crate::log;
use crate::proto::{err, ok, Cmd, Out, MODELS};
use btleplug::api::{
    Central, CentralEvent, CentralState, CharPropFlags, Characteristic, ConnectionParameterPreset,
    Manager as _, Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Adapter, Manager, Peripheral, PeripheralId};
use futures::StreamExt;
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{sleep, timeout};

const CONNECT_LIMIT: Duration = Duration::from_secs(20);
const WRITE_LIMIT: Duration = Duration::from_secs(10);
/// Quá lâu không nghe thấy thiết bị nào (máy vừa ngủ dậy...) thì mở lại bộ quét.
const SCAN_RESTART: Duration = Duration::from_secs(30);

struct Dev {
    p: Peripheral,
    /// Giữ đúng thứ tự các gói gửi đi.
    order: Rc<tokio::sync::Mutex<()>>,
    listening: Cell<bool>,
}

struct Ble {
    out: Out,
    adapter: RefCell<Option<Adapter>>,
    devs: RefCell<HashMap<String, Rc<Dev>>>,
    linked: RefCell<HashSet<String>>,
    connecting: Cell<u32>,
    scanning: Cell<bool>,
    power: Cell<&'static str>,
    heard: Cell<Instant>,
    told: RefCell<HashMap<String, (Instant, String)>>,
}

pub async fn run(mut rx: UnboundedReceiver<Cmd>, out: Out) {
    let ble = Rc::new(Ble {
        out,
        adapter: RefCell::new(None),
        devs: Default::default(),
        linked: Default::default(),
        connecting: Cell::new(0),
        scanning: Cell::new(false),
        power: Cell::new(""),
        heard: Cell::new(Instant::now()),
        told: Default::default(),
    });
    tokio::task::spawn_local(ble.clone().watch());
    while let Some(cmd) = rx.recv().await {
        tokio::task::spawn_local(ble.clone().handle(cmd));
    }
}

impl Ble {
    /// Theo dõi bộ Bluetooth của máy: có hay không, bật hay tắt, nghe thấy ai.
    async fn watch(self: Rc<Self>) {
        loop {
            let found = match Manager::new().await {
                Ok(m) => m.adapters().await.ok().and_then(|v| v.into_iter().next()),
                Err(_) => None,
            };
            let Some(adapter) = found else {
                self.set_power("none");
                sleep(Duration::from_secs(3)).await;
                continue;
            };
            let Ok(mut events) = adapter.events().await else {
                sleep(Duration::from_secs(3)).await;
                continue;
            };
            self.devs.borrow_mut().clear();
            self.linked.borrow_mut().clear();
            self.scanning.set(false);
            *self.adapter.borrow_mut() = Some(adapter.clone());
            let state = adapter.adapter_state().await.unwrap_or(CentralState::Unknown);
            self.on_state(state).await;

            loop {
                match timeout(Duration::from_secs(5), events.next()).await {
                    Ok(None) => break,
                    Ok(Some(ev)) => self.on_event(&adapter, ev).await,
                    Err(_) => {}
                }
                if self.heard.get().elapsed() > SCAN_RESTART && self.idle() {
                    self.heard.set(Instant::now());
                    if self.adapter_left().await {
                        break;
                    }
                    self.stop_scan().await;
                    self.update_scan().await;
                }
            }
            *self.adapter.borrow_mut() = None;
        }
    }

    async fn adapter_left(&self) -> bool {
        match Manager::new().await {
            Ok(m) => matches!(m.adapters().await, Ok(v) if v.is_empty()),
            Err(_) => false,
        }
    }

    async fn on_event(self: &Rc<Self>, adapter: &Adapter, ev: CentralEvent) {
        match ev {
            CentralEvent::StateUpdate(s) => self.on_state(s).await,
            CentralEvent::DeviceDiscovered(id) | CentralEvent::DeviceUpdated(id) => {
                self.heard.set(Instant::now());
                self.on_heard(adapter, id).await;
            }
            CentralEvent::DeviceDisconnected(id) => self.on_gone(&id.to_string()).await,
            _ => {}
        }
    }

    async fn on_state(&self, s: CentralState) {
        // "Unknown" xảy ra khi Windows không cho đọc trạng thái: cứ thử quét.
        let off = s == CentralState::PoweredOff;
        self.set_power(if off { "off" } else { "on" });
        self.stop_scan().await;
        if !off {
            self.update_scan().await;
        }
    }

    async fn on_heard(&self, adapter: &Adapter, id: PeripheralId) {
        let Ok(p) = adapter.peripheral(&id).await else { return };
        let Ok(Some(props)) = p.properties().await else { return };
        let Some(name) = props.advertisement_name.or(props.local_name) else { return };
        if !MODELS.iter().any(|m| name.starts_with(m)) {
            return;
        }
        let key = id.to_string();
        {
            let mut told = self.told.borrow_mut();
            if let Some((t, n)) = told.get(&key) {
                if *n == name && t.elapsed() < Duration::from_millis(400) {
                    return;
                }
            }
            told.insert(key.clone(), (Instant::now(), name.clone()));
        }
        self.devs.borrow_mut().entry(key.clone()).or_insert_with(|| {
            log(&format!("found {name} {key}"));
            Rc::new(Dev { p, order: Default::default(), listening: Cell::new(false) })
        });
        self.out.send(json!({"t":"adv","id":key,"n":name,"r":props.rssi.unwrap_or(-127)}));
    }

    async fn on_gone(&self, key: &str) {
        if self.linked.borrow_mut().remove(key) {
            log(&format!("lost {key}"));
            self.out.send(json!({"t":"gone","id":key}));
            // Thả hết phần Windows còn giữ, để lần nối sau đọc lại từ đầu.
            if let Ok(d) = self.dev(key) {
                let _ = d.p.disconnect().await;
            }
        }
        self.update_scan().await;
    }

    fn set_power(&self, v: &'static str) {
        if self.power.replace(v) != v {
            log(&format!("bluetooth {v}"));
            self.out.send(json!({"t":"power","v":v}));
        }
    }

    fn idle(&self) -> bool {
        self.linked.borrow().is_empty() && self.connecting.get() == 0
    }

    /// Chỉ quét khi chưa nối: vừa quét vừa nối dễ lỗi và làm chậm việc gửi.
    async fn update_scan(&self) {
        let want = self.idle() && self.power.get() == "on";
        if want == self.scanning.get() {
            return;
        }
        if !want {
            return self.stop_scan().await;
        }
        let adapter = self.adapter.borrow().clone();
        if let Some(a) = adapter {
            match a.start_scan(ScanFilter::default()).await {
                Ok(()) => {
                    self.scanning.set(true);
                    self.heard.set(Instant::now());
                }
                Err(e) => log(&format!("scan: {e}")),
            }
        }
    }

    async fn stop_scan(&self) {
        self.scanning.set(false);
        let adapter = self.adapter.borrow().clone();
        if let Some(a) = adapter {
            let _ = a.stop_scan().await;
        }
    }

    async fn handle(self: Rc<Self>, cmd: Cmd) {
        let reply = match cmd.c.as_str() {
            "hello" => {
                if !self.power.get().is_empty() {
                    self.out.send(json!({"t":"power","v":self.power.get()}));
                }
                Ok(json!(null))
            }
            "connect" => self.connect(&cmd.id).await,
            "disconnect" => self.disconnect(&cmd.id).await,
            "write" => self.write(&cmd).await,
            "sub" => self.subscribe(&cmd).await,
            "fast" => match self.dev(&cmd.id) {
                Ok(d) => d
                    .p
                    .request_connection_parameters(ConnectionParameterPreset::ThroughputOptimized)
                    .await
                    .map(|_| json!(null))
                    .map_err(|e| e.to_string()),
                Err(e) => Err(e),
            },
            _ => Err("unknown command".into()),
        };
        if cmd.i != 0 {
            self.out.send(match reply {
                Ok(v) => ok(cmd.i, v),
                Err(e) => err(cmd.i, &e),
            });
        }
    }

    fn dev(&self, id: &str) -> Result<Rc<Dev>, String> {
        self.devs.borrow().get(id).cloned().ok_or_else(|| "device not found".into())
    }

    async fn connect(self: &Rc<Self>, id: &str) -> Result<serde_json::Value, String> {
        let d = self.dev(id)?;
        self.connecting.set(self.connecting.get() + 1);
        self.update_scan().await;
        let r = timeout(CONNECT_LIMIT, async {
            d.p.connect().await?;
            d.p.discover_services().await
        })
        .await;
        self.connecting.set(self.connecting.get() - 1);
        let e = match r {
            Ok(Ok(())) => None,
            Ok(Err(e)) => Some(e.to_string()),
            Err(_) => Some("timeout".to_string()),
        };
        if let Some(e) = e {
            log(&format!("connect {id}: {e}"));
            let _ = d.p.disconnect().await;
            self.update_scan().await;
            return Err(e);
        }
        log(&format!("connected {id} mtu={}", d.p.mtu()));
        self.linked.borrow_mut().insert(id.to_string());
        self.listen(id, &d).await?;
        let sv: Vec<_> = d
            .p
            .services()
            .iter()
            .map(|s| {
                let ch: Vec<_> = s
                    .characteristics
                    .iter()
                    .map(|c| json!({"u":c.uuid.to_string(),"p":c.properties.bits()}))
                    .collect();
                json!({"u":s.uuid.to_string(),"ch":ch})
            })
            .collect();
        Ok(json!({"sv":sv}))
    }

    /// Chuyển mọi dữ liệu thiết bị gửi về cho trang app.
    async fn listen(self: &Rc<Self>, id: &str, d: &Rc<Dev>) -> Result<(), String> {
        if d.listening.replace(true) {
            return Ok(());
        }
        let mut st = d.p.notifications().await.map_err(|e| {
            d.listening.set(false);
            e.to_string()
        })?;
        let (me, id, d) = (self.clone(), id.to_string(), d.clone());
        tokio::task::spawn_local(async move {
            while let Some(n) = st.next().await {
                me.out.send(json!({"t":"ntf","id":id,"s":n.service_uuid.to_string(),
                    "ch":n.uuid.to_string(),"d":hex(&n.value)}));
            }
            d.listening.set(false);
        });
        Ok(())
    }

    async fn disconnect(&self, id: &str) -> Result<serde_json::Value, String> {
        let d = self.dev(id)?;
        self.linked.borrow_mut().remove(id);
        let r = d.p.disconnect().await.map_err(|e| e.to_string());
        self.update_scan().await;
        r.map(|_| json!(null))
    }

    fn characteristic(d: &Dev, cmd: &Cmd) -> Result<Characteristic, String> {
        d.p.characteristics()
            .into_iter()
            .find(|c| c.uuid.to_string() == cmd.ch && c.service_uuid.to_string() == cmd.s)
            .ok_or_else(|| "not connected".into())
    }

    async fn write(&self, cmd: &Cmd) -> Result<serde_json::Value, String> {
        let d = self.dev(&cmd.id)?;
        let data = unhex(&cmd.d).ok_or("bad data")?;
        let order = d.order.clone();
        let _turn = order.lock().await;
        let c = Self::characteristic(&d, cmd)?;
        let kind = if cmd.r && c.properties.contains(CharPropFlags::WRITE) {
            WriteType::WithResponse
        } else {
            WriteType::WithoutResponse
        };
        match timeout(WRITE_LIMIT, d.p.write(&c, &data, kind)).await {
            Ok(Ok(())) => Ok(json!(null)),
            Ok(Err(e)) => {
                log(&format!("write {} bytes: {e}", data.len()));
                Err(e.to_string())
            }
            Err(_) => Err("timeout".into()),
        }
    }

    async fn subscribe(&self, cmd: &Cmd) -> Result<serde_json::Value, String> {
        let d = self.dev(&cmd.id)?;
        let c = Self::characteristic(&d, cmd)?;
        match timeout(WRITE_LIMIT, d.p.subscribe(&c)).await {
            Ok(Ok(())) => Ok(json!(null)),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err("timeout".into()),
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}
