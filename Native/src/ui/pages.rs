//! The pages that are not task lists: karma, the history log, tags and settings.

use super::app::{Action, App, Export, Prompt};
use super::settings_search::{self, Named};
use super::theme::{self, THEMES};
use super::widgets;
use crate::core::karma;
use crate::core::model::Settings;
use crate::core::ops::{GroupBy, SortBy, View};
use crate::i18n::LocalFormat;
use crate::i18n::{t, tf, tn};
use chrono::Local;
use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, pos2, vec2, Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo,
};

pub(crate) fn page_frame(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    page_scroll(ui, add);
}

/// [`page_frame`], telling where it is scrolled to.
fn page_scroll(ui: &mut Ui, add: impl FnOnce(&mut Ui)) -> egui::scroll_area::ScrollAreaOutput<()> {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 24,
                    right: 24,
                    top: 16,
                    bottom: 32,
                })
                .show(ui, |ui| {
                    // Never wider than the window: phones get the full width.
                    ui.set_max_width(ui.available_width().min(860.0));
                    ui.spacing_mut().item_spacing.y = 8.0;
                    add(ui);
                });
        })
}

pub(crate) fn heading(ui: &mut Ui, text: &str) {
    let in_settings = SECTIONS.with(|s| s.borrow().as_ref().map(|v| !v.is_empty()));
    if in_settings == Some(true) {
        // Settings: a rule between one section and the next.
        ui.add_space(16.0);
        ui.separator();
        ui.add_space(2.0);
    } else {
        ui.add_space(12.0);
    }
    let shown = ui.label(egui::RichText::new(text).font(theme::display(16.0)));
    SECTIONS.with(|s| {
        if let Some(seen) = s.borrow_mut().as_mut() {
            seen.push((text.to_string(), shown.rect.top()));
        }
    });
    // Asked to open Settings at this section (from the Integrations page).
    let id = egui::Id::unique(JUMP);
    if ui.data(|d| d.get_temp::<String>(id)).as_deref() == Some(text) {
        shown.scroll_to_me(Some(egui::Align::TOP));
        ui.data_mut(|d| d.remove::<String>(id));
    }
}

/// The list of interface languages.
pub(crate) fn language_choice(ui: &mut Ui, s: &mut Settings) {
    let lang_name = |code: &str| {
        crate::i18n::by_code(code)
            .map(|l| {
                if l.code == "en" {
                    l.name.to_string()
                } else {
                    format!("{} · {}", l.name, l.english)
                }
            })
            .unwrap_or_default()
    };
    let current = if s.language == "system" || s.language.is_empty() {
        tf!(
            "Match the system ({language})",
            language = crate::i18n::by_code(&crate::i18n::resolve("system"))
                .map(|l| l.name)
                .unwrap_or("English")
        )
    } else {
        lang_name(&s.language)
    };
    egui::ComboBox::from_id_salt("language")
        .selected_text(current)
        .width(200.0)
        .height(420.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut s.language,
                "system".to_string(),
                t("Match the system"),
            );
            for l in crate::i18n::LANGS {
                ui.selectable_value(
                    &mut s.language,
                    l.code.to_string(),
                    lang_name(l.code),
                );
            }
        })
        .response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Language")));
}

pub(crate) fn zoom_choice(ui: &mut Ui, s: &mut Settings) {
    let now = super::zoom::percent(s);
    let mut zoom = now;
    ui.horizontal(|ui| {
        let step = |ui: &mut Ui, on: bool, sign: &str, label: &str, keys| {
            let button = ui
                .add_enabled(on, egui::Button::new(sign))
                .on_hover_text(crate::i18n::keys(keys));
            button.widget_info(|| WidgetInfo::labeled(Role::Button, on, label));
            button.clicked()
        };
        if step(ui, now > super::zoom::MIN, "−", t("Zoom out"), "Ctrl+-") {
            zoom = super::zoom::stepped(now, -1);
        }
        egui::ComboBox::from_id_salt("zoom")
            .selected_text(format!("{now}%"))
            .width(84.0)
            .show_ui(ui, |ui| {
                for n in [50, 75, 90, 100, 110, 125, 150, 175, 200, 250, 300] {
                    ui.selectable_value(&mut zoom, n, format!("{n}%"));
                }
            })
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Interface zoom")));
        if step(ui, now < super::zoom::MAX, "+", t("Zoom in"), "Ctrl++") {
            zoom = super::zoom::stepped(now, 1);
        }
    });
    if zoom != now {
        s.interface_zoom = zoom;
    }
}

/// Where Settings should scroll to next: the text of a section heading.
const JUMP: &str = "settings-jump";

thread_local! {
    /// While Settings is drawn: each section heading and where it is on screen.
    static SECTIONS: std::cell::RefCell<Option<Vec<(String, f32)>>> =
        const { std::cell::RefCell::new(None) };
}

/// The section list beside Settings, as the last frame left it.
#[derive(Clone, Default)]
struct SettingsNav {
    sections: Vec<String>,
    /// The section scrolled to: the last heading at or above the top.
    current: usize,
    /// The section last picked in the list. A short section at the very end
    /// cannot reach the top, so it counts as current once the page is there.
    picked: Option<String>,
    /// The current section moved: the narrow strip brings its chip into view.
    moved: bool,
}

/// Wide enough for the section list beside Settings; narrower windows get a
/// strip of sections above the page instead.
const NAV_WIDE: f32 = 720.0;
const NAV_WIDTH: f32 = 210.0;

/// Draws the section list (beside the page, or above it when narrow) and
/// returns where the page itself goes.
fn settings_nav(
    ui: &mut Ui,
    p: &theme::Pal,
) -> (
    Rect,
    egui::Id,
    SettingsNav,
    Option<&'static settings_search::Setting>,
) {
    let nav_id = egui::Id::unique("settings-nav");
    let mut nav: SettingsNav = ui.data(|d| d.get_temp(nav_id)).unwrap_or_default();
    let full = ui.available_rect_before_wrap();
    let mut pick = None;
    let mut found = None;
    let content = if full.width() >= NAV_WIDE {
        let side = Rect::from_min_max(full.min, pos2(full.left() + NAV_WIDTH, full.bottom()));
        ui.scope_builder(UiBuilder::new().max_rect(side), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("settings-nav")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 10,
                            right: 10,
                            top: 14,
                            bottom: 16,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let (setting, searching) = settings_search::field(ui, p);
                            found = setting;
                            if searching {
                                return;
                            }
                            // Level with the first section of the page.
                            ui.add_space(14.0);
                            for (i, name) in nav.sections.iter().enumerate() {
                                if nav_entry(ui, p, name, i == nav.current).clicked() {
                                    pick = Some(name.clone());
                                }
                            }
                        });
                });
        });
        ui.painter()
            .vline(side.right(), full.y_range(), Stroke::new(1.0, p.line));
        Rect::from_min_max(pos2(side.right() + 1.0, full.top()), full.max)
    } else {
        let strip = Rect::from_min_size(full.min, vec2(full.width(), 40.0));
        ui.scope_builder(UiBuilder::new().max_rect(strip), |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("settings-nav-strip")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.add_space(16.0);
                        for (i, name) in nav.sections.iter().enumerate() {
                            let active = i == nav.current;
                            let chip = ui.selectable_label(active, name.as_str());
                            if active && nav.moved {
                                chip.scroll_to_me(Some(egui::Align::Center));
                            }
                            if chip.clicked() {
                                pick = Some(name.clone());
                            }
                        }
                        ui.add_space(16.0);
                    });
                });
        });
        ui.painter()
            .hline(full.x_range(), strip.bottom(), Stroke::new(1.0, p.line));
        Rect::from_min_max(pos2(full.left(), strip.bottom() + 1.0), full.max)
    };
    if let Some(name) = pick {
        ui.data_mut(|d| d.insert_temp(egui::Id::unique(JUMP), name.clone()));
        nav.picked = Some(name);
    }
    (content, nav_id, nav, found)
}

/// After the page is drawn: which section is on screen, for the next frame.
fn settings_nav_after(
    ui: &mut Ui,
    nav_id: egui::Id,
    nav: &mut SettingsNav,
    seen: &[(String, f32)],
    page: &egui::scroll_area::ScrollAreaOutput<()>,
    hovered: bool,
) {
    let view = page.inner_rect;
    if hovered && ui.input(|i| i.smooth_scroll_delta.y != 0.0) {
        // Scrolled by hand: the last pick no longer says where the reader is.
        nav.picked = None;
    }
    let mut current = seen
        .iter()
        .rposition(|(_, top)| *top <= view.top() + 40.0)
        .unwrap_or(0);
    let end = (page.content_size.y - view.height()).max(0.0);
    if page.state.clamped_offset().y >= end - 2.0 {
        if let Some(i) = nav
            .picked
            .as_ref()
            .and_then(|name| seen.iter().position(|(n, _)| n == name))
        {
            if seen[i].1 < view.bottom() {
                current = i;
            }
        }
    }
    let sections: Vec<String> = seen.iter().map(|(n, _)| n.clone()).collect();
    if sections != nav.sections {
        // The list shows last frame's sections: draw again with these.
        ui.ctx().request_repaint();
    }
    nav.moved = current != nav.current;
    nav.current = current;
    nav.sections = sections;
    ui.data_mut(|d| d.insert_temp(nav_id, nav.clone()));
}

/// Whether things move: as the system says, always, or never.
fn motion_choice(ui: &mut Ui, s: &mut crate::core::model::Settings) -> egui::Response {
    let choices = [
        ((true, false), t("Match the system")),
        ((true, true), t("On")),
        ((false, false), t("Off")),
    ];
    // The phones only know on and off.
    let mut now = (s.animations, s.animations && s.animations_always);
    let shown = choices.iter().find(|(c, _)| *c == now).map_or("", |c| c.1);
    let combo = egui::ComboBox::from_id_salt("motion")
        .selected_text(shown)
        .width(200.0)
        .show_ui(ui, |ui| {
            for (choice, label) in choices {
                ui.selectable_value(&mut now, choice, label);
            }
        })
        .response
        .on_hover_text(t("Off stops everything that moves: menus, scrolling, sparkles, spinners and the blinking cursor"));
    combo.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Animations")));
    (s.animations, s.animations_always) = now;
    combo
}

/// One entry in the section list beside Settings.
pub(crate) fn nav_entry(ui: &mut Ui, p: &theme::Pal, label: &str, active: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let name = label.to_string();
    response.widget_info(move || WidgetInfo::selected(Role::Button, true, active, &name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if active {
            painter.rect_filled(
                rect,
                CornerRadius::same(7),
                p.accent.gamma_multiply(if p.dark { 0.22 } else { 0.12 }),
            );
        } else if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(7), p.hover);
        }
        let colour = if active { p.accent_text } else { p.text };
        let font = if active {
            theme::semi(13.0)
        } else {
            theme::body(13.0)
        };
        let galley = widgets::fit(painter, label, font, colour, rect.width() - 20.0, false);
        painter.galley(
            pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
            galley,
            colour,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

impl App {
    /// Open Settings scrolled to the section with this heading.
    pub(crate) fn open_settings_at(&mut self, ctx: &egui::Context, heading: &str) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(JUMP), heading.to_string()));
        self.act(Action::GoPage(super::app::Page::Settings));
    }
}

impl App {
    pub(crate) fn stat_tile(&self, ui: &mut Ui, label: &str, value: &str, goal: Option<f32>) {
        let p = self.pal;
        let (rect, _) = ui.allocate_exact_size(vec2(150.0, 74.0), Sense::hover());
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(10),
            p.sidebar,
            Stroke::NONE,
            StrokeKind::Inside,
        );
        painter.text(
            rect.left_top() + vec2(12.0, 10.0),
            Align2::LEFT_TOP,
            label,
            theme::mono(10.5),
            p.muted,
        );
        painter.text(
            rect.left_top() + vec2(12.0, 28.0),
            Align2::LEFT_TOP,
            value,
            theme::display(22.0),
            p.text,
        );
        if let Some(fraction) = goal {
            let bar = Rect::from_min_size(
                rect.left_bottom() + vec2(12.0, -12.0),
                vec2(rect.width() - 24.0, 4.0),
            );
            painter.rect_filled(bar, CornerRadius::same(2), p.line);
            painter.rect_filled(
                Rect::from_min_size(bar.min, vec2(bar.width() * fraction.clamp(0.0, 1.0), 4.0)),
                CornerRadius::same(2),
                p.karma,
            );
        }
    }

    pub(crate) fn karma_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let k = karma::karma(&self.data, today);
        let achievements = karma::progress(&self.data, today);
        let recent: Vec<(String, String, String)> = self
            .data
            .action_logs
            .iter()
            .rev()
            .filter(|l| l.action_type == "completed")
            .take(8)
            .map(|l| {
                (
                    l.task_name.clone(),
                    l.project_name.clone(),
                    l.timestamp
                        .with_timezone(&Local)
                        .lformat(t("%-d %b, %H:%M"))
                        .to_string(),
                )
            })
            .collect();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Karma & Activity")).font(theme::display(22.0)));
            if !self.data.settings.game_mode {
                ui.label(
                    egui::RichText::new(t(t(
                        "Game mode is off. Turn it on in Settings to earn karma.",
                    )))
                    .color(p.muted),
                );
            }
            // Level and the EXP bar.
            let span = (k.level.next - k.level.floor).max(1) as f32;
            let into = (k.points - k.level.floor) as f32;
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width().min(640.0), 84.0), Sense::hover());
            let painter = ui.painter();
            painter.rect(
                rect,
                CornerRadius::same(12),
                p.sidebar,
                Stroke::NONE,
                StrokeKind::Inside,
            );
            painter.text(
                rect.left_top() + vec2(16.0, 12.0),
                Align2::LEFT_TOP,
                tf!("LVL {level}", level = k.level.level),
                theme::mono(12.0),
                p.karma,
            );
            painter.text(
                rect.left_top() + vec2(16.0, 30.0),
                Align2::LEFT_TOP,
                tf!("{points} karma", points = k.points),
                theme::display(22.0),
                p.text,
            );
            painter.text(
                rect.right_top() + vec2(-16.0, 38.0),
                Align2::RIGHT_TOP,
                tf!(
                    "{points} to level {level}",
                    points = k.level.next - k.points,
                    level = k.level.level + 1
                ),
                theme::body(12.5),
                p.muted,
            );
            let bar = Rect::from_min_size(
                rect.left_bottom() + vec2(16.0, -18.0),
                vec2(rect.width() - 32.0, 8.0),
            );
            painter.rect_filled(bar, CornerRadius::same(4), p.line);
            painter.rect_filled(
                Rect::from_min_size(
                    bar.min,
                    vec2(bar.width() * (into / span).clamp(0.0, 1.0), 8.0),
                ),
                CornerRadius::same(4),
                p.karma,
            );

            ui.horizontal_wrapped(|ui| {
                self.stat_tile(ui, t("STREAK"), &tn!("{n} day", "{n} days", k.streak), None);
                self.stat_tile(
                    ui,
                    t("TODAY"),
                    &format!("{} / {}", k.today, karma::DAILY_GOAL),
                    Some(k.today as f32 / karma::DAILY_GOAL as f32),
                );
                self.stat_tile(
                    ui,
                    t("LAST 7 DAYS"),
                    &format!("{} / {}", k.week, karma::WEEKLY_GOAL),
                    Some(k.week as f32 / karma::WEEKLY_GOAL as f32),
                );
                self.stat_tile(ui, t("COMPLETED"), &k.completed.to_string(), None);
            });

            heading(ui, t("Last seven days"));
            let (rect, _) = ui
                .allocate_exact_size(vec2(ui.available_width().min(640.0), 120.0), Sense::hover());
            let painter = ui.painter();
            let top = k
                .last_days
                .iter()
                .map(|d| d.1)
                .max()
                .unwrap_or(0)
                .max(karma::DAILY_GOAL) as f32;
            let slot = rect.width() / 7.0;
            let base = rect.bottom() - 22.0;
            // The daily goal as a guide line.
            let goal_y = base - (rect.height() - 40.0) * (karma::DAILY_GOAL as f32 / top);
            painter.hline(rect.x_range(), goal_y, Stroke::new(1.0, p.line));
            painter.text(
                pos2(rect.right(), goal_y - 2.0),
                Align2::RIGHT_BOTTOM,
                tf!("goal {n}", n = karma::DAILY_GOAL),
                theme::body(10.5),
                p.muted,
            );
            for (i, (day, count)) in k.last_days.iter().enumerate() {
                let x = rect.left() + slot * i as f32 + slot / 2.0;
                let height = (rect.height() - 40.0) * (*count as f32 / top);
                let bar = Rect::from_min_max(
                    pos2(x - 14.0, base - height.max(2.0)),
                    pos2(x + 14.0, base),
                );
                painter.rect_filled(
                    bar,
                    CornerRadius::same(4),
                    if *day == today {
                        p.karma
                    } else {
                        p.karma.gamma_multiply(0.45)
                    },
                );
                if *count > 0 {
                    painter.text(
                        pos2(x, bar.top() - 2.0),
                        Align2::CENTER_BOTTOM,
                        count.to_string(),
                        theme::body(11.0),
                        p.text,
                    );
                }
                painter.text(
                    pos2(x, rect.bottom() - 4.0),
                    Align2::CENTER_BOTTOM,
                    day.lformat(crate::i18n::t("%a")).to_string(),
                    theme::body(11.0),
                    p.muted,
                );
            }

            heading(
                ui,
                &tf!(
                    "Achievements  {done} / {all}",
                    done = achievements.iter().filter(|a| a.2).count(),
                    all = achievements.len()
                ),
            );
            ui.horizontal_wrapped(|ui| {
                for (a, value, unlocked) in &achievements {
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(204.0, 78.0), Sense::hover());
                    let painter = ui.painter();
                    painter.rect(
                        rect,
                        CornerRadius::same(10),
                        if *unlocked {
                            p.karma.gamma_multiply(0.14)
                        } else {
                            p.sidebar
                        },
                        Stroke::new(1.0, if *unlocked { p.karma } else { p.line }),
                        StrokeKind::Inside,
                    );
                    painter.text(
                        rect.left_top() + vec2(12.0, 9.0),
                        Align2::LEFT_TOP,
                        t(a.title),
                        theme::semi(13.0),
                        if *unlocked { p.text } else { p.muted },
                    );
                    let description = widgets::fit(
                        painter,
                        t(a.description),
                        theme::body(11.5),
                        p.muted,
                        rect.width() - 24.0,
                        false,
                    );
                    painter.galley(rect.left_top() + vec2(12.0, 29.0), description, p.muted);
                    let bar = Rect::from_min_size(
                        rect.left_bottom() + vec2(12.0, -16.0),
                        vec2(rect.width() - 74.0, 5.0),
                    );
                    painter.rect_filled(bar, CornerRadius::same(2), p.line);
                    painter.rect_filled(
                        Rect::from_min_size(
                            bar.min,
                            vec2(
                                bar.width() * (*value as f32 / a.target as f32).clamp(0.0, 1.0),
                                5.0,
                            ),
                        ),
                        CornerRadius::same(2),
                        p.karma,
                    );
                    painter.text(
                        rect.right_bottom() + vec2(-12.0, -8.0),
                        Align2::RIGHT_BOTTOM,
                        if *unlocked {
                            t("Unlocked").to_string()
                        } else {
                            format!("{} / {}", (*value).min(a.target), a.target)
                        },
                        theme::mono(10.5),
                        if *unlocked { p.karma } else { p.muted },
                    );
                    response.on_hover_text(format!("{}: {}", t(a.category), t(a.description)));
                }
            });

            heading(ui, t("Recently completed"));
            if recent.is_empty() {
                ui.label(
                    egui::RichText::new(t(t(
                        "Nothing completed yet. Tick a task to earn your first 10 karma.",
                    )))
                    .color(p.muted),
                );
            }
            for (name, project, when) in recent {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("+{}", karma::POINTS_PER_TASK))
                            .font(theme::mono(12.0))
                            .color(p.karma),
                    );
                    ui.label(name);
                    ui.label(
                        egui::RichText::new(format!("{project} · {when}"))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                });
            }
        });
    }

    pub(crate) fn history_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let total = self.data.action_logs.len();
        let rows: Vec<(String, String, String, String)> = self
            .data
            .action_logs
            .iter()
            .rev()
            .take(self.history_rows)
            .map(|l| {
                let what = match l.action_type.as_str() {
                    "created" => t("Created"),
                    "completed" => t("Completed"),
                    "uncompleted" => t("Reopened"),
                    "deleted" => t("Deleted"),
                    "restored" => t("Restored"),
                    "updated" => t("Updated"),
                    "renamed" => t("Renamed"),
                    "moved" => t("Moved"),
                    "undo" => t("Undid"),
                    "redo" => t("Redid"),
                    other => other,
                };
                (
                    what.to_string(),
                    l.task_name.clone(),
                    l.field_changed.clone(),
                    l.timestamp
                        .with_timezone(&Local)
                        .lformat(t("%-d %b %Y, %H:%M"))
                        .to_string(),
                )
            })
            .collect();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("History Log")).font(theme::display(22.0)));
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.history.can_undo(), egui::Button::new(t("Undo")))
                    .on_hover_text(self.keys_shown("undo"))
                    .clicked()
                {
                    self.act(Action::Undo);
                }
                if ui
                    .add_enabled(self.history.can_redo(), egui::Button::new(t("Redo")))
                    .on_hover_text(self.keys_shown("redo"))
                    .clicked()
                {
                    self.act(Action::Redo);
                }
                ui.label(
                    egui::RichText::new(tn!("{n} action recorded", "{n} actions recorded", total))
                        .color(p.muted),
                );
            });
            ui.add_space(6.0);
            if rows.is_empty() {
                ui.label(egui::RichText::new(t("Nothing has happened yet.")).color(p.muted));
            }
            for (what, name, field, when) in rows {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        vec2(84.0, 20.0),
                        egui::Label::new(
                            egui::RichText::new(what)
                                .font(theme::mono(11.5))
                                .color(p.muted),
                        ),
                    );
                    // The time first, from the right, so a long name is cut
                    // short instead of running under it.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(when)
                                .font(theme::body(12.0))
                                .color(p.muted),
                        );
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(if name.is_empty() {
                                    t("(no name)").to_string()
                                } else {
                                    name
                                })
                                .truncate(),
                            );
                            if !field.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(field)
                                            .font(theme::body(12.0))
                                            .color(p.muted),
                                    )
                                    .truncate(),
                                );
                            }
                        });
                    });
                });
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    ui.cursor().top() - 3.0,
                    Stroke::new(1.0, p.line.gamma_multiply(0.7)),
                );
            }
            if total > self.history_rows
                && ui
                    .button(tf!("Show more ({n} older)", n = total - self.history_rows))
                    .clicked()
            {
                self.history_rows += 20;
            }
        });
    }

    pub(crate) fn labels_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let tags = self.data.tags();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Tags")).font(theme::display(22.0)));
            ui.label(
                egui::RichText::new(t(t(
                    "Type @name in a task to tag it. Click a tag to see its tasks.",
                )))
                .color(p.muted),
            );
            ui.add_space(6.0);
            if tags.is_empty() {
                ui.label(egui::RichText::new(t("No tags yet.")).color(p.muted));
            }
            for (tag, count) in tags {
                ui.horizontal(|ui| {
                    if widgets::chip(ui, &format!("@{tag}"), p.p2, p.p2.gamma_multiply(0.14))
                        .clicked()
                    {
                        self.act(Action::Go(View::Tag(tag.clone())));
                    }
                    ui.label(
                        egui::RichText::new(tf!("{count} open", count = count)).color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::quiet_button(ui, &p, t("Remove"))
                            .on_hover_text(t("Remove this tag from all tasks"))
                            .clicked()
                        {
                            self.act(Action::DeleteTag(tag.clone()));
                        }
                        if widgets::quiet_button(ui, &p, t("Rename")).clicked() {
                            self.act(Action::Ask(Prompt::RenameTag(tag.clone()), tag.clone()));
                        }
                    });
                });
            }
        });
    }

    pub(crate) fn settings_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let before = self.data.settings.clone();
        let mut test_reminder = false;
        #[cfg(not(target_arch = "wasm32"))]
        let mut pick_font = false;
        #[cfg(not(target_arch = "wasm32"))]
        let mut open_reports = false;
        let data_dir = self.store.as_ref().map(|s| s.dir.display().to_string());
        let auto_compact = self.auto_compact();
        settings_search::forget_old(ui.ctx());
        let beside = ui.available_width() >= NAV_WIDE;
        let (content, nav_id, mut nav, mut found) = settings_nav(ui, &p);
        SECTIONS.with(|s| *s.borrow_mut() = Some(Vec::new()));
        let out = ui.scope_builder(UiBuilder::new().max_rect(content), |ui| page_scroll(ui, |ui| {
            ui.label(egui::RichText::new(t("Settings")).font(theme::display(22.0)));
            // No section list beside the page: the search is on top of it.
            if !beside {
                found = settings_search::field(ui, &p).0;
            }

            heading(ui, t("Appearance"));
            let s = &mut self.data.settings;
            egui::Grid::new("settings-appearance")
                .num_columns(2)
                .spacing(vec2(24.0, 10.0))
                .show(ui, |ui| {
                    ui.label(t("Language")).named("Language");
                    language_choice(ui, s);
                    ui.end_row();
                    ui.label(t("Theme")).named("Theme");
                    let current = if s.theme == "system" {
                        t("Match the system")
                    } else {
                        THEMES
                            .iter()
                            .find(|th| th.id == s.theme)
                            .map(|th| t(th.name))
                            .unwrap_or(t("Dolisty Light"))
                    };
                    egui::ComboBox::from_id_salt("theme")
                        .selected_text(current)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut s.theme,
                                "system".to_string(),
                                t("Match the system"),
                            );
                            for th in THEMES {
                                ui.selectable_value(&mut s.theme, th.id.to_string(), t(th.name));
                            }
                        })
                        .response
                        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Theme")));
                    ui.end_row();
                    for (label, dark) in [(t("Light theme"), false), (t("Dark theme"), true)] {
                        ui.label(label).named(if dark { "Dark theme" } else { "Light theme" });
                        let slot = if dark {
                            &mut s.last_dark_theme
                        } else {
                            &mut s.last_light_theme
                        };
                        let name = THEMES
                            .iter()
                            .find(|th| th.id == *slot)
                            .map(|th| t(th.name))
                            .unwrap_or(t("Dolisty"));
                        let mut picked = None;
                        egui::ComboBox::from_id_salt(label)
                            .selected_text(name)
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                for th in THEMES.iter().filter(|th| th.pal.dark == dark) {
                                    if ui
                                        .selectable_value(slot, th.id.to_string(), t(th.name))
                                        .changed()
                                    {
                                        picked = Some(th.id.to_string());
                                    }
                                }
                            })
                            .response
                            .on_hover_text(t(t(
                                "Used by the light/dark switch and by Match the system",
                            )))
                            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, label));
                        // Showing a theme of the same kind: switch to the new pick.
                        if let Some(id) = picked {
                            if s.theme != "system" && theme::is_dark(&s.theme) == dark {
                                s.theme = id;
                            }
                        }
                        ui.end_row();
                    }
                    ui.label(t("Interface zoom")).named("Interface zoom");
                    zoom_choice(ui, s);
                    ui.end_row();
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        ui.label(t("Font")).named("Font");
                        pick_font = super::fontlist::font_button(ui, &s.interface_font);
                        ui.end_row();
                    }
                    ui.label(t("Smooth font")).named("Smooth font");
                    ui.horizontal(|ui| {
                        for (id, label, hint) in [
                            ("system", t("As the system"), t("As this computer draws its own text")),
                            ("on", t("On"), t("Smooth letters with their stems on whole pixels")),
                            ("off", t("Off"), t("Letters without grey edges")),
                        ] {
                            ui.selectable_value(&mut s.smooth_font, id.to_string(), label)
                                .on_hover_text(hint);
                        }
                    });
                    ui.end_row();
                    ui.label(t("Layout"));
                    ui.vertical(|ui| {
                        ui.checkbox(&mut s.compact_mode, t("Compact mode")).named("Compact mode");
                        let note = if auto_compact {
                            t("On by itself right now: the window is small.")
                        } else {
                            t("Also switches on by itself while the window is small.")
                        };
                        ui.label(
                            egui::RichText::new(note)
                                .font(theme::body(12.0))
                                .color(p.muted),
                        );
                    });
                    ui.end_row();
                    ui.label(t("Shortcuts"));
                    ui.checkbox(&mut s.keyboard_hints, t("Show keyboard hints on buttons"))
                        .named("Show keyboard hints on buttons");
                    ui.end_row();
                    ui.label(t("Animations"));
                    motion_choice(ui, s).named("Animations");
                    ui.end_row();
                });

            self.settings_background(ui);
            let s = &mut self.data.settings;

            heading(ui, t("Game mode"));
            ui.checkbox(
                &mut s.game_mode,
                t("Earn karma, levels and achievements for completed tasks"),
            );
            ui.checkbox(&mut s.sparkles, t("Sparkle when a task is completed"))
                .named("Sparkle when a task is completed");

            heading(ui, t("Preferences"));
            egui::Grid::new("settings-preferences")
                .num_columns(2)
                .spacing(vec2(24.0, 10.0))
                .show(ui, |ui| {
                    ui.label(t("Default view")).named("Default view");
                    ui.horizontal(|ui| {
                        for (id, label) in [
                            ("list", t("List")),
                            ("board", t("Board")),
                            ("calendar", t("Calendar")),
                        ] {
                            ui.selectable_value(&mut s.default_view, id.to_string(), label);
                        }
                    });
                    ui.end_row();
                    ui.label(t("Default sort")).named("Default sort");
                    egui::ComboBox::from_id_salt("default-sort")
                        .selected_text(SortBy::from_id(&s.default_sort).label())
                        .show_ui(ui, |ui| {
                            for sort in SortBy::ALL {
                                ui.selectable_value(
                                    &mut s.default_sort,
                                    sort.id().to_string(),
                                    sort.label(),
                                );
                            }
                        })
                        .response
                        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Default sort")));
                    ui.end_row();
                    ui.label(t("Default grouping")).named("Default grouping");
                    egui::ComboBox::from_id_salt("default-group")
                        .selected_text(GroupBy::from_id(&s.default_group_by).label())
                        .show_ui(ui, |ui| {
                            for group in GroupBy::ALL {
                                ui.selectable_value(
                                    &mut s.default_group_by,
                                    group.id().to_string(),
                                    group.label(),
                                );
                            }
                        })
                        .response
                        .widget_info(|| {
                            WidgetInfo::labeled(Role::ComboBox, true, t("Default grouping"))
                        });
                    ui.end_row();
                    ui.label(t("Week starts on")).named("Week starts on");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut s.first_day_of_week, 1, t("Monday"));
                        ui.selectable_value(&mut s.first_day_of_week, 0, t("Sunday"));
                    });
                    ui.end_row();
                    ui.label(t("Calendar snapping")).named("Calendar snapping");
                    egui::ComboBox::from_id_salt("calendar-snap")
                        .selected_text(tn!("{n} minute", "{n} minutes", s.calendar_snap_minutes))
                        .show_ui(ui, |ui| {
                            for step in [5u32, 10, 15, 30, 60] {
                                ui.selectable_value(
                                    &mut s.calendar_snap_minutes,
                                    step,
                                    tn!("{n} minute", "{n} minutes", step),
                                );
                            }
                        })
                        .response
                        .on_hover_text(t("How far a task moves or stretches at a time when you drag it in the calendar's week view"))
                        .widget_info(|| {
                            WidgetInfo::labeled(Role::ComboBox, true, t("Calendar snapping"))
                        });
                    ui.end_row();
                    ui.label(t("Deleting"));
                    ui.checkbox(&mut s.confirm_delete, t("Ask before deleting tasks"))
                        .named("Ask before deleting tasks");
                    ui.end_row();
                    ui.label(t("Reminders")).named("Reminders");
                    ui.vertical(|ui| {
                        let mode = if !s.notifications {
                            "off"
                        } else if s.notification_mode == "manual" {
                            "manual"
                        } else {
                            "timeout"
                        };
                        let mut picked = mode;
                        egui::ComboBox::from_id_salt("reminder-mode")
                            .selected_text(match mode {
                                "off" => t("Off"),
                                "manual" => t("Keep until I close it"),
                                _ => t("Close after 8 seconds"),
                            })
                            .width(220.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut picked, "timeout", t("Close after 8 seconds"));
                                ui.selectable_value(&mut picked, "manual", t("Keep until I close it"));
                                ui.selectable_value(&mut picked, "off", t("Off"));
                            })
                            .response
                            .on_hover_text(t("A window in the corner of the screen when a task with a time comes due"))
                            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Reminders")));
                        if picked != mode {
                            s.notifications = picked != "off";
                            if picked != "off" {
                                s.notification_mode = picked.to_string();
                            }
                        }
                        if cfg!(windows) {
                            ui.checkbox(
                                &mut s.system_notifications,
                                t("Show them as Windows notifications, also when Dolisty is closed"),
                            )
                            .on_hover_text(t("Windows shows them in the corner and keeps them in the notification centre, with buttons to complete or snooze the task. Off: Dolisty shows its own window while it runs."));
                        } else if cfg!(target_os = "macos") {
                            ui.checkbox(
                                &mut s.system_notifications,
                                t("Show them in Notification Centre, also when Dolisty is closed"),
                            )
                            .on_hover_text(t("macOS shows them in the corner and keeps them in Notification Centre, with buttons to complete or snooze the task. Off: Dolisty shows its own window while it runs."));
                        }
                        if cfg!(target_os = "linux") {
                            ui.checkbox(
                                &mut s.system_notifications,
                                t("Show them as notifications of the desktop"),
                            )
                            .on_hover_text(t("The desktop shows them where it shows all others, with buttons to complete or snooze the task. Off, or where the desktop has no such notifications: Dolisty shows its own window."));
                        }
                        ui.checkbox(&mut s.notification_sound, t("Play a sound with each reminder"))
                            .named("Play a sound with each reminder");
                        ui.checkbox(
                            &mut s.skip_done_reminders,
                            t("Skip reminders of tasks completed before their time"),
                        )
                        .on_hover_text(t("A task you complete early does not remind you at its time. Off: it still reminds you."))
                        .named("Skip reminders of tasks completed before their time");
                        if ui.button(t("Show a test reminder")).clicked() {
                            test_reminder = true;
                        }
                    });
                    ui.end_row();
                    ui.label(t("Sounds"));
                    ui.checkbox(&mut s.completion_sound, t("Play a sound when a task is completed"))
                        .named("Play a sound when a task is completed");
                    ui.end_row();
                });

            self.settings_profiles(ui);
            let s = &mut self.data.settings;

            if !crate::WEB {
                heading(ui, t("Auto export"));
                ui.checkbox(
                    &mut s.auto_export.enabled,
                    t("Write a backup file on a timer"),
                )
                .named("Write a backup file on a timer");
            }
            if s.auto_export.enabled && !crate::WEB {
                ui.horizontal(|ui| {
                    ui.label(t("Every"));
                    ui.add(
                        egui::DragValue::new(&mut s.auto_export.interval_minutes)
                            .range(1..=1440)
                            .suffix(t(" min")),
                    );
                    ui.checkbox(&mut s.auto_export.on_exit, t("and when Dolisty closes"));
                });
                ui.horizontal(|ui| {
                    ui.label(if s.auto_export.folder.is_empty() {
                        t("No folder chosen").to_string()
                    } else {
                        s.auto_export.folder.clone()
                    });
                    #[cfg(not(target_arch = "wasm32"))]
                    if ui.button(t("Choose folder…")).clicked() {
                        if let Some(folder) = crate::freeze::file_dialog().pick_folder() {
                            s.auto_export.folder = folder.display().to_string();
                        }
                    }
                });
                if s.auto_export.folder.is_empty() {
                    ui.label(
                        egui::RichText::new(t(t(
                            "Choose a folder to start. The file is dolisty_backup_auto.json.",
                        )))
                        .color(p.muted),
                    );
                }
            }

            self.settings_more(ui);
            self.settings_cloud(ui);
            self.settings_sharing(ui);
            self.settings_assistant(ui);

            heading(ui, t("Integrations"));
            ui.label(
                egui::RichText::new(t("AI apps such as Claude and Cursor, webhooks for Zapier, Make, n8n, IFTTT, Slack and Discord, calendars, sync and the other connections are on their own page."))
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
            if ui.button(t("Open Integrations")).clicked() {
                self.actions
                    .push(Action::GoPage(super::app::Page::Integrations));
            }
            #[cfg(not(target_arch = "wasm32"))]
            self.settings_terminal(ui);

            heading(ui, t("Data"));
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("Export JSON backup…")).clicked() {
                    self.actions.push(Action::Export(Export::Json));
                }
                if ui
                    .button(t("Export CSV…"))
                    .on_hover_text(t("Every task with its project, dates, notes and subtasks. Import reads it back."))
                    .clicked()
                {
                    self.actions.push(Action::Export(Export::Csv));
                }
                if ui
                    .button(t("Export text list…"))
                    .on_hover_text(t("A dashed list, subtasks indented with tabs, one heading per project. Import reads it back, and it can be pasted into the add field."))
                    .clicked()
                {
                    self.actions.push(Action::Export(Export::Outline));
                }
                if ui
                    .button(t("Import…"))
                    .on_hover_text(t("Dolisty and 2DoListy backups, Todoist and TickTick exports, CSV files from Microsoft To Do, Outlook and others, .ics to-do lists, and dashed or indented text lists (.txt, .md)"))
                    .clicked()
                {
                    self.actions.push(Action::Import);
                }
                if data_dir.is_some() && !crate::WEB && ui.button(t("Open data folder")).clicked() {
                    self.actions.push(Action::OpenDataFolder);
                }
            });
            match &data_dir {
                Some(_) if crate::WEB => ui.label(
                    egui::RichText::new(t("Your tasks are kept only in this browser, on this device. Nothing is sent to a server. Clearing the site's data removes them, so export a backup now and then; the desktop app imports it."))
                        .font(theme::body(12.0))
                        .color(p.muted),
                ),
                Some(dir) => ui.label(
                    egui::RichText::new(tf!(
                        "Your data is stored on this computer in {dir}",
                        dir = dir
                    ))
                    .font(theme::body(12.0))
                    .color(p.muted),
                ),
                None => ui.label(
                    egui::RichText::new(t("Demo mode: nothing is saved."))
                        .font(theme::body(12.0))
                        .color(p.muted),
                ),
            };

            self.settings_vault(ui);
            #[cfg(not(target_arch = "wasm32"))]
            self.settings_earlier_days(ui);

            self.settings_lock(ui);
            self.settings_capture(ui);

            heading(ui, t("Help"));
            ui.label(
                egui::RichText::new(t("Questions, problems and ideas go to GitHub Issues. Open a new issue and we will get back to you."))
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("Get help on GitHub")).clicked() {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(crate::support::GET_HELP));
                }
                if ui.button(t("First-start choices…")).clicked() {
                    self.start_setup();
                }
                if ui.button(t("Submit feedback…")).clicked() {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(crate::support::feedback_url()));
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button(t("Problem reports…")).clicked() {
                    open_reports = true;
                }
            });

            heading(ui, t("Keyboard shortcuts"));
            self.shortcut_editor(ui);

            heading(ui, t("Danger zone"));
            if ui
                .button(egui::RichText::new(t("Delete all data…")).color(p.accent_text))
                .clicked()
            {
                self.actions.push(Action::AskClearAll);
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(format!("Dolisty {}", env!("CARGO_PKG_VERSION")))
                    .font(theme::mono(11.0))
                    .color(p.muted),
            );
            let zoom = super::zoom::percent(&self.data.settings);
            let size = ui.ctx().content_rect().size() * ui.ctx().zoom_factor();
            ui.label(
                egui::RichText::new(crate::sharpness::line(
                    ui.ctx().native_pixels_per_point().unwrap_or(1.0),
                    zoom,
                    size.into(),
                ))
                .font(theme::mono(11.0))
                .color(p.muted),
            );
            if crate::sharpness::read().is_some_and(|s| s.stretched()) {
                ui.label(t(super::app::STRETCHED));
            }
        }));
        let seen = SECTIONS.with(|s| s.borrow_mut().take()).unwrap_or_default();
        let page = out.inner;
        let hovered = ui.rect_contains_pointer(page.inner_rect);
        settings_nav_after(ui, nav_id, &mut nav, &seen, &page, hovered);
        if self.data.settings != before {
            self.settings_changed();
        }
        if let Some(setting) = found {
            settings_search::open(self, ui.ctx(), setting);
        }
        if test_reminder {
            self.test_reminder();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if pick_font {
            self.font_list = Some(Default::default());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if open_reports {
            self.open_reports(None);
        }
    }
}
