use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/app.ico");

    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let obj = out.join("app_res.o");

    let status = Command::new("windres")
        .arg("--input")
        .arg("app.rc")
        .arg("--output-format")
        .arg("coff")
        .arg("--output")
        .arg(&obj)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg={}", obj.display());
        }
        other => {
            println!("cargo:warning=windres failed ({:?}); executable icon not embedded", other);
        }
    }
}