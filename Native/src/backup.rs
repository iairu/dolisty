//! Backups: one file for each day with everything in it, encrypted when
//! there is a password.
//!
//! A backup is a zip file with `data.json` (tasks, projects, settings and
//! the rest, without sign-ins) and the attached files. With a password that
//! zip is encrypted in the age format (<https://age-encryption.org>), so it
//! opens without Dolisty too: `age -d -o backup.zip backup.zip.age`.
//!
//! A new backup is written beside the old ones, read back and compared, and
//! only then takes its name. Old ones go after that.

use crate::core::model::AppData;
use crate::core::{safe_write, secrets, store};
use age::secrecy::SecretString;
use chrono::{DateTime, Local, NaiveDate};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufReader, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const PREFIX: &str = "dolisty-backup_";
const PLAIN: &str = ".zip";
const SEALED: &str = ".zip.age";
/// What auto export wrote before 0.9.2, over and over.
const BEFORE: &str = "dolisty_backup_auto.json";
const DATA: &str = "data.json";
const FILES: &str = "attachments/";
const README: &str = "A backup of Dolisty (https://dolisty.app).\n\n\
To bring it back, open Settings > Data > Restore a backup in Dolisty and choose this file.\n\n\
data.json holds the tasks, projects and settings, attachments/ the attached files.\n\
Passwords and other sign-ins are not in it.\n";
/// How hard a password is to try out: 2^18 rounds of scrypt, about a second
/// and 256 MB. The same as the `age` program.
const WORK: u8 = 18;
/// The most a file may ask for when it is opened (1 GB).
const MOST_WORK: u8 = 20;
/// The shortest password: a stolen file can be tried out for years.
pub const MIN_PASSWORD: usize = 8;
/// More text than any `data.json` has: a damaged or made-up file must not
/// fill the memory.
const MOST_TEXT: u64 = 1 << 30;

/// A backup to write.
pub struct Job {
    pub folder: PathBuf,
    /// This computer's name: several may write to one cloud folder.
    pub device: String,
    /// `None` leaves the file open to everybody who has it.
    pub password: Option<String>,
    /// Days with a backup that are kept.
    pub keep: usize,
    pub day: NaiveDate,
    pub data: AppData,
    pub attachments: PathBuf,
    /// The mark of the last backup. When nothing changed since, none is
    /// written.
    pub last: Option<u64>,
}

/// One that was written.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    pub mark: u64,
}

/// A backup in the folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub path: PathBuf,
    pub day: NaiveDate,
    pub device: String,
    pub encrypted: bool,
    pub size: u64,
}

#[derive(Debug, PartialEq)]
pub enum OpenError {
    NeedsPassword,
    WrongPassword,
    Broken(String),
}

fn broken(e: impl std::fmt::Display) -> OpenError {
    OpenError::Broken(e.to_string())
}

trait ReadSeek: Read + Seek + Send {}
impl<T: Read + Seek + Send> ReadSeek for T {}

/// A backup that was opened, with what is in it.
pub struct Opened {
    pub data: AppData,
    /// The attached files, by their stored names.
    pub files: Vec<String>,
    zip: ZipArchive<Box<dyn ReadSeek>>,
}

/// A computer's name as part of a file name.
fn slug(device: &str) -> String {
    let mut out = String::new();
    for c in device.chars().take(40) {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    match out.trim_end_matches('-') {
        "" => "computer".into(),
        name => name.into(),
    }
}

/// The backups in a folder, newest first.
pub fn list(folder: &Path) -> Vec<Found> {
    let mut out: Vec<Found> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let rest = name.strip_prefix(PREFIX)?;
            let (rest, encrypted) = match rest.strip_suffix(SEALED) {
                Some(rest) => (rest, true),
                None => (rest.strip_suffix(PLAIN)?, false),
            };
            let (device, day) = rest.rsplit_once('_')?;
            Some(Found {
                day: NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?,
                device: device.into(),
                encrypted,
                size: e.metadata().ok().filter(|m| m.is_file())?.len(),
                path: e.path(),
            })
        })
        .collect();
    out.sort_by(|a, b| b.day.cmp(&a.day).then_with(|| a.path.cmp(&b.path)));
    out
}

/// The attached files on this device.
fn attached(folder: &Path) -> Vec<(String, PathBuf, u64)> {
    let mut out: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let meta = e.metadata().ok().filter(|m| m.is_file())?;
            (!name.starts_with('.')).then(|| (name, e.path(), meta.len()))
        })
        .collect();
    out.sort();
    out
}

/// Write a backup, check it, and let old ones go. `None` when nothing
/// changed since the last one. Takes seconds: not for the window's thread.
pub fn write(job: Job) -> Result<Option<Made>, String> {
    write_with(job, WORK)
}

fn write_with(mut job: Job, work: u8) -> Result<Option<Made>, String> {
    secrets::remove(&mut job.data);
    let json = serde_json::to_vec_pretty(&job.data).map_err(|e| e.to_string())?;
    let files = attached(&job.attachments);
    let mut hasher = DefaultHasher::new();
    (&json, &files, &job.password, job.day, &job.folder).hash(&mut hasher);
    let mark = hasher.finish();
    let end = if job.password.is_some() { SEALED } else { PLAIN };
    let device = slug(&job.device);
    let name = format!("{PREFIX}{device}_{}{end}", job.day.format("%Y-%m-%d"));
    let path = job.folder.join(&name);
    if job.last == Some(mark) && path.exists() {
        return Ok(None);
    }
    fs::create_dir_all(&job.folder).map_err(|e| e.to_string())?;
    let new = job.folder.join(format!(
        ".{name}.{}{}",
        std::process::id(),
        safe_write::UNFINISHED
    ));
    let done = fill(&new, &job, &json, &files, work)
        .map_err(|e| e.to_string())
        .and_then(|_| check(&new, &job, &json, files.len()))
        .and_then(|_| safe_write::replace(&new, &path).map_err(|e| e.to_string()));
    if let Err(e) = done {
        let _ = fs::remove_file(&new);
        return Err(e);
    }
    let_go(&job.folder, &device, job.keep, &path);
    Ok(Some(Made { path, mark }))
}

fn fill(
    new: &Path,
    job: &Job,
    json: &[u8],
    files: &[(String, PathBuf, u64)],
    work: u8,
) -> io::Result<()> {
    let mut open = fs::OpenOptions::new();
    open.write(true).create(true).truncate(true);
    // Only for this person, whatever the folder allows.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
    let out = BufWriter::new(open.open(new)?);
    let out = match &job.password {
        None => pack(out, json, files)?,
        Some(password) => {
            let mut to = age::scrypt::Recipient::new(SecretString::from(password.clone()));
            to.set_work_factor(work);
            let sealed = age::Encryptor::with_recipients(std::iter::once(&to as _))
                .map_err(io::Error::other)?
                .wrap_output(out)?;
            pack(sealed, json, files)?.finish()?
        }
    };
    let file = out.into_inner().map_err(|e| e.into_error())?;
    safe_write::flush(&file)
}

/// The zip file, written from start to end.
fn pack<W: Write>(out: W, json: &[u8], files: &[(String, PathBuf, u64)]) -> io::Result<W> {
    let mut zip = ZipWriter::new_stream(out);
    let text = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(json.len() as u64 > u32::MAX as u64 / 2);
    zip.start_file("README.txt", text)?;
    zip.write_all(README.as_bytes())?;
    zip.start_file(DATA, text)?;
    zip.write_all(json)?;
    for (name, path, size) in files {
        // Pictures and documents are packed already.
        let plain = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .large_file(*size > u32::MAX as u64 / 2);
        zip.start_file(format!("{FILES}{name}"), plain)?;
        io::copy(&mut File::open(path)?, &mut zip)?;
    }
    Ok(zip.finish()?.into_inner())
}

/// Read a new backup back, whole.
fn check(new: &Path, job: &Job, json: &[u8], files: usize) -> Result<(), String> {
    let bad = |e: String| format!("the new backup does not read back: {e}");
    let mut opened = open(new, job.password.as_deref()).map_err(|e| bad(format!("{e:?}")))?;
    let same = read_text(&mut opened.zip).map_err(|e| bad(format!("{e:?}")))? == json;
    if !same || opened.files.len() != files {
        return Err(bad("something is missing".into()));
    }
    for i in 0..opened.zip.len() {
        // Reading to the end compares the checksum.
        let mut entry = opened.zip.by_index(i).map_err(|e| bad(e.to_string()))?;
        io::copy(&mut entry, &mut io::sink()).map_err(|e| bad(e.to_string()))?;
    }
    Ok(())
}

/// Delete this computer's backups of all but the last `keep` days, and what
/// `newest` replaced.
fn let_go(folder: &Path, device: &str, keep: usize, newest: &Path) {
    let mut days: Vec<NaiveDate> = Vec::new();
    for found in list(folder).into_iter().filter(|f| f.device == device) {
        if days.last() == Some(&found.day) || days.len() < keep.max(1) {
            if days.last() != Some(&found.day) {
                days.push(found.day);
            }
            // The same day with a password now, or without one.
            let replaced = found.path != newest
                && newest.file_name().is_some_and(|n| {
                    let day = found.day.format("_%Y-%m-%d.").to_string();
                    n.to_string_lossy().contains(&day)
                });
            if !replaced {
                continue;
            }
        }
        let _ = fs::remove_file(&found.path);
    }
    // The one file of older versions: the new backup has all of it.
    let _ = fs::remove_file(folder.join(BEFORE));
    // What a crash left half written.
    let old = SystemTime::now() - Duration::from_secs(24 * 3600);
    for e in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let ours = name.starts_with(&format!(".{PREFIX}")) && name.ends_with(safe_write::UNFINISHED);
        if ours && e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < old) {
            let _ = fs::remove_file(e.path());
        }
    }
}

fn read_text(zip: &mut ZipArchive<Box<dyn ReadSeek>>) -> Result<Vec<u8>, OpenError> {
    let entry = zip.by_name(DATA).map_err(broken)?;
    let mut json = Vec::new();
    entry.take(MOST_TEXT).read_to_end(&mut json).map_err(broken)?;
    Ok(json)
}

/// Open a backup. Takes about a second with a password.
pub fn open(path: &Path, password: Option<&str>) -> Result<Opened, OpenError> {
    open_from(BufReader::new(File::open(path).map_err(broken)?), password)
}

/// The same from anything that can be read.
pub fn open_from(
    mut file: impl Read + Seek + Send + 'static,
    password: Option<&str>,
) -> Result<Opened, OpenError> {
    let mut start = Vec::new();
    file.by_ref()
        .take(b"age-encryption.org/".len() as u64)
        .read_to_end(&mut start)
        .map_err(broken)?;
    file.rewind().map_err(broken)?;
    let inside: Box<dyn ReadSeek> = if start == b"age-encryption.org/" {
        let password = password.ok_or(OpenError::NeedsPassword)?;
        let mut key = age::scrypt::Identity::new(SecretString::from(password.to_string()));
        key.set_max_work_factor(MOST_WORK);
        let opened = age::Decryptor::new(file)
            .map_err(broken)?
            .decrypt(std::iter::once(&key as _))
            .map_err(|e| match e {
                age::DecryptError::DecryptionFailed
                | age::DecryptError::KeyDecryptionFailed
                | age::DecryptError::NoMatchingKeys => OpenError::WrongPassword,
                e => broken(e),
            })?;
        Box::new(opened)
    } else {
        Box::new(file)
    };
    let mut zip = ZipArchive::new(inside).map_err(broken)?;
    let json = read_text(&mut zip)?;
    let mut data: AppData = serde_json::from_slice(&json).map_err(broken)?;
    store::normalise(&mut data);
    let files = zip
        .file_names()
        .filter_map(|n| n.ok()?.strip_prefix(FILES).map(String::from))
        .filter(|n| !n.is_empty() && !n.contains(['/', '\\']))
        .collect();
    Ok(Opened { data, files, zip })
}

impl Opened {
    /// Put the attached files into a store's folder, but none over one that
    /// is there. Returns how many were missing.
    pub fn put_files(&mut self, store: &store::Store) -> io::Result<usize> {
        let mut put = 0;
        fs::create_dir_all(store.attachments_dir())?;
        for name in &self.files {
            let to = store.attachment_path(name);
            if to.exists() {
                continue;
            }
            let mut entry = self
                .zip
                .by_name(&format!("{FILES}{name}"))
                .map_err(io::Error::other)?;
            // Under another name until it is whole.
            let part = store.attachments_dir().join(format!(
                ".restored-{}{}",
                std::process::id(),
                safe_write::UNFINISHED
            ));
            let done = File::create(&part)
                .and_then(|mut f| io::copy(&mut entry, &mut f))
                .and_then(|_| fs::rename(&part, &to));
            if let Err(e) = done {
                let _ = fs::remove_file(&part);
                return Err(e);
            }
            put += 1;
        }
        Ok(put)
    }
}

/// When a backup file was last written, by the clock of this computer.
pub fn written_at(path: &Path) -> Option<chrono::NaiveDateTime> {
    let at = fs::metadata(path).and_then(|m| m.modified()).ok()?;
    Some(DateTime::<Local>::from(at).naive_local())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Task;
    use crate::core::store::Store;

    /// Quick to try out: tests only.
    const LIGHT: u8 = 2;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    struct Place {
        _dir: tempfile::TempDir,
        folder: PathBuf,
        store: Store,
    }

    fn place() -> Place {
        let dir = tempfile::tempdir().unwrap();
        Place {
            folder: dir.path().join("backups"),
            store: Store::new(dir.path().join("home")),
            _dir: dir,
        }
    }

    impl Place {
        fn job(&self, d: u32, password: Option<&str>, title: &str) -> Job {
            let mut data = AppData::default();
            data.tasks.push(Task::new(title));
            data.settings.theme = "dark".into();
            data.settings.cloud.webdav_password = "hush".into();
            Job {
                folder: self.folder.clone(),
                device: "Ann's PC".into(),
                password: password.map(String::from),
                keep: 3,
                day: day(d),
                data,
                attachments: self.store.attachments_dir(),
                last: None,
            }
        }
        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(&self.folder)
                .unwrap()
                .flatten()
                .map(|e| e.file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    #[test]
    fn comes_back_on_another_computer_with_files_and_settings() {
        let here = place();
        let stored = here.store.attach_bytes("photo.jpg", b"not really a photo").unwrap();
        for password in [None, Some("correct horse")] {
            let made = write_with(here.job(30, password, "Buy bulbs"), LIGHT).unwrap().unwrap();
            let bytes = fs::read(&made.path).unwrap();
            let shows = |what: &[u8]| bytes.windows(what.len()).any(|w| w == what);
            assert!(!shows(b"hush"));
            assert_eq!(shows(b"not really a photo"), password.is_none());

            if password.is_some() {
                let e = open(&made.path, None).err().unwrap();
                assert_eq!(e, OpenError::NeedsPassword);
                let e = open(&made.path, Some("wrong horse")).err().unwrap();
                assert_eq!(e, OpenError::WrongPassword);
            }
            let mut opened = open(&made.path, password).unwrap();
            assert_eq!(opened.data.tasks[0].title, "Buy bulbs");
            assert_eq!(opened.data.settings.theme, "dark");
            assert_eq!(opened.data.settings.cloud.webdav_password, "");
            let there = place();
            assert_eq!(opened.put_files(&there.store).unwrap(), 1);
            assert_eq!(there.store.read_attachment(&stored).unwrap(), b"not really a photo");
            assert_eq!(opened.put_files(&there.store).unwrap(), 0, "it is there now");
        }
    }

    #[test]
    fn keeps_one_for_each_of_the_last_days() {
        let here = place();
        fs::create_dir_all(&here.folder).unwrap();
        fs::write(here.folder.join(BEFORE), "{}").unwrap();
        fs::write(here.folder.join("dolisty-backup_other-pc_2026-12-01.zip"), "x").unwrap();
        fs::write(here.folder.join("holiday.zip"), "x").unwrap();
        for d in 20..=24 {
            write_with(here.job(d, None, "a"), LIGHT).unwrap();
            write_with(here.job(d, None, "b"), LIGHT).unwrap();
        }
        // A password from now on: the open file of the same day goes.
        write_with(here.job(24, Some("correct horse"), "b"), LIGHT).unwrap();
        assert_eq!(
            here.names(),
            [
                "dolisty-backup_ann-s-pc_2026-12-22.zip",
                "dolisty-backup_ann-s-pc_2026-12-23.zip",
                "dolisty-backup_ann-s-pc_2026-12-24.zip.age",
                "dolisty-backup_other-pc_2026-12-01.zip",
                "holiday.zip",
            ]
        );
        let found = list(&here.folder);
        assert_eq!(found.len(), 4);
        assert_eq!((found[0].day, found[0].encrypted), (day(24), true));
        let last = open(&found[1].path, None).unwrap();
        assert_eq!(last.data.tasks[0].title, "b");
    }

    #[test]
    fn nothing_new_writes_nothing() {
        let here = place();
        let data = here.job(24, None, "a").data;
        let job = |d: u32, last| Job {
            data: data.clone(),
            last,
            ..here.job(d, None, "a")
        };
        let made = write_with(job(24, None), LIGHT).unwrap().unwrap();
        assert_eq!(write_with(job(24, Some(made.mark)), LIGHT).unwrap(), None);
        assert!(write_with(job(25, Some(made.mark)), LIGHT).unwrap().is_some());
        // The file was deleted: it comes back.
        fs::remove_file(&made.path).unwrap();
        assert!(write_with(job(24, Some(made.mark)), LIGHT).unwrap().is_some());
    }

    #[test]
    fn a_failure_leaves_the_old_ones() {
        let here = place();
        write_with(here.job(24, None, "a"), LIGHT).unwrap();
        let before = here.names();
        // An attached file that cannot be packed: a link to nowhere is
        // left out, a folder in the backup's place stops it.
        fs::create_dir(here.folder.join("dolisty-backup_ann-s-pc_2026-12-25.zip")).unwrap();
        assert!(write_with(here.job(25, None, "a"), LIGHT).is_err());
        assert!(here.names().contains(&before[0]));
        assert!(!here.names().iter().any(|n| n.ends_with(".tmp")));
    }

    #[test]
    fn names_from_a_made_up_file_stay_in_the_folder() {
        let mut out = ZipWriter::new(io::Cursor::new(Vec::new()));
        let plain = SimpleFileOptions::default();
        for (name, text) in [
            (DATA, "{}"),
            ("attachments/../../evil.txt", "x"),
            ("attachments/..\\evil.txt", "x"),
            ("attachments/12345678-fine.txt", "x"),
        ] {
            out.start_file(name, plain).unwrap();
            out.write_all(text.as_bytes()).unwrap();
        }
        let mut opened = open_from(out.finish().unwrap(), None).unwrap();
        assert_eq!(opened.files, ["12345678-fine.txt"]);
        let there = place();
        opened.put_files(&there.store).unwrap();
        assert!(!there.store.dir.parent().unwrap().join("evil.txt").exists());
    }
}
