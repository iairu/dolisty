//! Previews of attached files: pictures and text files show inside the
//! task, and open larger on a click.

use super::app::App;
use super::tasks::file_label;
use super::theme;
use super::widgets;
use crate::core::files::Transfer;
use crate::i18n::{t, tf};
use eframe::egui::{self, vec2, CornerRadius, Id, Sense, TextureHandle, Ui};
use std::collections::HashMap;
use std::path::Path;

/// Largest side of a picture kept in memory, in pixels.
const MAX_SIDE: u32 = 1600;
/// Text previews read at most this much of a file.
const MAX_TEXT: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Image,
    Text,
    Other,
}

/// What kind of preview a file gets, from its name.
pub fn kind(name: &str) -> Kind {
    let ext = Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" => Kind::Image,
        "txt" | "md" | "markdown" | "csv" | "tsv" | "json" | "log" | "xml" | "yaml" | "yml"
        | "toml" | "ini" | "html" | "css" | "js" | "ts" | "rs" | "py" | "sh" | "c" | "h"
        | "cpp" | "java" | "svg" => Kind::Text,
        _ => Kind::Other,
    }
}

/// Pictures and texts read so far, by stored file name (`None`: unreadable).
#[derive(Default)]
pub struct Cache {
    images: HashMap<String, Option<TextureHandle>>,
    texts: HashMap<String, Option<String>>,
}

/// A picture's pixels, made smaller when it is large. `None` for a damaged
/// file or one that is not a picture.
pub fn decode_image(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut image = image::load_from_memory(bytes).ok()?;
    if image.width() > MAX_SIDE || image.height() > MAX_SIDE {
        image = image.thumbnail(MAX_SIDE, MAX_SIDE);
    }
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        rgba.as_raw(),
    ))
}

fn load_image(ctx: &egui::Context, bytes: &[u8], name: &str) -> Option<TextureHandle> {
    let pixels = decode_image(bytes)?;
    Some(ctx.load_texture(
        format!("attachment-{name}"),
        pixels,
        egui::TextureOptions::LINEAR,
    ))
}

/// The start of a text file. `None` when it is not text after all.
pub fn load_text(bytes: &[u8]) -> Option<String> {
    let cut = &bytes[..bytes.len().min(MAX_TEXT)];
    let text = String::from_utf8_lossy(cut).into_owned();
    // Mostly unreadable bytes: not a text file after all.
    let bad = text
        .chars()
        .filter(|c| *c == '\u{FFFD}' || (c.is_control() && !c.is_whitespace()))
        .count();
    (bad * 20 < text.len().max(1)).then_some(text)
}

/// Copy a file over whatever is at `path`. Saving a file onto itself
/// leaves it alone (a plain copy would empty it).
#[cfg(not(target_arch = "wasm32"))]
fn save_copy(source: &Path, path: &Path) -> std::io::Result<()> {
    let same = std::fs::canonicalize(path)
        .is_ok_and(|p| std::fs::canonicalize(source).is_ok_and(|s| s == p));
    if same {
        return Ok(());
    }
    std::fs::copy(source, path).map(|_| ())
}

impl App {
    fn preview_image(&mut self, ctx: &egui::Context, stored: &str) -> Option<TextureHandle> {
        if let Some(known) = self.previews.images.get(stored) {
            return known.clone();
        }
        let store = self.store.as_ref()?;
        let bytes = store.read_attachment(stored);
        if bytes.is_none() && store.on_its_way(stored) {
            return None;
        }
        let image = bytes.and_then(|b| load_image(ctx, &b, stored));
        self.previews.images.insert(stored.into(), image.clone());
        image
    }

    fn preview_text(&mut self, stored: &str) -> Option<String> {
        if let Some(known) = self.previews.texts.get(stored) {
            return known.clone();
        }
        let store = self.store.as_ref()?;
        let bytes = store.read_attachment(stored);
        if bytes.is_none() && store.on_its_way(stored) {
            return None;
        }
        let text = bytes.and_then(|b| load_text(&b));
        self.previews.texts.insert(stored.into(), text.clone());
        text
    }

    /// Put a file that was just attached on its task. With cloud sync on,
    /// its progress bar shows at once.
    pub(crate) fn attached(&mut self, task: &str, stored: String) {
        if let (Some(files), true) = (&self.files, self.cloud.is_some()) {
            let total = files.size(&stored).unwrap_or(0);
            files.set(&stored, Transfer::Sending { done: 0, total });
        }
        self.edit_task(task, "attachments", |t| t.attachments.push(stored));
    }

    /// Once per frame: show files that came in from another device.
    pub(crate) fn attached_tick(&mut self, ctx: &egui::Context) {
        let Some(files) = self.files.clone() else {
            return;
        };
        for name in files.take_arrived() {
            self.forget_preview(&name);
        }
        #[cfg(target_arch = "wasm32")]
        for (name, bytes) in files.take_ready() {
            if let Err(e) =
                crate::web::download(file_label(&name), &bytes, "application/octet-stream")
            {
                self.toast(e);
            }
        }
        if files.moving() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }

    /// Whether the file is on this device. If not, ask for it and say so.
    fn file_is_here(&mut self, stored: &str) -> bool {
        let Some(files) = &self.files else {
            return false;
        };
        if files.has(stored) {
            return true;
        }
        let why = files.explain_missing(stored, self.cloud.is_some(), self.sync.is_some());
        // The browser's Download button fetches the file; its bar shows.
        if !crate::WEB || self.cloud.is_none() {
            self.toast(why);
        }
        false
    }

    /// Open an attached file in its own app; in the browser, download it.
    pub(crate) fn open_attachment(&mut self, stored: &str) {
        if !self.file_is_here(stored) {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        crate::web::kept::download_file(stored, file_label(stored));
        #[cfg(not(target_arch = "wasm32"))]
        let Some(store) = &self.store else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        if open::that(store.attachment_path(stored)).is_err() {
            // The system's own words are a page of script on Windows.
            self.toast(tf!(
                "No app could open {name}. Save it with Save as… and open it from there.",
                name = file_label(stored)
            ));
        }
    }

    /// Save a copy of an attached file where the person picks.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn save_attachment(&mut self, stored: &str) {
        if !self.file_is_here(stored) {
            return;
        }
        let Some(source) = self.store.as_ref().map(|s| s.attachment_path(stored)) else {
            return;
        };
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some(path) = crate::freeze::file_dialog()
            .set_file_name(file_label(&name))
            .save_file()
        else {
            return;
        };
        match save_copy(&source, &path) {
            Ok(()) => self.toast(tf!("Saved to {path}.", path = path.display())),
            Err(e) => self.toast(tf!(
                "Could not write {path}: {error}",
                path = path.display(),
                error = e
            )),
        }
    }

    /// Under a file: how far it is on its way, or why it is not here.
    pub(crate) fn attachment_progress(&self, ui: &mut Ui, stored: &str) {
        let Some(files) = &self.files else {
            return;
        };
        let p = self.pal;
        let Some(text) = files.label(stored) else {
            return;
        };
        let transfer = files.transfer(stored);
        if let Some(fraction) = transfer.as_ref().and_then(Transfer::fraction) {
            ui.add(
                egui::ProgressBar::new(fraction)
                    .desired_height(5.0)
                    .corner_radius(CornerRadius::same(3))
                    .fill(p.accent),
            );
        }
        ui.label(
            egui::RichText::new(text)
                .font(theme::body(12.0))
                .color(p.muted),
        );
    }

    /// Forget a file's preview, after it was removed.
    pub(crate) fn forget_preview(&mut self, stored: &str) {
        self.previews.images.remove(stored);
        self.previews.texts.remove(stored);
    }

    /// The small preview under a file in the task: a picture or the first
    /// lines of a text. A click opens it larger.
    pub(crate) fn attachment_preview(&mut self, ui: &mut Ui, stored: &str) {
        let p = self.pal;
        let label = file_label(stored).to_string();
        let response = match kind(stored) {
            Kind::Image => {
                let Some(texture) = self.preview_image(ui.ctx(), stored) else {
                    return;
                };
                let size = texture.resolution_vec2();
                let scale = (ui.available_width() / size.x).min(140.0 / size.y).min(1.0);
                ui.add(
                    egui::Image::new(&texture)
                        .fit_to_exact_size(size * scale)
                        .corner_radius(CornerRadius::same(6))
                        .sense(Sense::click()),
                )
            }
            Kind::Text => {
                let Some(text) = self.preview_text(stored) else {
                    return;
                };
                let head: String = text.lines().take(6).collect::<Vec<_>>().join("\n");
                egui::Frame::new()
                    .fill(p.sidebar)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(head)
                                    .font(theme::mono(11.5))
                                    .color(p.muted),
                            )
                            .truncate()
                            .selectable(false),
                        );
                    })
                    .response
                    .interact(Sense::click())
            }
            Kind::Other => return,
        };
        let response = response
            .on_hover_cursor(egui::CursorIcon::ZoomIn)
            .on_hover_text(t("Click to view it larger"));
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::accesskit::Role::Button,
                true,
                tf!("Preview {name}", name = label),
            )
        });
        if response.clicked() {
            self.preview_open = Some(stored.to_string());
        }
    }

    /// The large preview of an attached file, over everything else.
    pub(crate) fn preview_modal(&mut self, ctx: &egui::Context) {
        let Some(stored) = self.preview_open.clone() else {
            return;
        };
        let p = self.pal;
        let screen = ctx.content_rect().size();
        let room = vec2(
            (screen.x - 80.0).clamp(240.0, 1100.0),
            (screen.y - 160.0).clamp(200.0, 800.0),
        );
        let label = file_label(&stored).to_string();
        let mut keep = true;
        let response = egui::Modal::new(Id::unique("attachment-preview"))
            .frame(egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(14)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&label).font(theme::semi(15.0)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::quiet_button(ui, &p, t("Close")).clicked() {
                            keep = false;
                        }
                        if ui
                            .button(if crate::WEB {
                                t("Download")
                            } else {
                                t("Open in its app")
                            })
                            .clicked()
                        {
                            self.open_attachment(&stored);
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        if ui.button(t("Save as…")).clicked() {
                            self.save_attachment(&stored);
                        }
                    });
                });
                ui.add_space(6.0);
                match kind(&stored) {
                    Kind::Image => {
                        if let Some(texture) = self.preview_image(ctx, &stored) {
                            let size = texture.resolution_vec2();
                            let scale = (room.x / size.x).min(room.y / size.y).min(1.0);
                            ui.add(
                                egui::Image::new(&texture)
                                    .fit_to_exact_size(size * scale)
                                    .alt_text(label.as_str()),
                            );
                        }
                    }
                    _ => {
                        let text = self.preview_text(&stored).unwrap_or_default();
                        ui.set_width(room.x.min(760.0));
                        egui::ScrollArea::both()
                            .max_height(room.y)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(text).font(theme::mono(12.5)),
                                    )
                                    .extend(),
                                );
                            });
                    }
                }
            });
        super::a11y::dialog(&response.response, &label);
        if !keep || response.should_close() {
            self.preview_open = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_get_the_right_preview() {
        assert_eq!(kind("ab12cd34-Photo.JPG"), Kind::Image);
        assert_eq!(kind("notes.md"), Kind::Text);
        assert_eq!(kind("budget.pdf"), Kind::Other);
        assert_eq!(kind("no-extension"), Kind::Other);
    }

    #[test]
    fn saving_a_file_copies_it_and_never_empties_it() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.txt");
        std::fs::write(&source, "kept").unwrap();
        let copy = dir.path().join("b.txt");
        save_copy(&source, &copy).unwrap();
        save_copy(&source, &source).unwrap();
        assert_eq!(std::fs::read(&copy).unwrap(), b"kept");
        assert_eq!(std::fs::read(&source).unwrap(), b"kept");
    }

    #[test]
    fn binary_files_are_not_shown_as_text() {
        let dir = tempfile::tempdir().unwrap();
        let text = dir.path().join("a.txt");
        std::fs::write(&text, "line one\nline two\n").unwrap();
        assert_eq!(
            load_text(&std::fs::read(&text).unwrap()).as_deref(),
            Some("line one\nline two\n")
        );
        let binary = dir.path().join("b.txt");
        std::fs::write(&binary, [0u8, 159, 146, 150, 1, 2, 3, 255, 254, 0]).unwrap();
        assert_eq!(load_text(&std::fs::read(&binary).unwrap()), None);
    }
}
