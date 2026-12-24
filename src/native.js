/* Cầu nối giữa trang app và phần Bluetooth của Windows.
   Trang dùng navigator.bluetooth như trong trình duyệt; ở đây mọi lệnh được chuyển cho app xử lý. */
(() => {
  if (window.__IPAIR_NATIVE) return;
  const waits = new Map(), devs = new Map(), subs = new Set();
  let seq = 0, power = null;
  const post = o => window.ipc.postMessage(JSON.stringify(o));
  const call = (c, o) => new Promise((res, rej) => { const i = ++seq; waits.set(i, { res, rej }); post({ i, c, ...o }); });
  const toHex = b => { const u = b instanceof ArrayBuffer ? new Uint8Array(b) : new Uint8Array(b.buffer, b.byteOffset, b.byteLength); let s = ''; for (const x of u) s += (x < 16 ? '0' : '') + x.toString(16); return s; };
  const fromHex = s => { const u = new Uint8Array(s.length >> 1); for (let i = 0; i < u.length; i++) u[i] = parseInt(s.substr(i * 2, 2), 16); return u; };
  const uuid = u => typeof u === 'number' ? u.toString(16).padStart(8, '0') + '-0000-1000-8000-00805f9b34fb' : String(u).toLowerCase();
  const err = (n, m) => new DOMException(m, n);

  class Characteristic extends EventTarget {
    constructor(svc, c) { super(); this.service = svc; this.uuid = c.u; this.value = null;
      this.properties = { read: !!(c.p & 2), writeWithoutResponse: !!(c.p & 4), write: !!(c.p & 8), notify: !!(c.p & 16), indicate: !!(c.p & 32) }; }
    get _a() { return { id: this.service.device.id, s: this.service.uuid, ch: this.uuid }; }
    writeValueWithoutResponse(d) { return call('write', { ...this._a, d: toHex(d), r: false }); }
    writeValueWithResponse(d) { return call('write', { ...this._a, d: toHex(d), r: true }); }
    writeValue(d) { return this.properties.write ? this.writeValueWithResponse(d) : this.writeValueWithoutResponse(d); }
    async startNotifications() { await call('sub', this._a); return this; }
    async stopNotifications() { return this; }
  }
  class Service {
    constructor(device, s) { this.device = device; this.uuid = s.u; this._c = s.ch.map(c => new Characteristic(this, c)); }
    async getCharacteristic(u) { u = uuid(u); const c = this._c.find(x => x.uuid === u); if (!c) throw err('NotFoundError', 'No characteristic ' + u); return c; }
  }
  class Gatt {
    constructor(device) { this.device = device; this.connected = false; this._s = []; }
    async connect() {
      const v = await call('connect', { id: this.device.id });
      this._s = v.sv.map(s => new Service(this.device, s)); this.connected = true; return this;
    }
    disconnect() { post({ i: 0, c: 'disconnect', id: this.device.id }); this._gone(); }
    _gone() { if (!this.connected) return; this.connected = false; this._s = []; this.device.dispatchEvent(new Event('gattserverdisconnected')); }
    async getPrimaryService(u) {
      if (!this.connected) throw err('NetworkError', 'Not connected');
      u = uuid(u); const s = this._s.find(x => x.uuid === u); if (!s) throw err('NotFoundError', 'No service ' + u); return s;
    }
  }
  class Device extends EventTarget {
    constructor(id) { super(); this.id = id; this.name = ''; this.rssi = -127; this.first = this.seen = 0; this.gatt = new Gatt(this); }
    /* đổi nhịp Bluetooth: nhanh khi gửi bản cập nhật (Windows 11, bản cũ hơn bỏ qua) */
    fast() { return call('fast', { id: this.id }).catch(() => {}); }
  }

  const bt = new EventTarget();
  bt.getAvailability = () => new Promise(r => { if (power !== null) r(power === 'on'); else bt.addEventListener('availabilitychanged', () => r(power === 'on'), { once: true }); });
  /* không có bảng chọn: lấy máy khớp tên đang phát gần nhất, chưa có thì đợi */
  bt.requestDevice = async ({ filters = [] } = {}) => {
    const fit = d => !filters.length || filters.some(f => f.name ? d.name === f.name : d.name.startsWith(f.namePrefix || ''));
    for (const t0 = Date.now(); Date.now() - t0 < 30000;) {
      const l = native.live(6000).filter(fit).sort((a, b) => /Update$/.test(b.name) - /Update$/.test(a.name) || b.rssi - a.rssi);
      if (l[0]) return l[0];
      await new Promise(r => setTimeout(r, 300));
    }
    throw err('NotFoundError', 'No device found');
  };
  Object.defineProperty(navigator, 'bluetooth', { value: bt, configurable: true });

  const native = window.__IPAIR_NATIVE = {
    get power() { return power; },
    /* các máy còn đang phát trong ms gần đây */
    live: ms => [...devs.values()].filter(d => d.name && Date.now() - d.seen < ms),
    forget: d => { d.seen = d.first = 0; },
    openBluetooth: () => post({ i: 0, c: 'btset' }),
  };

  window.__ipn = m => {
    if (m.t === 'res') { const w = waits.get(m.i); if (!w) return; waits.delete(m.i); m.e ? w.rej(err('NetworkError', m.e)) : w.res(m.v); }
    else if (m.t === 'ntf') {
      const c = devs.get(m.id)?.gatt._s.find(s => s.uuid === m.s)?._c.find(x => x.uuid === m.ch); if (!c) return;
      const u = fromHex(m.d); c.value = new DataView(u.buffer); c.dispatchEvent(new Event('characteristicvaluechanged'));
    }
    else if (m.t === 'adv') {
      let d = devs.get(m.id); if (!d) devs.set(m.id, d = new Device(m.id));
      const now = Date.now(); if (now - d.seen > 6000) d.first = now; d.seen = now; d.name = m.n; d.rssi = m.r; bt.dispatchEvent(new Event('adv'));
    }
    else if (m.t === 'gone') devs.get(m.id)?.gatt._gone();
    else if (m.t === 'power' && m.v !== power) { power = m.v; const e = new Event('availabilitychanged'); e.value = power === 'on'; bt.dispatchEvent(e); }
  };
  post({ i: 0, c: 'hello' });
})();
