//! What people see of errors: a note where a part of the window stopped,
//! the strip of a safe start, and the list of reports (see `crate::crash`).

use super::app::{App, Dialog, Mode, Page};
use super::{theme, widgets};
use crate::crash::{self, Part};
#[cfg(not(target_arch = "wasm32"))]
use crate::i18n::mark;
use crate::i18n::{t, tf};
use eframe::egui::{self, RichText, Ui};
use std::collections::HashMap;
use web_time::{Duration, Instant};

/// The names of the parts, which reports hold in English.
#[cfg(not(target_arch = "wasm32"))]
const PARTS: [&str; 34] = [
    mark("Window"),
    mark("Sidebar"),
    mark("List"),
    mark("Board"),
    mark("Calendar"),
    mark("Priority matrix"),
    mark("Timeline"),
    mark("Karma & Activity"),
    mark("History Log"),
    mark("Tags"),
    mark("Settings"),
    mark("Logbook"),
    mark("Trash"),
    mark("Statistics"),
    mark("Templates"),
    mark("Habits"),
    mark("Focus"),
    mark("Integrations"),
    mark("Weekly review"),
    mark("Assistant"),
    mark("Task details"),
    mark("Preview"),
    mark("Dialog"),
    mark("Action"),
    mark("Sync"),
    mark("Calendars"),
    mark("Sharing"),
    mark("Files"),
    mark("Webhooks"),
    mark("Email"),
    mark("Reminders"),
    mark("Saving"),
    mark("Auto export"),
    mark("Graphics driver"),
];

/// A part's name from a report, in the interface language.
#[cfg(not(target_arch = "wasm32"))]
fn part_name(part: &str) -> String {
    match PARTS.iter().find(|p| **p == part) {
        Some(part) => t(part).into(),
        None => part.into(),
    }
}

/// Parts that had an error in this run.
#[derive(Default)]
pub struct Stopped {
    /// Parts of the window, until "Try again".
    parts: Vec<Part>,
    /// The page that stopped: another project or view is worth a try.
    page: String,
    /// The next page drawn has an error, to try all of this.
    breaks: bool,
    /// Background jobs: when to try them again, and how often they failed.
    jobs: HashMap<&'static str, (Instant, u32)>,
}

/// The open list of reports.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct ReportsWindow {
    /// The crash this start tells about.
    pub told: Option<crash::Report>,
    list: Vec<crash::Report>,
    shown: Option<usize>,
    copied: bool,
}

impl App {
    /// The name of the page on screen, for reports and messages.
    fn page_part(&self) -> Part {
        match self.page {
            Page::Tasks => match self.mode {
                Mode::List => &"List",
                Mode::Board => &"Board",
                Mode::Calendar => &"Calendar",
                Mode::Matrix => &"Priority matrix",
                Mode::Timeline => &"Timeline",
            },
            Page::Karma => &"Karma & Activity",
            Page::History => &"History Log",
            Page::Labels => &"Tags",
            Page::Settings => &"Settings",
            Page::Logbook => &"Logbook",
            Page::Trash => &"Trash",
            Page::Stats => &"Statistics",
            Page::Templates => &"Templates",
            Page::Habits => &"Habits",
            Page::Focus => &"Focus",
            Page::Integrations => &"Integrations",
            Page::Review => &"Weekly review",
        }
    }

    fn here(&self) -> String {
        format!("{:?} {:?} {:?}", self.page, self.mode, self.view)
    }

    /// Draw the page. An error in it leaves the rest of the window working.
    pub(crate) fn page_contained(&mut self, ui: &mut Ui) {
        let part = self.page_part();
        if self.stopped.parts.iter().any(|s| ***s == **part) && self.stopped.page != self.here() {
            self.stopped.parts.retain(|s| ***s != **part);
        }
        self.part(ui, part, |app, ui| {
            if std::mem::take(&mut app.stopped.breaks) {
                panic!("on purpose");
            }
            app.main(ui)
        });
        if !self.stopped.parts.is_empty() {
            self.stopped.page = self.here();
        }
    }

    /// Draw one part of the window. After an error the part shows a note
    /// instead, until someone asks to try it again.
    pub(crate) fn part(&mut self, ui: &mut Ui, part: Part, draw: impl FnOnce(&mut App, &mut Ui)) {
        if self.stopped.parts.iter().any(|s| ***s == **part) {
            self.stopped_note(ui, part);
            return;
        }
        if crash::contained(part, || draw(self, ui)).is_none() {
            self.stopped.parts.push(part);
            ui.ctx().request_repaint();
        }
    }

    fn stopped_note(&mut self, ui: &mut Ui, part: Part) {
        let p = self.pal;
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(tf!("{part} stopped because of an error.", part = t(part)))
                    .font(theme::semi(15.0)),
            );
            ui.label(
                RichText::new(t("The rest of Dolisty works, and a report was kept."))
                    .font(theme::body(13.0))
                    .color(p.muted),
            );
            ui.add_space(8.0);
            if widgets::primary_button(ui, &p, t("Try again")).clicked() {
                self.stopped.parts.retain(|s| ***s != **part);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if widgets::quiet_button(ui, &p, t("Problem reports…")).clicked() {
                self.open_reports(None);
            }
        });
    }

    /// Draw something over the window (a dialog, the task details). An error
    /// closes it: `close` must leave it closed.
    pub(crate) fn overlay(
        &mut self,
        ctx: &egui::Context,
        part: Part,
        draw: impl FnOnce(&mut App),
        close: impl FnOnce(&mut App),
    ) {
        if crash::contained(part, || draw(self)).is_none() {
            close(self);
            self.error_toast(part);
            ctx.request_repaint();
        }
    }

    /// Do a background job. After an error it rests for a while, longer
    /// each time, and then goes on.
    pub(crate) fn job(&mut self, part: Part, work: impl FnOnce(&mut App)) {
        if let Some((again, _)) = self.stopped.jobs.get(*part) {
            if Instant::now() < *again {
                return;
            }
        }
        if crash::contained(part, || work(self)).is_some() {
            return;
        }
        let failed = self.stopped.jobs.get(*part).map_or(0, |(_, n)| *n) + 1;
        let rest = Duration::from_secs(5 * 4u64.pow(failed.min(5) - 1));
        self.stopped
            .jobs
            .insert(part, (Instant::now() + rest, failed));
        if failed == 1 {
            self.error_toast(part);
        }
    }

    pub(crate) fn error_toast(&mut self, part: Part) {
        self.toast(tf!(
            "Something went wrong in {part}. A report was kept.",
            part = t(part)
        ));
    }

    /// Make the page fail once (`DOLISTY_CRASH=page`, tests).
    pub fn break_page(&mut self) {
        self.stopped.breaks = true;
    }

    pub(crate) fn no_dialog(&mut self) {
        self.dialog = Dialog::None;
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl App {
    /// Open the list of reports; after a crash, with what happened on top.
    pub fn open_reports(&mut self, told: Option<crash::Report>) {
        self.reports = Some(ReportsWindow {
            told,
            list: crash::list(&self.reports_dir()),
            shown: None,
            copied: false,
        });
    }

    fn reports_dir(&self) -> std::path::PathBuf {
        self.store
            .as_ref()
            .map_or_else(crash::dir, |s| s.dir.join("reports"))
    }

    pub(crate) fn reports_window(&mut self, ctx: &egui::Context) {
        let Some(mut window) = self.reports.take() else {
            return;
        };
        let p = self.pal;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("reports")).show(ctx, |ui| {
            let room = ctx.content_rect().size();
            ui.set_width((room.x - 48.0).clamp(240.0, 560.0));
            let crashed = window.told.is_some();
            ui.label(
                RichText::new(if crashed {
                    t("Dolisty closed unexpectedly")
                } else {
                    t("Problem reports")
                })
                .font(theme::display(18.0)),
            );
            if let Some(report) = &window.told {
                ui.label(cause_text(&report.cause()));
            }
            ui.label(
                RichText::new(t("Dolisty keeps a report of each error on this computer: version, system, what it was doing and where it failed, without your tasks or other text. Nothing is sent unless you report it on GitHub."))
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height((room.y - 300.0).clamp(80.0, 340.0))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if window.list.is_empty() {
                        ui.label(RichText::new(t("No reports. Nothing went wrong.")).color(p.muted));
                    }
                    for (i, report) in window.list.iter().enumerate() {
                        let open = window.shown == Some(i);
                        let name = format!("{}  ·  {}", report.when(), kind_text(report));
                        if ui.selectable_label(open, name).clicked() {
                            window.shown = if open { None } else { Some(i) };
                            window.copied = false;
                        }
                        if !open {
                            continue;
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(t("Report on GitHub…")).clicked() {
                                ui.ctx()
                                    .open_url(egui::OpenUrl::new_tab(report.issue_url()));
                            }
                            let copy = if window.copied { t("Copied") } else { t("Copy") };
                            if ui.button(copy).clicked() {
                                ui.ctx().copy_text(report.text.clone());
                                window.copied = true;
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(report.text.trim_end()).font(theme::mono(11.0)),
                            )
                            .wrap()
                            .selectable(true),
                        );
                        ui.add_space(6.0);
                    }
                });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::primary_button(ui, &p, t("Close")).clicked() {
                    close = true;
                }
                if !window.list.is_empty()
                    && widgets::quiet_button(ui, &p, t("Delete all reports")).clicked()
                {
                    for report in window.list.drain(..) {
                        let _ = std::fs::remove_file(&report.file);
                    }
                    window.shown = None;
                }
                if crashed
                    && !self.safe
                    && widgets::quiet_button(ui, &p, t("Restart safely")).clicked()
                {
                    crate::relaunch::ask(crate::relaunch::Why::AskedSafe);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
        super::a11y::dialog(&response.response, t("Problem reports"));
        if !close && !response.should_close() && self.reports.is_none() {
            self.reports = Some(window);
        }
    }

    /// Along the top during a safe start: what is left out, and the way back.
    pub(crate) fn safe_strip(&mut self, ui: &mut Ui) {
        if !self.safe {
            return;
        }
        let p = self.pal;
        egui::Panel::top("safe-start")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(t("Safe start: sync, calendars, email and webhooks are off."))
                            .font(theme::body(13.0)),
                    );
                    if ui.button(t("Start normally")).clicked() {
                        crate::relaunch::ask(crate::relaunch::Why::Asked);
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
    }

    /// Where the window is, for the Dolisty that takes over after a crash.
    pub fn place(&self) -> crate::relaunch::Place {
        use crate::core::ops::View;
        crate::relaunch::Place {
            page: format!("{:?}", self.page),
            view: match &self.view {
                // What was searched for is the person's own text.
                View::Search(_) => String::new(),
                view => view.sync_id(),
            },
            mode: self.mode.id().into(),
            task: self.detail.as_ref().map(|d| d.id.clone()),
            hidden: self.hidden,
        }
    }

    pub fn go_to(&mut self, place: &crate::relaunch::Place) {
        if let Some(page) = Page::from_name(&place.page) {
            self.page = page;
        }
        if let Some(view) = crate::core::ops::View::from_sync_id(&place.view) {
            self.view = view;
        }
        self.mode = Mode::from_id(&place.mode);
        if let Some(id) = &place.task {
            self.open_detail(id);
        }
        if place.hidden && self.reports.is_none() {
            self.hidden = true;
            self.window_cmd.push(crate::hotkey::hide_command());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn kind_text(report: &crash::Report) -> String {
    let part = report.part().map(part_name).unwrap_or_default();
    let kind = match report.kind() {
        crash::CRASH => t("Crash"),
        crash::FREEZE => t("Did not answer"),
        _ => t("Error"),
    };
    if part.is_empty() {
        kind.into()
    } else {
        format!("{kind}: {part}")
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn cause_text(cause: &crash::Cause) -> String {
    match cause {
        crash::Cause::Graphics(Some(file)) => tf!(
            "The likely cause is the graphics driver ({file}). Updating it usually helps.",
            file = file
        ),
        crash::Cause::Graphics(None) => {
            t("The likely cause is the graphics driver. Updating it usually helps.").into()
        }
        crash::Cause::Foreign(file) => tf!(
            "The likely cause is another program that works inside Dolisty's window ({file}).",
            file = file
        ),
        crash::Cause::Part(part) => tf!("It happened in: {part}", part = part_name(part)),
        crash::Cause::Unknown => t("The cause is not known.").into(),
    }
}
