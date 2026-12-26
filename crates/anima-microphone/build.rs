fn main() {
    println!("cargo:rerun-if-changed=native/microphone.m");
    println!("cargo:rerun-if-changed=native/caller.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    cc::Build::new()
        .files(["native/microphone.m", "native/caller.m"])
        .flag("-fobjc-arc")
        .flag("-Wall")
        .flag("-Werror")
        .compile("anima_microphone");
    for framework in ["AVFoundation", "AudioToolbox", "Foundation", "Security"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
