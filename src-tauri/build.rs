const APP_MANIFEST: &str = r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
</assembly>
"#;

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
        cc_builder.static_crt(true);
    }
    println!("cargo:rerun-if-changed=src/native_hook.cpp");
    cc_builder.compile("native_hook");
    let windows_attrs = tauri_build::WindowsAttributes::new()
        .window_icon_path("icons/icon.ico")
        .app_manifest(APP_MANIFEST);
    let attrs = tauri_build::Attributes::new().windows_attributes(windows_attrs);
    tauri_build::try_build(attrs).expect("failed to run tauri-build");
}
