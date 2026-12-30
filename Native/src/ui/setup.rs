//! The first start: one short window with the choices that matter most.
//! Every choice applies at once, so its effect shows behind the window, and
//! all of them are in Settings as well.

use super::app::{Action, App, Dialog, Page};
use super::theme::{self, Pal};
use super::widgets;
use crate::core::model::Settings;
use crate::i18n::t;
use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, pos2, vec2, Align2, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};

/// The setup window while it is open.
pub struct Setup {
    /// The settings before it, for "Skip".
    before: Settings,
}

/// What a click in the setup window asks for.
enum Next {
    Stay,
    Skip,
    Done(Option<Action>),
}

/// A small drawing of the window in a theme, to pick it by.
fn look_card(ui: &mut Ui, p: &Pal, shows: [&Pal; 2], name: &str, picked: bool, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 84.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, picked, name));
    let painter = ui.painter();
    let card = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 22.0)).shrink(2.0);
    // Two halves: the same theme twice, or light and dark for "system".
    for (i, look) in shows.into_iter().enumerate() {
        let half = Rect::from_min_size(
            card.min + vec2(card.width() / 2.0 * i as f32, 0.0),
            vec2(card.width() / 2.0, card.height()),
        );
        let painter = painter.with_clip_rect(half.intersect(ui.clip_rect()));
        painter.rect_filled(card, CornerRadius::same(6), look.bg);
        let side = Rect::from_min_size(card.min, vec2(card.width() * 0.28, card.height()));
        painter.rect_filled(side, CornerRadius::same(6), look.sidebar);
        for row in 0..3 {
            let y = card.top() + 15.0 + row as f32 * 14.0;
            let x = side.right() + 10.0;
            painter.circle_stroke(
                pos2(x, y),
                3.5,
                Stroke::new(1.4, [look.accent, look.p2, look.muted][row]),
            );
            let end = card.right() - 10.0 - row as f32 * 9.0;
            painter.hline((x + 9.0)..=end, y, Stroke::new(2.5, look.text));
        }
    }
    let edge = if picked {
        Stroke::new(2.0, p.accent)
    } else if response.hovered() || response.has_focus() {
        Stroke::new(1.5, p.muted)
    } else {
        Stroke::new(1.0, p.line)
    };
    painter.rect_stroke(card, CornerRadius::same(6), edge, StrokeKind::Outside);
    let galley = widgets::fit(
        painter,
        name,
        if picked {
            theme::semi(12.5)
        } else {
            theme::body(12.5)
        },
        p.text,
        rect.width(),
        false,
    );
    painter.galley(
        Align2::CENTER_BOTTOM
            .align_size_within_rect(galley.size(), rect)
            .min,
        galley,
        p.text,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn caption(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(text).font(theme::semi(13.5)))
}

impl App {
    /// Open the setup window: on the first start, or from Settings.
    pub fn start_setup(&mut self) {
        self.setup = Some(Setup {
            before: self.data.settings.clone(),
        });
    }

    /// The setup window is on screen (it waits for quick add and others).
    pub(crate) fn setup_shown(&self) -> bool {
        self.setup.is_some()
            && matches!(self.dialog, Dialog::None)
            && self.detail.is_none()
            && self.share_ui.open.is_none()
    }

    pub(crate) fn setup_window(&mut self, ctx: &egui::Context) {
        if !self.setup_shown() {
            return;
        }
        let p = self.pal;
        let before = self.data.settings.clone();
        let screen = ctx.content_rect();
        let width = (screen.width() - 56.0).clamp(200.0, 480.0);
        let mut next = Next::Stay;
        // Esc closes an open list first.
        let list_open = egui::Popup::is_any_open(ctx);
        let shown = egui::Modal::new(Id::unique("setup")).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(egui::RichText::new(t("Welcome to Dolisty")).font(theme::display(20.0)));
            ui.label(
                egui::RichText::new(t(
                    "A few choices to begin with. You can change them in Settings at any time.",
                ))
                .color(p.muted),
            );
            // The buttons below stay in sight in a low window: what is
            // between scrolls.
            egui::ScrollArea::vertical()
                .max_height((screen.height() - 190.0).max(120.0))
                .auto_shrink([false, true])
                .show(ui, |ui| self.setup_choices(ui, &mut next));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, &p, t("Start using Dolisty")).clicked() {
                    next = Next::Done(None);
                }
                if widgets::quiet_button(ui, &p, t("Skip")).clicked() {
                    next = Next::Skip;
                }
            });
        });
        super::a11y::dialog(&shown.response, t("Welcome to Dolisty"));
        // Esc keeps the choices made so far. A click beside the window does
        // nothing: it is easily made by accident.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && shown.is_top_modal && !list_open {
            next = Next::Done(None);
        }
        if self.data.settings != before {
            self.settings_changed();
        }
        match next {
            Next::Stay => {}
            Next::Skip => {
                if let Some(setup) = self.setup.take() {
                    if self.data.settings != setup.before {
                        self.data.settings = setup.before;
                    }
                }
                // Saved, so that it does not come again.
                self.touch();
            }
            Next::Done(action) => {
                self.setup = None;
                self.touch();
                if let Some(action) = action {
                    self.act(action);
                }
            }
        }
    }

    fn setup_choices(&mut self, ui: &mut Ui, next: &mut Next) {
        let p = self.pal;
        let s = &mut self.data.settings;
        caption(ui, t("Language"));
        super::pages::language_choice(ui, s);

        caption(ui, t("Theme"));
        let light = theme::palette(&s.last_light_theme, false);
        let dark = theme::palette(&s.last_dark_theme, true);
        let gap = 10.0;
        let width = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let (day, night) = (s.last_light_theme.clone(), s.last_dark_theme.clone());
            for (id, name, shows) in [
                ("system".to_string(), t("Match the system"), [&light, &dark]),
                (day, t("Light"), [&light, &light]),
                (night, t("Dark"), [&dark, &dark]),
            ] {
                let picked = s.theme == id;
                if look_card(ui, &p, shows, name, picked, width) {
                    s.theme = id;
                }
            }
        });

        caption(ui, t("Text size"));
        super::pages::text_size_choice(ui, s);

        caption(ui, t("Week starts on"));
        ui.horizontal(|ui| {
            ui.selectable_value(&mut s.first_day_of_week, 1, t("Monday"));
            ui.selectable_value(&mut s.first_day_of_week, 0, t("Sunday"));
        });

        caption(ui, t("Game mode"));
        ui.checkbox(
            &mut s.game_mode,
            t("Earn karma, levels and achievements for completed tasks"),
        );
        if crate::hotkey::HAS_TRAY && crate::hotkey::tray_available() {
            caption(ui, t("Closing the window"));
            ui.checkbox(
                &mut s.close_to_tray,
                t("Keep Dolisty running in the tray, for reminders, sync and the shortcut"),
            );
        }

        caption(ui, t("Do you have tasks already?"));
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("Import from another app…")).clicked() {
                *next = Next::Done(Some(Action::Import));
            }
            if ui.button(t("Sync with my other devices…")).clicked() {
                self.integration = super::connect::Integration::Cloud;
                *next = Next::Done(Some(Action::GoPage(Page::Integrations)));
            }
        });
    }
}
