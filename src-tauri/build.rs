fn main() {
    println!("cargo:rustc-link-arg=/NODEFAULTLIB:bcryptprimitives.lib");
    println!("cargo:rustc-link-arg=/ALTERNATENAME:ProcessPrng=SystemFunction036");
    println!("cargo:rustc-link-arg=/DELAYLOAD:bcryptprimitives.dll");
    println!("cargo:rustc-link-arg=/DELAYLOAD:api-ms-win-core-synch-l1-2-0.dll");
    println!("cargo:rustc-link-arg=/DELAYLOAD:comctl32.dll");
    println!("cargo:rustc-link-arg=delayimp.lib");

    let mut cc_builder = cc::Build::new();
    cc_builder.cpp(true).file("src/native_hook.cpp");
    if cfg!(target_env = "msvc") {
        cc_builder.flag("/utf-8");
    }
    println!("cargo:rerun-if-changed=src/native_hook.cpp");
    cc_builder.compile("native_hook");
    let attrs = tauri_build::Attributes::new()
        .windows_attributes(tauri_build::WindowsAttributes::new().window_icon_path("icons/icon.ico"));
    if let Err(e) = tauri_build::try_build(attrs) {
        eprintln!("tauri_build failed: {e}");
    }
}
