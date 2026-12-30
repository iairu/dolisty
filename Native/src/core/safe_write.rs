//! Files that survive a crash and a power cut: the new content goes into a
//! file of its own, is on the disk before it takes the old one's place, and
//! only then is the old one gone. Whenever the power goes, the old or the
//! new content is there, whole.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// The end of the names of files that are being written.
pub(crate) const UNFINISHED: &str = ".tmp";

/// Replace `path` (or make it) with `bytes`. When this returns an error the
/// old file is still there as it was.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Through a link to the file it points at, instead of replacing the link.
    let path = &fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let new = beside(path)?;
    let done = fill(&new, path, bytes).and_then(|_| replace(&new, path));
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done
}

/// The same for a file in a folder of the person's choice (an export, a
/// calendar another app has open). Where a file can be changed but not
/// replaced, it is written in place.
pub fn write_export(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write(path, bytes).or_else(|e| {
        // Not when the disk is full: that would lose the old content too.
        let refused = e.kind() == io::ErrorKind::PermissionDenied
            || (cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)));
        if refused {
            fs::write(path, bytes)
        } else {
            Err(e)
        }
    })
}

/// Delete a file. A power cut may bring it back.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    fs::remove_file(path)?;
    #[cfg(test)]
    trace::log(trace::Op::Remove(path.into()));
    Ok(())
}

/// Wait until the disk has a file's content. Some network folders cannot
/// say; that is no reason not to save there.
pub(crate) fn flush(file: &File) -> io::Result<()> {
    match file.sync_all() {
        Err(e) if matches!(e.kind(), io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput) => {
            Ok(())
        }
        other => other,
    }
}

/// A name of its own in the same folder, also when the window and the
/// command line save at the same time.
fn beside(path: &Path) -> io::Result<PathBuf> {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    Ok(path.with_file_name(format!(
        ".{}.{}-{}{UNFINISHED}",
        name.to_string_lossy(),
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    )))
}

fn fill(new: &Path, old: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(new)?;
    // Who may read the old file may read the new one, and nobody else.
    #[cfg(unix)]
    if let Ok(meta) = fs::metadata(old) {
        let _ = file.set_permissions(meta.permissions());
    }
    #[cfg(not(unix))]
    let _ = old;
    file.write_all(bytes)?;
    #[cfg(test)]
    trace::log(trace::Op::Write(new.into(), bytes.to_vec()));
    flush(&file)?;
    #[cfg(test)]
    trace::log(trace::Op::Sync(new.into()));
    Ok(())
}

pub(crate) fn replace(new: &Path, path: &Path) -> io::Result<()> {
    let mut tries = 0;
    while let Err(e) = fs::rename(new, path) {
        // On Windows an antivirus or a sync program may hold the old file
        // for a moment.
        tries += 1;
        if !cfg!(windows) || tries > 10 {
            return Err(e);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    #[cfg(test)]
    trace::log(trace::Op::Rename(new.into(), path.into()));
    // The new name has to reach the disk too. Windows does that by itself
    // and cannot open a folder for it.
    #[cfg(unix)]
    if let Some(dir) = path.parent() {
        let _ = File::open(dir).and_then(|d| d.sync_all());
    }
    #[cfg(test)]
    if let Some(dir) = path.parent() {
        trace::log(trace::Op::SyncDir(dir.into()));
    }
    Ok(())
}

/// What was done to the disk, step by step, for the power cut tests.
#[cfg(test)]
pub(crate) mod trace {
    use std::cell::RefCell;
    use std::path::PathBuf;

    #[derive(Clone, Debug, PartialEq)]
    pub enum Op {
        Write(PathBuf, Vec<u8>),
        Sync(PathBuf),
        Rename(PathBuf, PathBuf),
        SyncDir(PathBuf),
        Remove(PathBuf),
    }

    thread_local! {
        static LOG: RefCell<Option<Vec<Op>>> = const { RefCell::new(None) };
    }

    pub fn log(op: Op) {
        LOG.with(|l| {
            if let Some(log) = &mut *l.borrow_mut() {
                log.push(op);
            }
        });
    }

    /// The steps `work` takes on this thread.
    pub fn record(work: impl FnOnce()) -> Vec<Op> {
        LOG.with(|l| *l.borrow_mut() = Some(Vec::new()));
        work();
        LOG.with(|l| l.borrow_mut().take()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_whole_files_and_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        write(&path, b"one").unwrap();
        write(&path, b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        // One that cannot be replaced stays, and so does nothing else.
        let folder = dir.path().join("folder");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("x"), "x").unwrap();
        assert!(write(&folder, b"three").is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn keeps_links_and_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.json");
        fs::write(&real, "old").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        let link = dir.path().join("link.json");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write(&link, b"new").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read(&real).unwrap(), b"new");
        assert_eq!(fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
