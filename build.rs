use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=web");
    println!("cargo:rerun-if-changed=src/native.js");
    println!("cargo:rerun-if-changed=assets");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    // Biểu tượng và thông tin phiên bản của iPair.exe
    let out = format!("{}/app.o", std::env::var("OUT_DIR").unwrap());
    let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    let ok = Command::new("x86_64-w64-mingw32-windres")
        .args(["-c", "65001", "-I", "assets"])
        .arg(format!("-DVER_NUM={},0", v.replace('.', ",")))
        .arg(format!("-DVER_STR=\\\"{v}\\\""))
        .args(["assets/app.rc", "-O", "coff", "-o", &out])
        .status()
        .expect("windres")
        .success();
    assert!(ok, "windres failed");
    println!("cargo:rustc-link-arg-bins={out}");
}
