# iPair for Windows

A small Windows app for the **iPair** and **iPair Pro** Bluetooth adapters for iPod. It finds your iPair and connects by itself.

[Tiếng Việt](#tiếng-việt)

![iPair for Windows](screenshots/app.png)

## Download

Get `iPair_Setup` from [Releases](https://github.com/phiqd/ipair-windows/releases/latest) and run it. No administrator rights needed.

The installer is not code-signed yet, so Windows may show a warning. If you downloaded it from the page above, choose **More info**, then **Run anyway**.

## What it does

- Hold the button on iPair for 6 seconds: the app finds it and connects, with no device list
- Volume, sound styles and a 5-band equalizer with adjustable frequencies
- Find and choose Bluetooth headphones and speakers
- Auto-off timer and wireless iPair updates
- English and Vietnamese

Needs Windows 10 or later (64-bit) with Bluetooth LE.

Status: version 1.0.2 works with a real iPair. Reports from other PCs are welcome. The log is in `%LOCALAPPDATA%\iPair\iPair.log`.

No Windows PC? The [iPair web app](https://phiqd.github.io/ultra_pair/v3/) has the same screens for Android, computers, and iPhone or iPad with the Bluefy browser.

## Build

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

## License

GNU General Public License v3.0, see [LICENSE](LICENSE). Parts made by others are listed in [THIRD_PARTY.md](THIRD_PARTY.md).

iPod, iPhone and iPad are trademarks of Apple Inc. Windows is a trademark of Microsoft. This project is not affiliated with either company.

---

## Tiếng Việt

App Windows cho **iPair** và **iPair Pro**. Mở app, giữ nút trên iPair 6 giây, app tự tìm và tự kết nối. Trong app chỉnh được âm lượng, kiểu âm, 5 cột âm và tần số, chọn tai nghe hoặc loa, hẹn giờ tự tắt và cập nhật iPair.

**Tải về:** lấy file `iPair_Setup` ở trang [Releases](https://github.com/phiqd/ipair-windows/releases/latest) rồi chạy. File cài chưa có chữ ký số nên Windows có thể cảnh báo. Nếu bạn tải đúng từ trang này thì bấm **More info**, rồi **Run anyway**.

Cần Windows 10 trở lên (64-bit), máy có Bluetooth LE.

Cách build trên Linux hoặc WSL: cài công cụ như phần [Build](#build), rồi chạy `./build.sh`. Bộ cài nằm trong thư mục `dist`.

Giấy phép: GPL-3.0. Ai phát hành bản sửa đổi thì cũng phải mở mã nguồn theo giấy phép này.
