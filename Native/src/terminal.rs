//! The `dolisty` command in a terminal (Settings → Terminal command).
//!
//! The installers put the command on the PATH: the Windows MSI adds its
//! folder to the system PATH and ships `dolisty.com`, a console front for
//! the windowed `dolisty.exe` (see packaging/windows/console); the .deb
//! installs /usr/bin/dolisty. This module checks whether a terminal will
//! find this copy of Dolisty, and registers it for the current user when
//! it will not, without administrator rights where the system allows:
//!
//! - Windows: the folder of dolisty.exe goes on the user's own PATH
//!   (HKCU\Environment), and running programs are told about the change.
//! - macOS: a /usr/local/bin/dolisty link to the app's program (on every
//!   Mac's PATH). The system asks for an administrator password when that
//!   folder is not writable.
//! - Linux: a ~/.local/bin/dolisty link (to the AppImage when run from
//!   one), and ~/.profile puts that folder on the PATH if nothing does.

use std::path::{Path, PathBuf};

/// The command's name.
pub const NAME: &str = "dolisty";

/// Whether a terminal finds this copy of Dolisty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// `dolisty` runs this copy.
    Ready,
    /// `dolisty` runs another copy, at this path.
    Other(PathBuf),
    /// A terminal does not find `dolisty`.
    Missing,
}

/// The program a terminal should run: the AppImage file when Dolisty runs
/// from one (its own exe is in a temporary mount), otherwise this exe.
pub fn target() -> Option<PathBuf> {
    if let Some(image) = std::env::var_os("APPIMAGE").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(image));
    }
    std::env::current_exe().ok()
}

/// Whether two paths name the same file (links followed; on Windows case
/// does not matter).
pub fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => {
            if cfg!(windows) {
                a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
            } else {
                a == b
            }
        }
        _ => false,
    }
}

/// Split a PATH value into its folders, without empty entries.
pub fn split_path(value: &str, sep: char) -> Vec<String> {
    value
        .split(sep)
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(String::from)
        .collect()
}

/// A folder as PATH comparisons see it: no trailing slash, no quotes, and
/// on Windows no case.
fn norm(dir: &str, windows: bool) -> String {
    let d = dir.trim().trim_matches('"');
    let d = d.trim_end_matches(['/', '\\']);
    if windows {
        d.replace('/', "\\").to_lowercase()
    } else {
        d.to_string()
    }
}

/// A Windows PATH value (`;`-separated) with `dir` at the end, and without
/// the folders `stale` says once held Dolisty but no longer do. `None` when
/// nothing needs to change.
pub fn with_dir(value: &str, dir: &str, stale: impl Fn(&str) -> bool) -> Option<String> {
    let want = norm(dir, true);
    let mut dirs = split_path(value, ';');
    let before = dirs.len();
    dirs.retain(|d| norm(d, true) == want || !stale(d));
    let removed = dirs.len() != before;
    let present = dirs.iter().any(|d| norm(d, true) == want);
    if present && !removed {
        return None;
    }
    if !present {
        dirs.push(dir.trim_end_matches('\\').to_string());
    }
    Some(dirs.join(";"))
}

/// The first `dolisty` a terminal would run with this PATH. On Windows the
/// console front (`.com`) comes before the `.exe`, as PATHEXT orders them.
pub fn find_on(path: &str, windows: bool) -> Option<PathBuf> {
    let names: &[&str] = if windows {
        &["dolisty.com", "dolisty.exe"]
    } else {
        &[NAME]
    };
    let sep = if windows { ';' } else { ':' };
    for dir in split_path(path, sep) {
        for name in names {
            let candidate = Path::new(dir.trim_matches('"')).join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// The status for `found` (what a terminal runs) against this copy.
pub fn status_of(found: Option<PathBuf>, target: &Path) -> Status {
    match found {
        None => Status::Missing,
        Some(found) => {
            // dolisty.com beside dolisty.exe is the same copy.
            let program = if found
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("com"))
            {
                found.with_extension("exe")
            } else {
                found.clone()
            };
            if same_file(&program, target) {
                Status::Ready
            } else {
                Status::Other(found)
            }
        }
    }
}

/// Whether `dolisty` in a new terminal runs this copy.
pub fn status() -> Status {
    let Some(target) = target() else {
        return Status::Missing;
    };
    status_of(imp::find(), &target)
}

/// Make `dolisty` in a new terminal run this copy. Returns what to tell
/// the user. On a Mac that needs a password this asks for it, so call it
/// off the window's thread.
pub fn register() -> Result<String, String> {
    let target = target().ok_or_else(|| {
        crate::i18n::t("Dolisty could not find its own program file.").to_string()
    })?;
    imp::register(&target)
}

/// Write `path` as a link to `target`, replacing an older link (never a
/// real file).
#[cfg(unix)]
pub fn link(path: &Path, target: &Path) -> std::io::Result<()> {
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if !meta.file_type().is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("{} is a file, not a link", path.display()),
            ));
        }
        std::fs::remove_file(path)?;
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::os::unix::fs::symlink(target, path)
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::i18n::t;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, RegSetKeyValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_EXPAND_SZ,
        RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    const SYSTEM_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
    const USER_KEY: &str = "Environment";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    /// A PATH value as stored, `%VARIABLES%` not expanded.
    fn read(root: HKEY, key: &str) -> Option<String> {
        let (key, name) = (wide(key), wide("Path"));
        let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
        let mut size = 0u32;
        // SAFETY: registry reads into a buffer of the size Windows reports.
        unsafe {
            if RegGetValueW(
                root,
                key.as_ptr(),
                name.as_ptr(),
                flags,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            ) != ERROR_SUCCESS
            {
                return None;
            }
            let mut buf = vec![0u16; (size as usize).div_ceil(2) + 1];
            let mut size = (buf.len() * 2) as u32;
            if RegGetValueW(
                root,
                key.as_ptr(),
                name.as_ptr(),
                flags,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            ) != ERROR_SUCCESS
            {
                return None;
            }
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Some(String::from_utf16_lossy(&buf[..len]))
        }
    }

    fn expand(s: &str) -> String {
        let src = wide(s);
        // SAFETY: the first call asks for the size, the second fills it.
        unsafe {
            let n = ExpandEnvironmentStringsW(src.as_ptr(), std::ptr::null_mut(), 0);
            if n == 0 {
                return s.to_string();
            }
            let mut buf = vec![0u16; n as usize];
            let n = ExpandEnvironmentStringsW(src.as_ptr(), buf.as_mut_ptr(), n);
            let len = (n as usize).saturating_sub(1).min(buf.len());
            String::from_utf16_lossy(&buf[..len])
        }
    }

    /// The PATH a new terminal gets: the system's, then the user's. Read
    /// from the registry, since this process's own copy is as old as it is.
    fn new_terminal_path() -> String {
        let system = read(HKEY_LOCAL_MACHINE, SYSTEM_KEY).unwrap_or_default();
        let user = read(HKEY_CURRENT_USER, USER_KEY).unwrap_or_default();
        expand(&format!("{system};{user}"))
    }

    pub fn find() -> Option<PathBuf> {
        find_on(&new_terminal_path(), true)
    }

    pub fn register(target: &Path) -> Result<String, String> {
        let dir = target
            .parent()
            .ok_or_else(|| t("Dolisty could not find its own program file.").to_string())?;
        let dir = dir.display().to_string();
        let current = read(HKEY_CURRENT_USER, USER_KEY).unwrap_or_default();
        // A folder that once held Dolisty (an older portable copy) but no
        // longer does is dropped from the user's PATH.
        let stale = |d: &str| {
            let d = Path::new(&expand(d)).to_path_buf();
            let named = d
                .file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase().contains("dolisty"));
            named && !d.join("dolisty.exe").exists()
        };
        if let Some(value) = with_dir(&current, &dir, stale) {
            let (key, name, data) = (wide(USER_KEY), wide("Path"), wide(&value));
            // SAFETY: writes a string value of the length given.
            let status = unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    name.as_ptr(),
                    REG_EXPAND_SZ,
                    data.as_ptr().cast(),
                    (data.len() * 2) as u32,
                )
            };
            if status != ERROR_SUCCESS {
                return Err(t("Windows did not let Dolisty change your PATH.").to_string());
            }
            // Tell Explorer (and so terminals opened from it from now on).
            let env = wide("Environment");
            // SAFETY: a broadcast with a string that outlives the call.
            unsafe {
                SendMessageTimeoutW(
                    HWND_BROADCAST,
                    WM_SETTINGCHANGE,
                    0,
                    env.as_ptr() as isize,
                    SMTO_ABORTIFHUNG,
                    3000,
                    std::ptr::null_mut(),
                );
            }
        }
        Ok(t("Done. Open a new terminal window and type dolisty help.").to_string())
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use crate::i18n::t;

    /// Where the link goes: in /etc/paths, so every terminal finds it.
    pub const LINK: &str = "/usr/local/bin/dolisty";

    /// Folders that are on a Mac terminal's PATH (the window itself gets a
    /// shorter one from launchd), Homebrew's included.
    fn terminal_path() -> String {
        let mut dirs = vec![
            "/usr/local/bin".to_string(),
            "/opt/homebrew/bin".to_string(),
        ];
        if let Ok(paths) = std::fs::read_to_string("/etc/paths") {
            dirs.extend(paths.lines().map(str::to_string));
        }
        if let Ok(own) = std::env::var("PATH") {
            dirs.push(own);
        }
        dirs.join(":")
    }

    pub fn find() -> Option<PathBuf> {
        find_on(&terminal_path(), false)
    }

    /// A string for AppleScript's `quoted form of`, inside double quotes.
    fn applescript_string(s: &str) -> String {
        s.replace('\\', "\\\\").replace('"', "\\\"")
    }

    pub fn register(target: &Path) -> Result<String, String> {
        let done = t("Done. Open a new terminal window and type dolisty help.").to_string();
        match link(Path::new(LINK), target) {
            Ok(()) => return Ok(done),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Err(e.to_string()),
            Err(_) => {}
        }
        // /usr/local/bin belongs to the system: ask for a password.
        let script = format!(
            "do shell script (\"mkdir -p /usr/local/bin && ln -sfn \" & quoted form of \"{}\" & \" {LINK}\") with prompt \"{}\" with administrator privileges",
            applescript_string(&target.display().to_string()),
            applescript_string(t("Dolisty wants to add the dolisty command for terminals.")),
        );
        let out = std::process::Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg(script)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(done)
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            if err.contains("-128") {
                Err(t("Cancelled.").to_string())
            } else {
                Err(err.trim().to_string())
            }
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::*;
    use crate::i18n::t;

    fn local_bin() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".local").join("bin"))
    }

    pub fn find() -> Option<PathBuf> {
        let mut path = std::env::var("PATH").unwrap_or_default();
        // Most systems put ~/.local/bin on the PATH at sign-in once it
        // exists, which this window may have started before.
        if let Some(bin) = local_bin().filter(|b| b.is_dir()) {
            if profile_adds(&bin) {
                path = format!("{path}:{}", bin.display());
            }
        }
        find_on(&path, false)
    }

    /// Whether the shell start-up files put ~/.local/bin on the PATH.
    fn profile_adds(_bin: &Path) -> bool {
        let Some(home) = dirs::home_dir() else {
            return false;
        };
        [
            ".profile",
            ".bash_profile",
            ".bashrc",
            ".zshrc",
            ".zprofile",
        ]
        .iter()
        .filter_map(|f| std::fs::read_to_string(home.join(f)).ok())
        .any(|text| text.contains(".local/bin"))
    }

    pub fn register(target: &Path) -> Result<String, String> {
        let bin =
            local_bin().ok_or_else(|| t("Dolisty could not find your home folder.").to_string())?;
        link(&bin.join(NAME), target).map_err(|e| e.to_string())?;
        let on_path = std::env::var("PATH")
            .map(|p| {
                split_path(&p, ':')
                    .iter()
                    .any(|d| norm(d, false) == norm(&bin.display().to_string(), false))
            })
            .unwrap_or(false);
        if on_path || profile_adds(&bin) {
            return Ok(t("Done. Open a new terminal window and type dolisty help.").to_string());
        }
        let profile = dirs::home_dir()
            .map(|h| h.join(".profile"))
            .ok_or_else(|| t("Dolisty could not find your home folder.").to_string())?;
        let mut text = std::fs::read_to_string(&profile).unwrap_or_default();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str("\n# Added by Dolisty: the dolisty command in terminals.\nexport PATH=\"$HOME/.local/bin:$PATH\"\n");
        std::fs::write(&profile, text).map_err(|e| e.to_string())?;
        Ok(t("Done. Sign out and back in (or open a new login terminal), then type dolisty help.").to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_folder_once() {
        let never = |_: &str| false;
        assert_eq!(
            with_dir(
                r"C:\Tools;%USERPROFILE%\bin",
                r"C:\Program Files\Dolisty",
                never
            )
            .as_deref(),
            Some(r"C:\Tools;%USERPROFILE%\bin;C:\Program Files\Dolisty")
        );
        assert_eq!(
            with_dir("", r"C:\Dolisty\", never).as_deref(),
            Some(r"C:\Dolisty")
        );
        // Already there, in another case or with a trailing backslash.
        assert_eq!(
            with_dir(
                r"c:\program files\dolisty\;C:\x",
                r"C:\Program Files\Dolisty",
                never
            ),
            None
        );
    }

    #[test]
    fn drops_stale_folders_but_keeps_its_own() {
        let stale = |d: &str| d.contains("Old");
        assert_eq!(
            with_dir(r"C:\Old Dolisty;C:\x;C:\Dolisty", r"C:\Dolisty", stale).as_deref(),
            Some(r"C:\x;C:\Dolisty")
        );
        assert_eq!(with_dir(r"C:\Old;;C:\x", r"C:\Old", stale), None);
    }

    #[test]
    fn finds_the_first_copy_and_knows_it() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let empty = tempfile::tempdir().unwrap();
        for d in [&a, &b] {
            std::fs::write(d.path().join(NAME), "").unwrap();
        }
        let path = format!(
            "{}::{}:{}",
            empty.path().display(),
            a.path().display(),
            b.path().display()
        );
        let found = find_on(&path, false).unwrap();
        assert_eq!(found, a.path().join(NAME));
        assert_eq!(
            status_of(Some(found.clone()), &a.path().join(NAME)),
            Status::Ready
        );
        assert_eq!(
            status_of(Some(found.clone()), &b.path().join(NAME)),
            Status::Other(found)
        );
        assert_eq!(
            status_of(
                find_on(&empty.path().display().to_string(), false),
                &a.path().join(NAME)
            ),
            Status::Missing
        );
    }

    #[test]
    fn windows_prefers_the_console_front() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("dolisty.exe"), "").unwrap();
        let path = format!("\"{}\"", d.path().display());
        assert_eq!(find_on(&path, true).unwrap(), d.path().join("dolisty.exe"));
        std::fs::write(d.path().join("dolisty.com"), "").unwrap();
        assert_eq!(find_on(&path, true).unwrap(), d.path().join("dolisty.com"));
        // The front stands for the exe beside it.
        assert_eq!(
            status_of(find_on(&path, true), &d.path().join("dolisty.exe")),
            Status::Ready
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_finds_its_target_and_never_replaces_a_file() {
        let d = tempfile::tempdir().unwrap();
        let app = d.path().join("Dolisty");
        std::fs::write(&app, "").unwrap();
        let bin = d.path().join("bin");
        link(&bin.join(NAME), &app).unwrap();
        link(&bin.join(NAME), &app).unwrap(); // again: replaces its own link
        assert_eq!(
            status_of(find_on(&bin.display().to_string(), false), &app),
            Status::Ready
        );
        let file = d.path().join("file");
        std::fs::write(&file, "x").unwrap();
        assert!(link(&file, &app).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "x");
    }
}
