use std::process::Command;
fn main() {
    println!("cargo:rerun-if-changed=art");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let res = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("app.o");
    let program = if cfg!(windows) {
        "windres"
    } else {
        "x86_64-w64-mingw32-windres"
    };
    assert!(Command::new(program)
        .current_dir("art")
        .args(["Glassify.rc", "-O", "coff", "-o"])
        .arg(&res)
        .status()
        .expect("MinGW windres")
        .success());
    println!("cargo:rustc-link-arg={}", res.display());
}
