fn main() {
    println!("cargo::rerun-if-changed=src/encoder.c");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    cc::Build::new()
        .warnings_into_errors(true)
        .file("src/encoder.c")
        .compile("anima_device_avc");
    for framework in [
        "CoreFoundation",
        "CoreGraphics",
        "CoreMedia",
        "CoreVideo",
        "ImageIO",
        "VideoToolbox",
    ] {
        println!("cargo::rustc-link-lib=framework={framework}");
    }
}
