fn main() {
    println!("cargo:rerun-if-changed=native/hold_key.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    cc::Build::new()
        .file("native/hold_key.m")
        .flag("-fobjc-arc")
        .flag("-Wall")
        .flag("-Werror")
        .compile("anima_hold_key");
    for framework in ["AppKit", "ApplicationServices", "Carbon"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
