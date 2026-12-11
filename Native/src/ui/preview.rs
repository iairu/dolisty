//! Previews of attached files: pictures and text files show inside the
//! task, and open larger on a click.

use super::app::App;
use super::tasks::file_label;
use super::theme;
use super::widgets;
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

fn load_image(ctx: &egui::Context, bytes: &[u8], name: &str) -> Option<TextureHandle> {
    let mut image = image::load_from_memory(bytes).ok()?;
    if image.width() > MAX_SIDE || image.height() > MAX_SIDE {
        image = image.thumbnail(MAX_SIDE, MAX_SIDE);
    }
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Some(ctx.load_texture(
        format!("attachment-{name}"),
        pixels,
        egui::TextureOptions::LINEAR,
    ))
}

fn load_text(bytes: &[u8]) -> Option<String> {
    let cut = &bytes[..bytes.len().min(MAX_TEXT)];
    let text = String::from_utf8_lossy(cut).into_owned();
    // Mostly unreadable bytes: not a text file after all.
    let bad = text
        .chars()
        .filter(|c| *c == '\u{FFFD}' || (c.is_control() && !c.is_whitespace()))
        .count();
    (bad * 20 < text.len().max(1)).then_some(text)
}

impl App {
    fn preview_image(&mut self, ctx: &egui::Context, stored: &str) -> Option<TextureHandle> {
        let store = self.store.as_ref()?;
        self.previews
            .images
            .entry(stored.to_string())
            .or_insert_with(|| load_image(ctx, &store.read_attachment(stored)?, stored))
            .clone()
    }

    fn preview_text(&mut self, stored: &str) -> Option<String> {
        let store = self.store.as_ref()?;
        self.previews
            .texts
            .entry(stored.to_string())
            .or_insert_with(|| load_text(&store.read_attachment(stored)?))
            .clone()
    }

    /// Open an attached file in its own app; in the browser, download it.
    pub(crate) fn open_attachment(&mut self, stored: &str) {
        let Some(store) = &self.store else {
            return;
        };
        #[cfg(target_arch = "wasm32")]
        {
            let label = crate::core::store::attachment_label(stored).to_string();
            match store.read_attachment(stored) {
                Some(bytes) => {
                    if let Err(e) = crate::web::download(&label, &bytes, "application/octet-stream")
                    {
                        self.toast(e);
                    }
                }
                None => self.toast(format!("{label} is no longer in this browser.")),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = store.attachment_path(stored);
            if let Err(e) = open::that(&path) {
                self.toast(format!("Could not open {}: {e}", path.display()));
            }
        }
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
                    });
                });
                ui.add_space(6.0);
                match kind(&stored) {
                    Kind::Image => {
                        if let Some(texture) = self.preview_image(ctx, &stored) {
                            let size = texture.resolution_vec2();
                            let scale = (room.x / size.x).min(room.y / size.y).min(1.0);
                            ui.add(egui::Image::new(&texture).fit_to_exact_size(size * scale));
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
