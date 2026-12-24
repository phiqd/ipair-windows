#!/bin/sh
# Đóng app Windows từ trang app khách:  ./build.sh [trang.html]   ->  dist/iPair_Setup_<bản>.exe
# Cần: rust + target x86_64-pc-windows-gnu, mingw-w64, nsis, python3
set -e
cd "$(dirname "$0")"
python3 build_web.py "${1:-web/page.html}"
cargo build --release --target x86_64-pc-windows-gnu
rm -rf dist; mkdir dist
cp target/x86_64-pc-windows-gnu/release/iPair.exe dist/
cp "$(ls -t target/x86_64-pc-windows-gnu/release/build/webview2-com-sys-*/out/x64/WebView2Loader.dll | head -1)" dist/
python3 licenses.py
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
makensis -V2 -DVER="$ver" -DBIN=dist installer.nsi
mv "iPair_Setup_$ver.exe" dist/
ls -l dist
