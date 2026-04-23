fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-search={manifest_dir}");
    println!("cargo:rustc-link-arg=-Tapp_desc.x");
    println!("cargo:rerun-if-changed=app_desc.x");
    println!("cargo:rerun-if-changed=build.rs");
}
