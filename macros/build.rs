use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-env-changed=DEFMT_LOG");

    // `proc_macro::Span::file` was stabilized in Rust 1.88; detect whether the
    // current compiler provides it so that `defmt::file!()` can use it when available.
    println!("cargo:rustc-check-cfg=cfg(defmt_span_file)");
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let version = Command::new(rustc)
        .arg("--version")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok());
    if let Some(version) = version {
        // "rustc 1.88.0 (6b00bc3880198600130e1cf62b8f8a 2025-06-23)" or
        // "rustc 1.90.0-nightly (hash 2026-11-12)"
        let minor = version
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.split('.').nth(1))
            .and_then(|m| m.parse::<u32>().ok());
        if minor.is_some_and(|m| m >= 88) {
            println!("cargo:rustc-cfg=defmt_span_file");
        }
    }
}
