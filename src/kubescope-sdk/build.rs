//! Records the Rust compiler that builds the SDK: an extension is a Rust library
//! loaded into the app, so it only fits an app built with the same compiler.

use std::process::Command;

fn main() {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = Command::new(rustc)
        .arg("--version")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map_or_else(|| "unknown".to_string(), |text| text.trim().to_string());
    println!("cargo:rustc-env=KUBESCOPE_RUSTC={version}");
    println!("cargo:rerun-if-changed=build.rs");
}
