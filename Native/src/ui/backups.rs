//! Backups on a timer (`crate::backup`): their settings, the work on a
//! thread of its own, and the window that brings one back.

use super::app::{App, Dialog};
use super::{a11y, app::dialog_width, settings_search::Named, theme, widgets};
use crate::backup::{self, Found, Job, Made, OpenError, Opened, MIN_PASSWORD};
use crate::core::ops::day_label;
use crate::core::store::Store;
use crate::core::sync::SharedSettings;
use crate::i18n::{t, tf, tn};
use eframe::egui::{self, Id, Key, Ui};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Duration;

type Written = Result<Option<Made>, String>;

/// What App knows of its backups.
#[derive(Default)]
pub(crate) struct Backups {
    running: Option<Receiver<Written>>,
    /// "Back up now" was pressed: say how it went.
    asked: bool,
    last: Option<u64>,
    /// Why the last one failed. Said once, and shown in Settings.
    trouble: Option<String>,
    /// The new password being typed, twice.
    typed: Option<[String; 2]>,
    restore: Restore,
}

/// The restore window.
#[derive(Default)]
struct Restore {
    list: Vec<Found>,
    picked: Option<PathBuf>,
    password: String,
    /// The backup is encrypted, and the password in Settings is not its.
    ask: bool,
    focus: bool,
    settings: bool,
    trouble: Option<String>,
    opening: Option<Receiver<Result<Opened, OpenError>>>,
    opened: Option<Opened>,
    /// The attached files are being put back, then the tasks.
    putting: Option<Receiver<(Opened, Result<usize, String>)>>,
}

impl Restore {
    fn busy(&self) -> bool {
        self.opening.is_some() || self.putting.is_some()
    }
}

/// Run something on a thread of its own. [`answer`] has what came of it.
fn work<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx
}

/// What came of it; `None` while it still runs.
fn answer<T>(rx: &Receiver<T>) -> Option<Result<T, String>> {
    match rx.try_recv() {
        Ok(got) => Some(Ok(got)),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(Err("the work stopped".into())),
    }
}

fn size(bytes: u64) -> String {
    match bytes {
        0..1_000_000 => format!("{} KB", bytes.div_ceil(1000)),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    }
}

impl App {
    /// A backup as the settings want it, or why there cannot be one now.
    fn backup_job(&self) -> Result<Job, String> {
        let auto = &self.data.settings.auto_export;
        if auto.encrypt && auto.password.is_empty() {
            return Err(t("The backups should be encrypted, but there is no password. Set one in Settings, Auto export.").into());
        }
        let sync = &self.data.settings.sync;
        // Many computers have the same name.
        let id: String = sync.device_id.chars().filter(|c| c.is_alphanumeric()).take(4).collect();
        Ok(Job {
            folder: PathBuf::from(&auto.folder),
            device: format!("{} {id}", sync.device_name),
            password: auto.encrypt.then(|| auto.password.clone()),
            keep: auto.keep as usize,
            day: self.today(),
            data: self.data.clone(),
            attachments: self
                .store
                .as_ref()
                .map(|s| s.attachments_dir())
                .unwrap_or_default(),
            last: self.backups.last,
        })
    }

    /// Whether there is something true to back up, and a place for it.
    fn can_back_up(&self) -> bool {
        // With the sign-ins shut the backup's password is not known yet.
        !self.unread
            && self.store.is_some()
            && !self.data.settings.auto_export.folder.is_empty()
            && !self.sign_ins_shut()
    }

    /// Start writing a backup, unless one is being written.
    pub fn auto_export(&mut self) {
        if self.backups.running.is_some() || !self.can_back_up() {
            return;
        }
        match self.backup_job() {
            Ok(job) => self.backups.running = Some(work(move || backup::write(job))),
            Err(e) => self.backup_done(Err(e)),
        }
    }

    /// Whether the timer may start one.
    pub(crate) fn backup_due(&self) -> bool {
        self.data.settings.auto_export.enabled && self.can_back_up()
    }

    /// See whether the one being written is done.
    pub(crate) fn backup_tick(&mut self, ctx: &egui::Context) {
        let Some(running) = &self.backups.running else {
            return;
        };
        match answer(running) {
            Some(got) => {
                self.backups.running = None;
                self.backup_done(got.unwrap_or_else(Err));
            }
            None => ctx.request_repaint_after(Duration::from_millis(300)),
        }
    }

    fn backup_done(&mut self, got: Written) {
        let asked = std::mem::take(&mut self.backups.asked);
        match got {
            Ok(made) => {
                self.backups.trouble = None;
                if let Some(made) = made {
                    self.backups.last = Some(made.mark);
                }
                if asked {
                    self.toast(t("The backup is written and checked."));
                }
            }
            Err(e) => {
                let text = tf!(
                    "Auto export to {path} failed: {error}",
                    path = self.data.settings.auto_export.folder,
                    error = e
                );
                // A drive that is away all day is not news every time.
                if asked || self.backups.trouble.as_ref() != Some(&text) {
                    self.toast(text.clone());
                }
                self.backups.trouble = Some(text);
            }
        }
    }

    /// The last one as Dolisty closes. Waits for it.
    pub(crate) fn backup_on_exit(&mut self) {
        if let Some(running) = self.backups.running.take() {
            if let Ok(got) = running.recv() {
                self.backup_done(got);
            }
        }
        if self.data.settings.auto_export.on_exit && self.backup_due() {
            let done = self.backup_job().and_then(backup::write);
            self.backup_done(done);
        }
    }

    /// Settings: "Auto export".
    pub(crate) fn settings_backups(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let muted = |ui: &mut Ui, text: &str| {
            ui.label(
                egui::RichText::new(text)
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
        };
        super::pages::heading(ui, t("Auto export"));
        let auto = &mut self.data.settings.auto_export;
        ui.checkbox(&mut auto.enabled, t("Write a backup file on a timer"))
            .named("Write a backup file on a timer");
        if !auto.enabled {
            if ui.button(t("Restore a backup…")).named("Restore a backup…").clicked() {
                self.open_restore(None);
            }
            return;
        }
        ui.horizontal(|ui| {
            ui.label(t("Every"));
            ui.add(
                egui::DragValue::new(&mut auto.interval_minutes)
                    .range(1..=1440)
                    .suffix(t(" min")),
            );
            ui.checkbox(&mut auto.on_exit, t("and when Dolisty closes"));
        });
        ui.horizontal(|ui| {
            ui.label(t("Days to keep"));
            ui.add(egui::DragValue::new(&mut auto.keep).range(1..=365));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(if auto.folder.is_empty() {
                t("No folder chosen")
            } else {
                &auto.folder
            });
            if ui.button(t("Choose folder…")).clicked() {
                if let Some(folder) = crate::freeze::file_dialog().pick_folder() {
                    auto.folder = folder.display().to_string();
                }
            }
        });
        if auto.folder.is_empty() {
            muted(ui, t("Choose a folder to start."));
        }
        ui.checkbox(&mut auto.encrypt, t("Encrypt the backups with a password"));
        if auto.encrypt {
            let has = !auto.password.is_empty();
            if has && self.backups.typed.is_none() {
                if ui.button(t("Change the backup password…")).clicked() {
                    self.backups.typed = Some(Default::default());
                }
            } else {
                let typed = self.backups.typed.get_or_insert_default();
                for (value, name) in typed
                    .iter_mut()
                    .zip([t("Backup password"), t("The same password again")])
                {
                    let edit = ui.add(
                        egui::TextEdit::singleline(value)
                            .password(true)
                            .hint_text(name)
                            .desired_width(260.0),
                    );
                    a11y::field(&edit, name);
                }
                let long = typed[0].chars().count() >= MIN_PASSWORD;
                let same = typed[0] == typed[1];
                if !typed[0].is_empty() && !long {
                    muted(ui, &tn!("At least {n} character.", "At least {n} characters.", MIN_PASSWORD as i64));
                } else if !typed[1].is_empty() && !same {
                    muted(ui, t("The two are not the same."));
                }
                let mut set = false;
                let mut cancel = false;
                ui.horizontal(|ui| {
                    set = ui
                        .add_enabled(long && same, egui::Button::new(t("Set the password")))
                        .clicked();
                    cancel = has && ui.button(t("Cancel")).clicked();
                });
                if set {
                    auto.password = std::mem::take(&mut typed[0]);
                }
                if set || cancel {
                    self.backups.typed = None;
                }
            }
            muted(ui, t("Keep the password in a safe place too: without it nobody can open the backups, and Dolisty asks for it on a new computer. The files are in the age format, so the age program opens them as well."));
        } else {
            self.backups.typed = None;
        }
        muted(ui, t("Each day with changes has one file with your tasks, projects, settings and attached files. Dolisty reads a new one back before older ones go. Sign-ins are not in it."));
        let ready = self.can_back_up();
        let busy = self.backups.running.is_some();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(ready && !busy, egui::Button::new(t("Back up now")))
                .clicked()
            {
                self.back_up_now();
            }
            if ui.button(t("Restore a backup…")).named("Restore a backup…").clicked() {
                self.open_restore(None);
            }
            if busy {
                ui.spinner();
            }
        });
        if let Some(trouble) = &self.backups.trouble {
            ui.label(egui::RichText::new(trouble).color(p.accent_text));
        }
    }

    pub fn back_up_now(&mut self) {
        self.backups.asked = true;
        self.auto_export();
    }

    /// The restore window, with a backup already picked or without.
    pub fn open_restore(&mut self, file: Option<PathBuf>) {
        if self.unread {
            return;
        }
        let folder = &self.data.settings.auto_export.folder;
        self.backups.restore = Restore {
            list: if folder.is_empty() {
                Vec::new()
            } else {
                backup::list(std::path::Path::new(folder))
            },
            // Nothing here yet: a new computer.
            settings: self.data.tasks.is_empty(),
            ..Default::default()
        };
        self.dialog = Dialog::Restore;
        if let Some(file) = file {
            self.pick_backup(file, None);
        }
    }

    /// Open a backup, with the password in Settings when none is given.
    fn pick_backup(&mut self, path: PathBuf, password: Option<String>) {
        let known = &self.data.settings.auto_export.password;
        let password = password.or_else(|| (!known.is_empty()).then(|| known.clone()));
        let r = &mut self.backups.restore;
        r.opened = None;
        r.trouble = None;
        if r.picked.as_ref() != Some(&path) {
            r.ask = false;
            r.password.clear();
        }
        r.picked = Some(path.clone());
        r.opening = Some(work(move || backup::open(&path, password.as_deref())));
    }

    fn restore_tick(&mut self, ctx: &egui::Context) {
        let r = &mut self.backups.restore;
        if let Some(got) = r.opening.as_ref().and_then(answer) {
            r.opening = None;
            match got.unwrap_or_else(|e| Err(OpenError::Broken(e))) {
                Ok(opened) => {
                    r.opened = Some(opened);
                    r.ask = false;
                }
                Err(OpenError::Broken(e)) => {
                    r.trouble = Some(tf!("This backup cannot be read: {error}", error = e))
                }
                Err(e) => {
                    // The one in Settings was tried first: no mistake yet.
                    if r.ask && e == OpenError::WrongPassword {
                        r.trouble = Some(t("This is not the password of this backup.").into());
                        r.password.clear();
                    }
                    r.ask = true;
                    r.focus = true;
                }
            }
        }
        if let Some(got) = r.putting.as_ref().and_then(answer) {
            r.putting = None;
            match got {
                Ok((opened, Ok(_))) => self.bring_back(opened),
                Ok((opened, Err(e))) => {
                    r.opened = Some(opened);
                    r.trouble = Some(tf!("The attached files could not be put back: {error}", error = e));
                }
                Err(e) => r.trouble = Some(e),
            }
        }
        if self.backups.restore.busy() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    /// The files are there: now the tasks, and the settings if wanted.
    fn bring_back(&mut self, opened: Opened) {
        let mut data = opened.data;
        if self.backups.restore.settings {
            data.settings.updated_at.get_or_insert_with(chrono::Utc::now);
            if let Some(shared) = SharedSettings::of(&data.settings) {
                self.data.settings = shared.apply(&self.data.settings);
                self.settings_changed();
            }
        }
        self.go_back_to(data);
        self.backups.restore = Restore::default();
        if matches!(self.dialog, Dialog::Restore) {
            self.dialog = Dialog::None;
        }
        self.toast(t("The backup is restored. Undo brings the tasks from before back."));
    }

    pub(crate) fn restore_dialog(&mut self, ctx: &egui::Context) {
        self.restore_tick(ctx);
        if !matches!(self.dialog, Dialog::Restore) {
            return;
        }
        let p = self.pal;
        let today = self.today();
        let r = &mut self.backups.restore;
        let busy = r.busy();
        let mut close = false;
        let mut pick: Option<(PathBuf, Option<String>)> = None;
        let mut start = false;
        let response = egui::Modal::new(Id::unique("restore")).show(ctx, |ui| {
            ui.set_width(dialog_width(460.0, ctx));
            let muted = |text: String| {
                egui::RichText::new(text)
                    .font(theme::body(12.0))
                    .color(p.muted)
            };
            ui.label(egui::RichText::new(t("Restore a backup")).font(theme::display(18.0)));
            if r.list.is_empty() {
                ui.label(muted(t("There is no backup in the folder of auto export. Choose the file of one.").into()));
            }
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 330.0).clamp(90.0, 240.0))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for found in &r.list {
                        let mut text = format!("{}  ·  {}", day_label(found.day, today), size(found.size));
                        if found.encrypted {
                            text = format!("{text}  ·  {}", t("encrypted"));
                        }
                        let on = r.picked.as_ref() == Some(&found.path);
                        let row = ui
                            .add_enabled(!busy, egui::Button::selectable(on, format!("{text}\n{}", found.device)));
                        if row.clicked() {
                            pick = Some((found.path.clone(), None));
                        }
                    }
                });
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!busy, egui::Button::new(t("Choose a file…"))).clicked() {
                    let file = crate::freeze::file_dialog()
                        .add_filter(t("Dolisty backup"), &["zip", "age"])
                        .pick_file();
                    pick = file.map(|f| (f, None));
                }
                let other = r.picked.as_ref().filter(|f| !r.list.iter().any(|l| l.path == **f));
                if let Some(name) = other.and_then(|f| f.file_name()) {
                    ui.label(name.to_string_lossy());
                }
            });
            if r.ask {
                ui.horizontal(|ui| {
                    let edit = ui.add_enabled(
                        !busy,
                        egui::TextEdit::singleline(&mut r.password)
                            .password(true)
                            .hint_text(t("Backup password"))
                            .desired_width(240.0)
                            .id(Id::unique("restore-password")),
                    );
                    a11y::field(&edit, t("Backup password"));
                    if r.focus && !busy {
                        edit.request_focus();
                        r.focus = false;
                    }
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    let go = ui.add_enabled(!busy && !r.password.is_empty(), egui::Button::new(t("Open")));
                    if (enter || go.clicked()) && !r.password.is_empty() {
                        if let Some(path) = &r.picked {
                            pick = Some((path.clone(), Some(r.password.clone())));
                        }
                    }
                });
            }
            if let Some(trouble) = &r.trouble {
                a11y::live(&ui.label(egui::RichText::new(trouble).color(p.accent_text)));
            }
            if let Some(opened) = &r.opened {
                ui.add_space(6.0);
                let written = r.picked.as_deref().and_then(backup::written_at);
                let mut has = vec![
                    tn!("{n} task", "{n} tasks", opened.data.tasks.len() as i64),
                    tn!("{n} project", "{n} projects", opened.data.projects.len() as i64),
                    tn!("{n} attached file", "{n} attached files", opened.files.len() as i64),
                ];
                has.extend(written.map(|w| w.format("%Y-%m-%d %H:%M").to_string()));
                a11y::live(&ui.label(has.join("  ·  ")));
                ui.checkbox(&mut r.settings, t("Bring the settings back too"));
                ui.label(muted(t("This replaces all tasks and projects, on synced devices too. Undo brings them back. Sign in to your accounts again on a new computer.").into()));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let ready = r.opened.is_some() && !busy;
                start = ui
                    .add_enabled_ui(ready, |ui| widgets::primary_button(ui, &p, t("Restore")))
                    .inner
                    .clicked();
                close = ui
                    .add_enabled_ui(r.putting.is_none(), |ui| widgets::quiet_button(ui, &p, t("Cancel")))
                    .inner
                    .clicked();
                if busy {
                    ui.spinner();
                }
            });
        });
        a11y::dialog(&response.response, t("Restore a backup"));
        close |= response.should_close() && r.putting.is_none();
        if start {
            self.restore_now();
        } else if close {
            self.backups.restore = Restore::default();
            self.dialog = Dialog::None;
        } else if let Some((path, password)) = pick {
            self.pick_backup(path, password);
        }
    }

    /// Bring the opened backup back: its files on a thread, then the rest.
    fn restore_now(&mut self) {
        let store = self.store.as_ref().map(|s| Store::new(s.dir.clone()));
        let r = &mut self.backups.restore;
        let Some(mut opened) = r.opened.take() else {
            return;
        };
        r.trouble = None;
        r.putting = Some(work(move || {
            let put = match &store {
                Some(store) => opened.put_files(store).map_err(|e| e.to_string()),
                None => Ok(0),
            };
            (opened, put)
        }));
    }
}
