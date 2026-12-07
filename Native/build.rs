//! Build script: on Windows targets, embed the application icon and version
//! details into dolisty.exe, so Explorer, the taskbar, the Start menu and
//! "Installed apps" show the Dolisty icon instead of the generic one.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=packaging/icons/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("packaging/icons/icon.ico");
    res.set("ProductName", "Dolisty");
    res.set("FileDescription", "Dolisty");
    res.set("CompanyName", "Dolisty");
    res.set("OriginalFilename", "dolisty.exe");
    res.set("InternalName", "dolisty");
    res.compile()
        .expect("embed the Windows icon and version resource");
}
