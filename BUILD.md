# Building from source

The app is built on Linux (or WSL) for Windows. On Ubuntu:

```sh
sudo apt install mingw-w64 nsis python3
rustup target add x86_64-pc-windows-gnu
./build.sh
```

The installer is written to `dist/iPair_Setup_<version>.exe`. The version number is in `Cargo.toml`.

## How it works

The screens are a web page shown in WebView2. The page uses Web Bluetooth. In this app, `native.js` provides `navigator.bluetooth` and passes every call to the Rust side, which talks to Windows.

| Path | What |
|---|---|
| `web/page.html` | The screens, the same page as the web app |
| `src/native.js` | `navigator.bluetooth` for the page |
| `src/main.rs`, `src/win.rs` | Window and page |
| `src/ble.rs` | Bluetooth, with [btleplug](https://github.com/deviceplug/btleplug) |
| `src/proto.rs` | Messages between the page and the app |
| `src/mock.rs` | A simulated iPair, built with `--features mock` |
| `build_web.py` | Turns `page.html` into the page inside the app |
| `installer.nsi` | Installer, per user, no administrator rights |
| `test/page.test.js` | Tests the page with a simulated iPair (Playwright) |

To run the test:

```sh
python3 build_web.py web/page.html
npm install --no-save playwright && npx playwright install chromium
node test/page.test.js
```
