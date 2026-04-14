//! Build script for wdisplays.
//!
//! This build script handles protocol generation and other build-time tasks.

use std::env;
use std::path::Path;

fn main() {
    // Set the library name
    println!("cargo:rustc-link-lib=dylib=pkgconfig");
    
    // Get the target
    let target = env::var("TARGET").unwrap_or_else(|_| "x86_64-unknown-linux-gnu".to_string());
    
    // Print cargo features
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=src");
    
    // Print target info
    println!("cargo:rustc-cfg=target_os={:?}", target.split('-').next().map(|s| s.as_str()).unwrap_or("unknown"));
    
    // TODO: Add protocol generation here once wayland-protocols is properly configured
}
