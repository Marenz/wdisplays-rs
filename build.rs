//! Build script for wdisplays.
//!
//! This build script handles protocol generation and other build-time tasks.

fn main() {
    // Print cargo features
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=src");

    // TODO: Add protocol generation here once wayland-protocols is properly configured
}
