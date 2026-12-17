//! Tasks from other apps (see `core::capture`): pages sent with the "Save
//! to Dolisty" bookmarklet, emails and files dropped on the window.

use super::app::App;
use crate::core::capture::{self, Capture};
use crate::core::ops::AddContext;
use crate::i18n::{t, tf, tn};
use eframe::egui;

impl App {
    /// Add a captured task to the Inbox and open it.
    pub fn capture(&mut self, c: Capture) -> Option<String> {
        let now = self.now();
        let mut id = None;
        self.change(t("Save to Dolisty"), |d| {
            id = c.add(d, &AddContext::default(), now)
        });
        let id = id?;
        self.open_detail(&id);
        self.toast(t("Saved to the Inbox."));
        Some(id)
    }

    /// A `dolisty:add?…` link, or the web app's `?add&…` address.
    pub fn capture_link(&mut self, link: &str) -> bool {
        match Capture::from_link(link) {
            Some(c) => self.capture(c).is_some(),
            None => false,
        }
    }

    /// What macOS handed over: `dolisty:` links, files opened with
    /// Dolisty (emails from Finder or the Dock icon), and text from the
    /// Services menu of other apps.
    #[cfg(target_os = "macos")]
    pub fn take_opened(&mut self, opened: Vec<crate::mac::Opened>) {
        use crate::mac::Opened;
        let mut files = Vec::new();
        for item in opened {
            match item {
                Opened::Link(link) => {
                    if !self.capture_link(&link) {
                        self.toast(tf!("Dolisty cannot open {link}.", link = link));
                    }
                }
                Opened::Text { text, url } => {
                    if let Some(c) = Capture::from_parts(None, Some(&text), url.as_deref()) {
                        self.capture(c);
                    }
                }
                Opened::File(path) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match std::fs::read(&path) {
                        Ok(bytes) => files.push((name, bytes)),
                        Err(e) => self.toast(tf!(
                            "Dolisty could not read {name}: {error}",
                            name = name,
                            error = e
                        )),
                    }
                }
            }
        }
        if !files.is_empty() {
            self.take_dropped(files);
        }
    }

    /// Files dropped on the window, by name: emails become tasks, exports
    /// and lists are imported.
    pub fn take_dropped(&mut self, files: Vec<(String, Vec<u8>)>) {
        let mut emails = 0;
        for (name, bytes) in files {
            let lower = name.to_lowercase();
            if capture::is_email_file(&name) {
                match Capture::from_email(&bytes) {
                    Some(c) => {
                        if self.capture(c).is_some() {
                            emails += 1;
                        }
                    }
                    None => {
                        self.toast(tf!("{name} is not an email Dolisty can read.", name = name))
                    }
                }
            } else if [".json", ".csv", ".ics", ".txt", ".md"]
                .iter()
                .any(|ext| lower.ends_with(ext))
            {
                self.import_file(&name, &bytes);
            } else {
                self.toast(tf!(
                    "Dolisty cannot read {name}. Drop an email (.eml), a backup, an export or a text list.",
                    name = name
                ));
            }
        }
        if emails > 1 {
            self.toast(tn!(
                "Saved {n} email to the Inbox.",
                "Saved {n} emails to the Inbox.",
                emails
            ));
        }
    }
}

/// Read the files dropped on the window this frame. In the browser files
/// are read in the background and come in on a later frame.
pub(crate) fn dropped_files(ctx: &egui::Context) -> Vec<(String, Vec<u8>)> {
    let dropped = ctx.input(|i| i.raw.dropped_files.clone());
    let name = |f: &egui::DroppedFileHandle| {
        f.path()
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        dropped
            .iter()
            .filter_map(|f| f.bytes().ok().map(|b| (name(f), b)))
            .collect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        thread_local! {
            static READ: std::cell::RefCell<Vec<(String, Vec<u8>)>> = Default::default();
        }
        for f in dropped {
            let ctx = ctx.clone();
            let n = name(&f);
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(bytes) = f.bytes_async().await {
                    READ.with(|r| r.borrow_mut().push((n, bytes)));
                    ctx.request_repaint();
                }
            });
        }
        READ.with(|r| std::mem::take(&mut *r.borrow_mut()))
    }
}

/// Where the browser extension is, and how to add it.
const EXTENSION_PAGE: &str = "https://github.com/iairu/dolisty/tree/master/Extension#readme";

impl App {
    /// Settings: how to send pages, emails and text from other apps.
    pub(crate) fn settings_capture(&mut self, ui: &mut egui::Ui) {
        let p = self.pal;
        super::pages::heading(ui, t("Save from other apps"));
        let muted = |ui: &mut egui::Ui, text: String| {
            super::widgets::link_label(
                ui,
                egui::RichText::new(text)
                    .font(super::theme::body(12.0))
                    .color(p.muted),
            );
        };
        self.bookmark_button(ui);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(t("Get the Send to Dolisty browser extension"))
                .on_hover_text(t("For Chrome, Edge, Brave and Firefox: a toolbar button, a right-click menu for pages, links and selected text, and Alt+Shift+S."))
                .clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(EXTENSION_PAGE));
            }
        });
        muted(
            ui,
            t("Drop emails saved as .eml files on this window to add them as tasks: drag them out of Thunderbird or Apple Mail, or use Download message in Gmail or Outlook on the web.")
                .to_string(),
        );
        if cfg!(target_os = "macos") {
            muted(
                ui,
                t("On a Mac you can also open an .eml file with Dolisty, drop it on Dolisty in the Dock, or select text in any app and choose Save to Dolisty from that app's Services menu.")
                    .to_string(),
            );
        }
        self.settings_mail(ui);
        if !crate::WEB {
            muted(
                ui,
                t("Scripts and other apps can open dolisty:add?text=… links; the text is read like quick add.")
                    .to_string(),
            );
        }
    }

    fn bookmark_button(&mut self, ui: &mut egui::Ui) {
        let p = self.pal;
        #[cfg(target_arch = "wasm32")]
        let mark = capture::bookmarklet(Some(&crate::web::page_address()));
        #[cfg(not(target_arch = "wasm32"))]
        let mark = capture::bookmarklet(None);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(t("Copy the “Save to Dolisty” bookmark"))
                .on_hover_text(t("Saves the page you are reading, with its link and any text you selected, as a task in the Inbox."))
                .clicked()
            {
                ui.ctx().copy_text(mark.clone());
                self.toast(t("Copied. Add a bookmark in your browser and paste this as its address."));
            }
        });
        ui.label(
            egui::RichText::new(t("Make a new bookmark in your browser, name it Save to Dolisty, and paste the copied text as its address. Clicking it saves the page you are reading as a task."))
                .font(super::theme::body(12.0))
                .color(p.muted),
        );
    }
}
