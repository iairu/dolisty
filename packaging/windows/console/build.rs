//! On Windows targets, give dolisty.com the same icon and version resource
//! as dolisty.exe: Windows Installer compares file versions when it
//! decides whether an upgrade may replace the installed copy. The version
//! is the app's own, read from Native/Cargo.toml, so this crate needs no
//! version bump of its own.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../../Native/packaging/icons/icon.ico");
    println!("cargo:rerun-if-changed=../../../Native/Cargo.toml");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest =
        std::fs::read_to_string("../../../Native/Cargo.toml").expect("read Native/Cargo.toml");
    let version = manifest
        .lines()
        .find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
        .expect("the app's version in Native/Cargo.toml");
    let core = version.split(['-', '+']).next().unwrap_or(version);
    let mut parts = core.split('.').map(|n| n.parse::<u64>().unwrap_or(0));
    let (major, minor, patch) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    let packed = (major << 48) | (minor << 32) | (patch << 16);
    let mut res = winresource::WindowsResource::new();
    res.set_version_info(winresource::VersionInfo::FILEVERSION, packed);
    res.set_version_info(winresource::VersionInfo::PRODUCTVERSION, packed);
    res.set("FileVersion", &format!("{core}.0"));
    res.set("ProductVersion", version);
    res.set_icon("../../../Native/packaging/icons/icon.ico");
    res.set("ProductName", "Dolisty");
    res.set("FileDescription", "Dolisty command line");
    res.set("CompanyName", "Dolisty");
    res.set("OriginalFilename", "dolisty.com");
    res.set("InternalName", "dolisty");
    res.compile()
        .expect("embed the Windows icon and version resource");
}
