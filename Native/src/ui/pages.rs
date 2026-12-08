//! The pages that are not task lists: karma, the history log, tags and settings.

use super::app::{shortcut_table, Action, App, Export, Prompt};
use super::theme::{self, THEMES};
use super::widgets;
use crate::core::karma;
use crate::core::ops::{GroupBy, SortBy, View};
use crate::i18n::{t, tf};
use chrono::Local;
use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, pos2, vec2, Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};

pub(crate) fn page_frame(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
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
                    ui.set_max_width(860.0);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    add(ui);
                });
        });
}

pub(crate) fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(12.0);
    ui.label(egui::RichText::new(text).font(theme::display(16.0)));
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
                        .format("%-d %b, %H:%M")
                        .to_string(),
                )
            })
            .collect();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new("Karma & Activity").font(theme::display(22.0)));
            if !self.data.settings.game_mode {
                ui.label(
                    egui::RichText::new("Game mode is off. Turn it on in Settings to earn karma.")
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
                format!("LVL {}", k.level.level),
                theme::mono(12.0),
                p.karma,
            );
            painter.text(
                rect.left_top() + vec2(16.0, 30.0),
                Align2::LEFT_TOP,
                format!("{} karma", k.points),
                theme::display(22.0),
                p.text,
            );
            painter.text(
                rect.right_top() + vec2(-16.0, 38.0),
                Align2::RIGHT_TOP,
                format!("{} to level {}", k.level.next - k.points, k.level.level + 1),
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
                self.stat_tile(
                    ui,
                    "STREAK",
                    &format!("{} day{}", k.streak, if k.streak == 1 { "" } else { "s" }),
                    None,
                );
                self.stat_tile(
                    ui,
                    "TODAY",
                    &format!("{} / {}", k.today, karma::DAILY_GOAL),
                    Some(k.today as f32 / karma::DAILY_GOAL as f32),
                );
                self.stat_tile(
                    ui,
                    "LAST 7 DAYS",
                    &format!("{} / {}", k.week, karma::WEEKLY_GOAL),
                    Some(k.week as f32 / karma::WEEKLY_GOAL as f32),
                );
                self.stat_tile(ui, "COMPLETED", &k.completed.to_string(), None);
            });

            heading(ui, "Last seven days");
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
                format!("goal {}", karma::DAILY_GOAL),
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
                    day.format("%a").to_string(),
                    theme::body(11.0),
                    p.muted,
                );
            }

            heading(
                ui,
                &format!(
                    "Achievements  {} / {}",
                    achievements.iter().filter(|a| a.2).count(),
                    achievements.len()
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
                        a.title,
                        theme::semi(13.0),
                        if *unlocked { p.text } else { p.muted },
                    );
                    let description = widgets::fit(
                        painter,
                        a.description,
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
                            "Unlocked".to_string()
                        } else {
                            format!("{} / {}", (*value).min(a.target), a.target)
                        },
                        theme::mono(10.5),
                        if *unlocked { p.karma } else { p.muted },
                    );
                    response.on_hover_text(format!("{}: {}", a.category, a.description));
                }
            });

            heading(ui, "Recently completed");
            if recent.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Nothing completed yet. Tick a task to earn your first 10 karma.",
                    )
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
                    "created" => "Created",
                    "completed" => "Completed",
                    "uncompleted" => "Reopened",
                    "deleted" => "Deleted",
                    "updated" => "Updated",
                    "renamed" => "Renamed",
                    "moved" => "Moved",
                    "undo" => "Undid",
                    "redo" => "Redid",
                    other => other,
                };
                (
                    what.to_string(),
                    l.task_name.clone(),
                    l.field_changed.clone(),
                    l.timestamp
                        .with_timezone(&Local)
                        .format("%-d %b %Y, %H:%M")
                        .to_string(),
                )
            })
            .collect();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new("History Log").font(theme::display(22.0)));
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.history.can_undo(), egui::Button::new("Undo"))
                    .on_hover_text("Ctrl+Z")
                    .clicked()
                {
                    self.act(Action::Undo);
                }
                if ui
                    .add_enabled(self.history.can_redo(), egui::Button::new("Redo"))
                    .on_hover_text("Ctrl+Y")
                    .clicked()
                {
                    self.act(Action::Redo);
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{total} action{} recorded",
                        if total == 1 { "" } else { "s" }
                    ))
                    .color(p.muted),
                );
            });
            ui.add_space(6.0);
            if rows.is_empty() {
                ui.label(egui::RichText::new("Nothing has happened yet.").color(p.muted));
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
                    ui.label(if name.is_empty() {
                        "(no name)".to_string()
                    } else {
                        name
                    });
                    if !field.is_empty() {
                        ui.label(
                            egui::RichText::new(field)
                                .font(theme::body(12.0))
                                .color(p.muted),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(when)
                                .font(theme::body(12.0))
                                .color(p.muted),
                        )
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
                    .button(format!("Show more ({} older)", total - self.history_rows))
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
            ui.label(egui::RichText::new("Tags").font(theme::display(22.0)));
            ui.label(
                egui::RichText::new(
                    "Type @name in a task to tag it. Click a tag to see its tasks.",
                )
                .color(p.muted),
            );
            ui.add_space(6.0);
            if tags.is_empty() {
                ui.label(egui::RichText::new("No tags yet.").color(p.muted));
            }
            for (tag, count) in tags {
                ui.horizontal(|ui| {
                    if widgets::chip(ui, &format!("@{tag}"), p.p2, p.p2.gamma_multiply(0.14))
                        .clicked()
                    {
                        self.act(Action::Go(View::Tag(tag.clone())));
                    }
                    ui.label(egui::RichText::new(format!("{count} open")).color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::quiet_button(ui, &p, "Remove")
                            .on_hover_text("Remove this tag from all tasks")
                            .clicked()
                        {
                            self.act(Action::DeleteTag(tag.clone()));
                        }
                        if widgets::quiet_button(ui, &p, "Rename").clicked() {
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
        let data_dir = self.store.as_ref().map(|s| s.dir.display().to_string());
        let auto_compact = self.auto_compact();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new("Settings").font(theme::display(22.0)));

            heading(ui, "Appearance");
            let s = &mut self.data.settings;
            egui::Grid::new("settings-appearance")
                .num_columns(2)
                .spacing(vec2(24.0, 10.0))
                .show(ui, |ui| {
                    ui.label(t("Language"));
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
                        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Language"));
                    ui.end_row();
                    ui.label("Theme");
                    let current = if s.theme == "system" {
                        "Match the system"
                    } else {
                        THEMES
                            .iter()
                            .find(|t| t.id == s.theme)
                            .map(|t| t.name)
                            .unwrap_or("Dolisty Light")
                    };
                    egui::ComboBox::from_id_salt("theme")
                        .selected_text(current)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut s.theme,
                                "system".to_string(),
                                "Match the system",
                            );
                            for t in THEMES {
                                ui.selectable_value(&mut s.theme, t.id.to_string(), t.name);
                            }
                        })
                        .response
                        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Theme"));
                    ui.end_row();
                    for (label, dark) in [("Light theme", false), ("Dark theme", true)] {
                        ui.label(label);
                        let slot = if dark {
                            &mut s.last_dark_theme
                        } else {
                            &mut s.last_light_theme
                        };
                        let name = THEMES
                            .iter()
                            .find(|t| t.id == *slot)
                            .map(|t| t.name)
                            .unwrap_or("Dolisty");
                        let mut picked = None;
                        egui::ComboBox::from_id_salt(label)
                            .selected_text(name)
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                for t in THEMES.iter().filter(|t| t.pal.dark == dark) {
                                    if ui
                                        .selectable_value(slot, t.id.to_string(), t.name)
                                        .changed()
                                    {
                                        picked = Some(t.id.to_string());
                                    }
                                }
                            })
                            .response
                            .on_hover_text("Used by the light/dark switch and by Match the system")
                            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, label));
                        // Showing a theme of the same kind: switch to the new pick.
                        if let Some(id) = picked {
                            if s.theme != "system" && theme::is_dark(&s.theme) == dark {
                                s.theme = id;
                            }
                        }
                        ui.end_row();
                    }
                    ui.label("Text size");
                    ui.horizontal(|ui| {
                        for (id, label) in
                            [("small", "Small"), ("medium", "Medium"), ("large", "Large")]
                        {
                            ui.selectable_value(&mut s.font_size, id.to_string(), label);
                        }
                    });
                    ui.end_row();
                    ui.label("Layout");
                    ui.vertical(|ui| {
                        ui.checkbox(&mut s.compact_mode, "Compact mode");
                        let note = if auto_compact {
                            "On by itself right now: the window is small."
                        } else {
                            "Also switches on by itself while the window is small."
                        };
                        ui.label(
                            egui::RichText::new(note)
                                .font(theme::body(12.0))
                                .color(p.muted),
                        );
                    });
                    ui.end_row();
                    ui.label("Shortcuts");
                    ui.checkbox(&mut s.keyboard_hints, "Show keyboard hints on buttons");
                    ui.end_row();
                    ui.label("Motion");
                    ui.checkbox(&mut s.animations, "Animations");
                    ui.end_row();
                });

            heading(ui, "Game mode");
            ui.checkbox(
                &mut s.game_mode,
                "Earn karma, levels and achievements for completed tasks",
            );
            ui.checkbox(&mut s.sparkles, "Sparkle when a task is completed");

            heading(ui, "Preferences");
            egui::Grid::new("settings-preferences")
                .num_columns(2)
                .spacing(vec2(24.0, 10.0))
                .show(ui, |ui| {
                    ui.label("Default view");
                    ui.horizontal(|ui| {
                        for (id, label) in [
                            ("list", "List"),
                            ("board", "Board"),
                            ("calendar", "Calendar"),
                        ] {
                            ui.selectable_value(&mut s.default_view, id.to_string(), label);
                        }
                    });
                    ui.end_row();
                    ui.label("Default sort");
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
                        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Default sort"));
                    ui.end_row();
                    ui.label("Default grouping");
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
                            WidgetInfo::labeled(Role::ComboBox, true, "Default grouping")
                        });
                    ui.end_row();
                    ui.label("Week starts on");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut s.first_day_of_week, 1, "Monday");
                        ui.selectable_value(&mut s.first_day_of_week, 0, "Sunday");
                    });
                    ui.end_row();
                    ui.label("Deleting");
                    ui.checkbox(&mut s.confirm_delete, "Ask before deleting tasks");
                    ui.end_row();
                    ui.label("Reminders");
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
                                "off" => "Off",
                                "manual" => "Keep until I close it",
                                _ => "Close after 8 seconds",
                            })
                            .width(220.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut picked, "timeout", "Close after 8 seconds");
                                ui.selectable_value(&mut picked, "manual", "Keep until I close it");
                                ui.selectable_value(&mut picked, "off", "Off");
                            })
                            .response
                            .on_hover_text("A window in the corner of the screen when a task with a time comes due")
                            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Reminders"));
                        if picked != mode {
                            s.notifications = picked != "off";
                            if picked != "off" {
                                s.notification_mode = picked.to_string();
                            }
                        }
                        ui.checkbox(&mut s.notification_sound, "Play a sound with each reminder");
                        if ui.button("Show a test reminder").clicked() {
                            test_reminder = true;
                        }
                    });
                    ui.end_row();
                    ui.label("Sounds");
                    ui.checkbox(&mut s.completion_sound, "Play a sound when a task is completed");
                    ui.end_row();
                });

            heading(ui, "Auto export");
            ui.checkbox(&mut s.auto_export.enabled, "Write a backup file on a timer");
            if s.auto_export.enabled {
                ui.horizontal(|ui| {
                    ui.label("Every");
                    ui.add(
                        egui::DragValue::new(&mut s.auto_export.interval_minutes)
                            .range(1..=1440)
                            .suffix(" min"),
                    );
                    ui.checkbox(&mut s.auto_export.on_exit, "and when Dolisty closes");
                });
                ui.horizontal(|ui| {
                    ui.label(if s.auto_export.folder.is_empty() {
                        "No folder chosen".to_string()
                    } else {
                        s.auto_export.folder.clone()
                    });
                    if ui.button("Choose folder…").clicked() {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            s.auto_export.folder = folder.display().to_string();
                        }
                    }
                });
                if s.auto_export.folder.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            "Choose a folder to start. The file is dolisty_backup_auto.json.",
                        )
                        .color(p.muted),
                    );
                }
            }

            self.settings_more(ui);
            self.settings_assistant(ui);

            heading(ui, "Data");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Export JSON backup…").clicked() {
                    self.actions.push(Action::Export(Export::Json));
                }
                if ui
                    .button("Export CSV…")
                    .on_hover_text("Every task with its project, dates, notes and subtasks. Import reads it back.")
                    .clicked()
                {
                    self.actions.push(Action::Export(Export::Csv));
                }
                if ui
                    .button("Export text list…")
                    .on_hover_text("A dashed list, subtasks indented with tabs, one heading per project. Import reads it back, and it can be pasted into the add field.")
                    .clicked()
                {
                    self.actions.push(Action::Export(Export::Outline));
                }
                if ui
                    .button("Import…")
                    .on_hover_text("Dolisty and 2DoListy backups, Todoist and TickTick exports, CSV files from Microsoft To Do, Outlook and others, .ics to-do lists, and dashed or indented text lists (.txt, .md)")
                    .clicked()
                {
                    self.actions.push(Action::Import);
                }
                if data_dir.is_some() && ui.button("Open data folder").clicked() {
                    self.actions.push(Action::OpenDataFolder);
                }
            });
            match &data_dir {
                Some(dir) => ui.label(
                    egui::RichText::new(format!("Your data is stored on this computer in {dir}"))
                        .font(theme::body(12.0))
                        .color(p.muted),
                ),
                None => ui.label(
                    egui::RichText::new("Demo mode: nothing is saved.")
                        .font(theme::body(12.0))
                        .color(p.muted),
                ),
            };

            heading(ui, "Keyboard shortcuts");
            shortcut_table(ui, &p);

            heading(ui, "Danger zone");
            if ui
                .button(egui::RichText::new("Delete all data…").color(p.accent_text))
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
        });
        if self.data.settings != before {
            self.settings_changed();
        }
        if test_reminder {
            self.test_reminder();
        }
    }
}
