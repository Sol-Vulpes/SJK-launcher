//! Embeds the launcher's icon into the Windows exe (Explorer, pinned taskbar entries,
//! shortcuts). The window and tray icons come from `brand::ICON` at run time.

fn main() {
    let icon = "assets/jof/launcher-icon.ico";
    println!("cargo:rerun-if-changed={icon}");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon(icon);
        resource.set("ProductName", "JoF Launcher");
        resource.set("FileDescription", "JoF Launcher");
        if let Err(error) = resource.compile() {
            panic!("could not embed the exe icon: {error}");
        }
    }
}
