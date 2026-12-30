//! Settings → Applications menu: an AppImage is a single file that no
//! package manager put in the menu, so Dolisty can add itself there for this
//! user, with its icon, and take itself out again. The .deb brings its own
//! entry, so this is offered only when Dolisty runs as an AppImage.

use std::path::{Path, PathBuf};

/// Named after the window's app id, so the desktop shows the window under
/// this entry and with its icon.
const ENTRY: &str = "applications/app.dolisty.desktop.desktop";
const ICON: &str = "icons/hicolor/256x256/apps/app.dolisty.desktop.png";
const ICON_PNG: &[u8] = include_bytes!("../packaging/icons/256x256.png");

/// The AppImage this Dolisty runs from, if it does.
pub fn appimage() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
}

/// Whether the menu has an entry made by [`add`].
pub fn added() -> bool {
    dirs::data_dir().is_some_and(|d| d.join(ENTRY).is_file())
}

/// Put the AppImage in this user's applications menu.
pub fn add() -> Result<(), String> {
    let image = appimage().ok_or("Not an AppImage")?;
    let data = dirs::data_dir().ok_or("No data folder")?;
    write(&data, &image).map_err(|e| e.to_string())?;
    refresh(&data);
    Ok(())
}

/// Take it out of the menu again.
pub fn remove() -> Result<(), String> {
    let data = dirs::data_dir().ok_or("No data folder")?;
    erase(&data).map_err(|e| e.to_string())?;
    refresh(&data);
    Ok(())
}

/// At the start: an entry made earlier follows the AppImage to a new place
/// or a new file name.
pub fn follow() {
    let (Some(image), Some(data)) = (appimage(), dirs::data_dir()) else {
        return;
    };
    let entry = data.join(ENTRY);
    if std::fs::read_to_string(&entry).is_ok_and(|now| now != body(&image))
        && write(&data, &image).is_ok()
    {
        refresh(&data);
    }
}

fn write(data: &Path, image: &Path) -> std::io::Result<()> {
    for (name, bytes) in [(ICON, ICON_PNG), (ENTRY, body(image).as_bytes())] {
        let file = data.join(name);
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(file, bytes)?;
    }
    Ok(())
}

fn erase(data: &Path) -> std::io::Result<()> {
    for name in [ENTRY, ICON] {
        match std::fs::remove_file(data.join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// The menu entry. With `TryExec` the menu leaves it out once the AppImage
/// is deleted.
fn body(image: &Path) -> String {
    let path = image.display().to_string();
    format!(
        "[Desktop Entry]\nType=Application\nName=Dolisty\nGenericName=To-do list\nComment=Tasks, boards, a calendar and reminders\nTryExec={}\nExec={}\nIcon=app.dolisty.desktop\nTerminal=false\nCategories=Office;ProjectManagement;\nStartupWMClass=app.dolisty.desktop\nActions=quick-add;\n\n[Desktop Action quick-add]\nName=Quick add\nExec={} --quick-add\n",
        path.replace('\\', "\\\\"),
        exec(&path),
        exec(&path),
    )
}

/// A path as the first word of `Exec=`: quoted for the command line, and
/// that once more for the file's own backslashes.
fn exec(path: &str) -> String {
    let mut quoted = String::from("\"");
    for c in path.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            '%' => quoted.push_str("%%"),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted.replace('\\', "\\\\")
}

/// Let the desktop notice; most do by themselves.
fn refresh(data: &Path) {
    let run = |program: &str, args: &[&std::ffi::OsStr]| {
        let _ = std::process::Command::new(program)
            .args(args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    };
    run(
        "update-desktop-database",
        &[data.join("applications").as_os_str()],
    );
    run(
        "gtk-update-icon-cache",
        &[
            "-q".as_ref(),
            "-t".as_ref(),
            data.join("icons/hicolor").as_os_str(),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_comes_with_its_icon_and_goes_again() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), Path::new("/home/me/Apps/Dolisty.AppImage")).unwrap();
        let text = std::fs::read_to_string(dir.path().join(ENTRY)).unwrap();
        assert!(text.contains("\nExec=\"/home/me/Apps/Dolisty.AppImage\"\n"));
        assert!(text.contains("\nTryExec=/home/me/Apps/Dolisty.AppImage\n"));
        assert!(dir.path().join(ICON).is_file());
        erase(dir.path()).unwrap();
        assert!(!dir.path().join(ENTRY).exists());
        assert!(!dir.path().join(ICON).exists());
        // Nothing left to remove is no failure.
        erase(dir.path()).unwrap();
    }

    #[test]
    fn odd_paths_are_quoted() {
        assert_eq!(exec("/a b/100% $x"), r#""/a b/100%% \\$x""#);
        assert_eq!(exec(r#"/a"b\c"#), r#""/a\\"b\\\\c""#);
    }
}
