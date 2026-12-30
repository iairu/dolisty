//! The left column: search, the smart views, tags, projects in their groups,
//! and the links to karma, history and settings.

use super::app::{Action, App, Page, Prompt, TaskDrag};
use super::theme::{self, Pal};
use super::widgets;
use crate::core::model::DEFAULT_GROUP;
use crate::core::ops::View;
use crate::i18n::{t, tf};
use eframe::egui::accesskit::Role;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo,
};

#[derive(Clone, Copy)]
enum Glyph {
    Inbox,
    Today,
    Upcoming,
    Tag,
    Dot(Color32),
    Karma,
    History,
    Settings,
    Someday,
    Filter,
    Focus,
    Habits,
    Logbook,
    Trash,
    Stats,
    Templates,
    Integrations,
    Review,
    Profile,
}

fn paint_glyph(ui: &Ui, p: &Pal, glyph: Glyph, centre: egui::Pos2, colour: Color32) {
    let painter = ui.painter();
    let stroke = Stroke::new(1.5, colour);
    match glyph {
        Glyph::Inbox => {
            let r = Rect::from_center_size(centre, vec2(14.0, 11.0));
            painter.rect_stroke(r, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.line(
                vec![
                    pos2(r.left() + 1.0, r.center().y + 0.5),
                    pos2(r.left() + 4.5, r.center().y + 0.5),
                    pos2(r.center().x, r.bottom() - 3.0),
                    pos2(r.right() - 4.5, r.center().y + 0.5),
                    pos2(r.right() - 1.0, r.center().y + 0.5),
                ],
                stroke,
            );
        }
        Glyph::Today => {
            painter.circle_stroke(centre, 6.0, stroke);
            painter.circle_filled(centre, 2.5, colour);
        }
        Glyph::Upcoming => {
            let r = Rect::from_center_size(centre + vec2(0.0, 0.5), vec2(13.0, 12.0));
            painter.rect_stroke(r, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.hline(r.x_range(), r.top() + 4.0, stroke);
            for dx in [-3.0, 3.0] {
                painter.vline(centre.x + dx, (r.top() - 2.0)..=(r.top() + 1.5), stroke);
            }
        }
        Glyph::Tag => {
            painter.text(
                centre,
                Align2::CENTER_CENTER,
                "@",
                theme::mono(12.5),
                colour,
            );
        }
        Glyph::Dot(c) => {
            painter.circle_filled(centre, 4.5, c);
        }
        Glyph::Karma => {
            // A small EXP bar.
            let r = Rect::from_center_size(centre, vec2(14.0, 6.0));
            painter.rect_stroke(
                r,
                CornerRadius::same(3),
                Stroke::new(1.5, p.karma),
                StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_min_max(r.min, pos2(r.left() + 9.0, r.bottom())),
                CornerRadius::same(3),
                p.karma,
            );
        }
        Glyph::History => {
            for (i, w) in [12.0, 8.0, 12.0].into_iter().enumerate() {
                painter.hline(
                    (centre.x - 6.0)..=(centre.x - 6.0 + w),
                    centre.y - 4.5 + i as f32 * 4.5,
                    stroke,
                );
            }
        }
        Glyph::Settings => {
            painter.circle_stroke(centre, 5.5, stroke);
            painter.circle_filled(centre, 1.8, colour);
        }
        Glyph::Someday => {
            for dx in [-4.5, 0.0, 4.5] {
                painter.circle_filled(centre + vec2(dx, 0.0), 1.6, colour);
            }
        }
        Glyph::Filter => {
            painter.line(
                vec![
                    centre + vec2(-6.0, -5.0),
                    centre + vec2(6.0, -5.0),
                    centre + vec2(1.5, 0.5),
                    centre + vec2(1.5, 5.0),
                    centre + vec2(-1.5, 6.0),
                    centre + vec2(-1.5, 0.5),
                    centre + vec2(-6.0, -5.0),
                ],
                stroke,
            );
        }
        Glyph::Focus => {
            painter.circle_stroke(centre, 6.0, stroke);
            painter.line_segment([centre, centre + vec2(0.0, -4.0)], stroke);
            painter.line_segment([centre, centre + vec2(3.0, 0.0)], stroke);
        }
        Glyph::Habits => {
            for (dx, dy) in [(-3.2, -3.2), (3.2, -3.2), (-3.2, 3.2), (3.2, 3.2)] {
                painter.rect_filled(
                    Rect::from_center_size(centre + vec2(dx, dy), vec2(4.5, 4.5)),
                    CornerRadius::same(1),
                    colour,
                );
            }
        }
        Glyph::Logbook => {
            painter.line(
                vec![
                    centre + vec2(-5.5, 0.0),
                    centre + vec2(-1.5, 4.0),
                    centre + vec2(5.5, -4.5),
                ],
                stroke,
            );
        }
        Glyph::Trash => {
            // A bin: lid, body narrowing to the bottom.
            painter.hline((centre.x - 5.5)..=(centre.x + 5.5), centre.y - 4.0, stroke);
            painter.hline((centre.x - 1.5)..=(centre.x + 1.5), centre.y - 5.8, stroke);
            painter.line(
                vec![
                    centre + vec2(-4.2, -4.0),
                    centre + vec2(-3.2, 5.5),
                    centre + vec2(3.2, 5.5),
                    centre + vec2(4.2, -4.0),
                ],
                stroke,
            );
        }
        Glyph::Stats => {
            for (i, h) in [5.0, 9.0, 12.0].into_iter().enumerate() {
                let x = centre.x - 5.0 + i as f32 * 5.0;
                painter.vline(
                    x,
                    (centre.y + 6.0 - h)..=(centre.y + 6.0),
                    Stroke::new(2.5, colour),
                );
            }
        }
        Glyph::Integrations => {
            // A plug: two prongs over a rounded body and its cord.
            let body = Rect::from_center_size(centre + vec2(0.0, -0.5), vec2(10.0, 7.0));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
            for dx in [-2.5, 2.5] {
                painter.vline(centre.x + dx, (body.top() - 3.5)..=body.top(), stroke);
            }
            painter.vline(centre.x, body.bottom()..=(body.bottom() + 3.5), stroke);
        }
        Glyph::Review => {
            // A clipboard with a tick.
            let r = Rect::from_center_size(centre + vec2(0.0, 0.5), vec2(11.0, 13.0));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.hline((r.center().x - 2.5)..=(r.center().x + 2.5), r.top(), Stroke::new(2.5, colour));
            painter.line(
                vec![
                    centre + vec2(-2.8, 1.0),
                    centre + vec2(-0.6, 3.2),
                    centre + vec2(3.0, -1.2),
                ],
                stroke,
            );
        }
        Glyph::Profile => {
            // Two overlapping cards, one of them filled in.
            let back = Rect::from_center_size(centre + vec2(-2.0, -2.0), vec2(9.0, 9.0));
            let front = Rect::from_center_size(centre + vec2(2.0, 2.0), vec2(9.0, 9.0));
            painter.rect_stroke(back, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.rect_filled(front, CornerRadius::same(2), colour);
        }
        Glyph::Templates => {
            let r = Rect::from_center_size(centre + vec2(1.5, 1.5), vec2(10.0, 10.0));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line(
                vec![
                    r.left_top() + vec2(-3.0, 0.0),
                    r.left_top() + vec2(-3.0, -3.0),
                    r.right_top() + vec2(-3.0, -3.0),
                ],
                stroke,
            );
        }
    }
}

impl App {
    fn integrations_row(&mut self, ui: &mut Ui) {
        if self
            .nav_row(
                ui,
                t("Integrations"),
                Glyph::Integrations,
                None,
                None,
                self.page == Page::Integrations,
                0.0,
            )
            .clicked()
        {
            self.act(Action::GoPage(Page::Integrations));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn nav_row(
        &self,
        ui: &mut Ui,
        label: &str,
        glyph: Glyph,
        count: Option<usize>,
        keys: Option<&str>,
        active: bool,
        indent: f32,
    ) -> Response {
        let p = self.pal;
        let height = if self.compact() { 28.0 } else { 34.0 };
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        let name = label.to_string();
        response.widget_info(move || WidgetInfo::selected(Role::Button, true, active, &name));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let dropping = response.dnd_hover_payload::<TaskDrag>().is_some();
        let painter = ui.painter();
        if active {
            painter.rect_filled(
                rect,
                CornerRadius::same(7),
                p.accent.gamma_multiply(if p.dark { 0.22 } else { 0.12 }),
            );
        } else if response.hovered() || dropping {
            painter.rect_filled(rect, CornerRadius::same(7), p.hover);
        }
        if dropping {
            painter.rect_stroke(
                rect,
                CornerRadius::same(7),
                Stroke::new(1.5, p.accent),
                StrokeKind::Inside,
            );
        }
        let colour = if active { p.accent_text } else { p.text };
        let mut x = rect.left() + 10.0 + indent;
        paint_glyph(
            ui,
            &p,
            glyph,
            pos2(x + 7.0, rect.center().y),
            if active { p.accent_text } else { p.muted },
        );
        x += 22.0;
        let mut right = rect.right() - 8.0;
        let painter = ui.painter();
        if let Some(n) = count.filter(|n| *n > 0) {
            let r = painter.text(
                pos2(right, rect.center().y),
                Align2::RIGHT_CENTER,
                n.to_string(),
                theme::body(12.0),
                p.muted,
            );
            right = r.left() - 8.0;
        }
        if let Some(keys) = keys.filter(|_| self.hints()) {
            let galley = painter.layout_no_wrap(keys.to_string(), theme::mono(9.5), p.muted);
            let cap = Rect::from_min_size(
                pos2(right - galley.size().x - 8.0, rect.center().y - 8.0),
                galley.size() + vec2(8.0, 4.0),
            );
            painter.rect(
                cap,
                CornerRadius::same(4),
                p.bg,
                Stroke::new(1.0, p.line),
                StrokeKind::Inside,
            );
            painter.galley(cap.min + vec2(4.0, 2.0), galley, p.muted);
            right = cap.left() - 6.0;
        }
        let font = if active {
            theme::semi(13.5)
        } else {
            theme::body(13.5)
        };
        let galley = widgets::fit(painter, label, font, colour, right - x, false);
        painter.galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            colour,
        );
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// "Archived projects": folded until clicked, then each archived
    /// project, to open, bring back or delete.
    fn sidebar_archived(&mut self, ui: &mut Ui, on_tasks: bool) {
        let p = self.pal;
        let archived: Vec<(String, String, Color32)> = self
            .data
            .archived_projects()
            .into_iter()
            .map(|pr| {
                (
                    pr.id.clone(),
                    pr.name.clone(),
                    theme::parse_hex(&pr.color).unwrap_or(p.muted),
                )
            })
            .collect();
        if archived.is_empty() {
            return;
        }
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        let label = t("Archived projects");
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        let painter = ui.painter();
        if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(6), p.hover);
        }
        widgets::paint_arrow(
            painter,
            pos2(rect.left() + 13.0, rect.center().y),
            !self.show_archived,
            p.muted,
        );
        painter.text(
            pos2(rect.left() + 26.0, rect.center().y),
            Align2::LEFT_CENTER,
            label.to_uppercase(),
            theme::semi(11.0),
            p.muted,
        );
        painter.text(
            pos2(rect.right() - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            archived.len().to_string(),
            theme::body(11.5),
            p.muted,
        );
        if response.clicked() {
            self.show_archived = !self.show_archived;
        }
        if !self.show_archived {
            return;
        }
        for (id, name, colour) in archived {
            let active = on_tasks && self.view == View::Project(id.clone());
            let response = self.nav_row(
                ui,
                &name,
                Glyph::Dot(colour.gamma_multiply(0.5)),
                None,
                None,
                active,
                14.0,
            );
            if response.clicked() {
                self.act(Action::Go(View::Project(id.clone())));
            }
            response.context_menu(|ui| {
                if ui.button(t("Unarchive project")).clicked() {
                    self.act(Action::ArchiveProject(id.clone(), false));
                    ui.close();
                }
                ui.separator();
                if ui.button(t("Delete project")).clicked() {
                    self.act(Action::AskDeleteProject(id.clone()));
                    ui.close();
                }
            });
        }
    }

    fn section_label(&self, ui: &mut Ui, text: &str) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(text)
                    .font(theme::mono(10.5))
                    .color(self.pal.muted),
            );
        });
        ui.add_space(2.0);
    }

    fn sidebar_filters(&mut self, ui: &mut Ui, on_tasks: bool) {
        let p = self.pal;
        let today = self.today();
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(t("FILTERS"))
                    .font(theme::mono(10.5))
                    .color(p.muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::quiet_button(ui, &p, t("+ Filter"))
                    .on_hover_text(t("A list of the tasks that match a query"))
                    .clicked()
                {
                    self.act(Action::EditFilter(None));
                }
            });
        });
        let mut filters: Vec<(String, String, Color32)> = self
            .data
            .filters
            .iter()
            .map(|f| {
                (
                    f.id.clone(),
                    f.name.clone(),
                    theme::parse_hex(&f.color).unwrap_or(p.p3),
                )
            })
            .collect();
        filters.sort_by_key(|f| {
            self.data
                .filters
                .iter()
                .position(|x| x.id == f.0)
                .unwrap_or(0)
        });
        for (id, name, _colour) in filters {
            let view = View::Filter(id.clone());
            let count = self.data.count(&view, today);
            let active = on_tasks && self.view == view;
            let response = self.nav_row(ui, &name, Glyph::Filter, Some(count), None, active, 0.0);
            if response.clicked() {
                self.act(Action::Go(view));
            }
            response.context_menu(|ui| {
                if ui.button(t("Edit filter")).clicked() {
                    self.act(Action::EditFilter(Some(id.clone())));
                    ui.close();
                }
                if ui.button(t("Delete filter")).clicked() {
                    self.act(Action::DeleteFilter(id.clone()));
                    ui.close();
                }
            });
        }
    }

    pub(crate) fn sidebar(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        ui.spacing_mut().item_spacing.y = 2.0;

        // The lockup lives in the title bar; without one it sits here.
        if !self.chrome {
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                widgets::paint_mark(
                    ui.painter(),
                    rect.translate(vec2(0.0, -3.0)),
                    p.accent,
                    p.accent,
                    false,
                );
                let mut job = LayoutJob::default();
                job.append("do", 0.0, TextFormat::simple(theme::display(21.0), p.text));
                job.append("listy", 0.0, TextFormat::simple(theme::body(21.0), p.text));
                ui.label(job);
            });
            ui.add_space(8.0);
        }

        let search = ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text(t("Search"))
                .desired_width(f32::INFINITY)
                .id(egui::Id::unique("search-input")),
        );
        if self.focus_search {
            search.request_focus();
            self.focus_search = false;
        }
        if search.changed() {
            if self.search.trim().is_empty() {
                self.act(Action::Go(View::Inbox));
            } else {
                self.view = View::Search(self.search.clone());
                self.page = Page::Tasks;
            }
        }
        ui.add_space(8.0);
        self.update_note(ui);

        egui::Panel::bottom("sidebar-foot")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(if self.has_backdrop() {
                        // The picture shows through.
                        Color32::TRANSPARENT
                    } else {
                        p.sidebar
                    })
                    .inner_margin(egui::Margin {
                        left: 0,
                        right: 0,
                        top: 6,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    ui.max_rect().top() - 3.0,
                    p.line_stroke(),
                );
                if self.data.settings.profiles.len() > 1 {
                    let name = self
                        .profile_list()
                        .into_iter()
                        .find(|(_, _, active)| *active)
                        .map(|(_, name, _)| tf!("Profile: {name}", name = name))
                        .unwrap_or_default();
                    let row = self.nav_row(ui, &name, Glyph::Profile, None, None, false, 0.0);
                    self.profile_menu(&row);
                }
                if self.data.settings.game_mode
                    && self
                        .nav_row(
                            ui,
                            t("Karma & Activity"),
                            Glyph::Karma,
                            None,
                            self.keys_of("karma").as_deref(),
                            self.page == Page::Karma,
                            0.0,
                        )
                        .clicked()
                {
                    self.act(Action::GoPage(Page::Karma));
                }
                if self
                    .nav_row(
                        ui,
                        t("History Log"),
                        Glyph::History,
                        None,
                        self.keys_of("history").as_deref(),
                        self.page == Page::History,
                        0.0,
                    )
                    .clicked()
                {
                    self.act(Action::GoPage(Page::History));
                }
                // In the narrow drawer it sits with the other pages, to
                // leave room for the projects.
                if !self.narrow() {
                    self.integrations_row(ui);
                }
                if self
                    .nav_row(
                        ui,
                        t("Settings"),
                        Glyph::Settings,
                        None,
                        self.keys_of("settings").as_deref(),
                        self.page == Page::Settings,
                        0.0,
                    )
                    .clicked()
                {
                    self.act(Action::GoPage(Page::Settings));
                }
            });

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let on_tasks = self.page == Page::Tasks;
                let counts = self.data.counts(today);
                for (label, glyph, view, keys) in [
                    (t("Inbox"), Glyph::Inbox, View::Inbox, "inbox"),
                    (t("Today"), Glyph::Today, View::Today, "today"),
                    (t("Upcoming"), Glyph::Upcoming, View::Upcoming, "upcoming"),
                ] {
                    let keys = self.keys_of(keys);
                    let count = match view {
                        View::Inbox => counts.inbox,
                        View::Today => counts.today,
                        _ => counts.upcoming,
                    };
                    let active = on_tasks && self.view == view;
                    let response =
                        self.nav_row(ui, label, glyph, Some(count), keys.as_deref(), active, 0.0);
                    if response.clicked() {
                        self.act(Action::Go(view.clone()));
                    }
                    // Dropping a task on Inbox or Today files it there.
                    if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                        match view {
                            View::Inbox => self.act(Action::Move(vec![drag.0.clone()], None, None)),
                            View::Today => self.act(Action::Due(vec![drag.0.clone()], Some(today))),
                            _ => {}
                        }
                    }
                }

                {
                    let active = on_tasks && self.view == View::Someday;
                    let response = self.nav_row(
                        ui,
                        t("Someday"),
                        Glyph::Someday,
                        Some(counts.someday),
                        None,
                        active,
                        0.0,
                    );
                    if response.clicked() {
                        self.act(Action::Go(View::Someday));
                    }
                    if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                        self.act(Action::Someday(vec![drag.0.clone()], true));
                    }
                }

                self.sidebar_filters(ui, on_tasks);

                let tags = self.data.tags();
                if !tags.is_empty() {
                    self.section_label(ui, t("TAGS"));
                    for (tag, count) in tags {
                        let active = on_tasks && self.view == View::Tag(tag.clone());
                        let response =
                            self.nav_row(ui, &tag, Glyph::Tag, Some(count), None, active, 0.0);
                        if response.clicked() {
                            self.act(Action::Go(View::Tag(tag.clone())));
                        }
                        response.context_menu(|ui| {
                            if ui.button(t("Rename tag")).clicked() {
                                self.act(Action::Ask(Prompt::RenameTag(tag.clone()), tag.clone()));
                                ui.close();
                            }
                            if ui.button(t("Remove tag from all tasks")).clicked() {
                                self.act(Action::DeleteTag(tag.clone()));
                                ui.close();
                            }
                        });
                    }
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(t("PROJECTS"))
                            .font(theme::mono(10.5))
                            .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::quiet_button(ui, &p, t("+ Project"))
                            .on_hover_text(self.with_keys(t("New project (C P)"), "new-project"))
                            .clicked()
                        {
                            self.act(Action::Ask(
                                Prompt::NewProject(DEFAULT_GROUP.into()),
                                String::new(),
                            ));
                        }
                        if widgets::quiet_button(ui, &p, t("+ Group"))
                            .on_hover_text(self.with_keys(t("New project group (C G)"), "new-group"))
                            .clicked()
                        {
                            self.act(Action::Ask(Prompt::NewGroup, String::new()));
                        }
                    });
                });

                let groups: Vec<(String, String, bool)> = self
                    .data
                    .groups_sorted()
                    .into_iter()
                    .map(|g| (g.id.clone(), g.name.clone(), g.is_collapsed))
                    .collect();
                for (group_id, group_name, collapsed) in groups {
                    let projects: Vec<(String, String, Color32, usize)> = self
                        .data
                        .projects_in(&group_id)
                        .into_iter()
                        .map(|pr| {
                            (
                                pr.id.clone(),
                                pr.name.clone(),
                                theme::parse_hex(&pr.color).unwrap_or(p.muted),
                                counts.projects.get(&pr.id).copied().unwrap_or(0),
                            )
                        })
                        .collect();
                    let total: usize = projects.iter().map(|x| x.3).sum();
                    // The group header: click to fold, right-click to manage.
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                    let header = tf!("{name} group", name = group_name);
                    response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &header));
                    let painter = ui.painter();
                    if response.hovered() {
                        painter.rect_filled(rect, CornerRadius::same(6), p.hover);
                    }
                    widgets::paint_arrow(
                        painter,
                        pos2(rect.left() + 13.0, rect.center().y),
                        collapsed,
                        p.muted,
                    );
                    painter.text(
                        pos2(rect.left() + 26.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        group_name.to_uppercase(),
                        theme::semi(11.0),
                        p.muted,
                    );
                    if total > 0 {
                        painter.text(
                            pos2(rect.right() - 8.0, rect.center().y),
                            Align2::RIGHT_CENTER,
                            total.to_string(),
                            theme::body(11.5),
                            p.muted,
                        );
                    }
                    if response.clicked() {
                        self.act(Action::ToggleGroup(group_id.clone()));
                    }
                    response.context_menu(|ui| {
                        if ui.button(t("New project here")).clicked() {
                            self.act(Action::Ask(
                                Prompt::NewProject(group_id.clone()),
                                String::new(),
                            ));
                            ui.close();
                        }
                        if ui.button(t("Rename group")).clicked() {
                            self.act(Action::Ask(
                                Prompt::RenameGroup(group_id.clone()),
                                group_name.clone(),
                            ));
                            ui.close();
                        }
                        if group_id != DEFAULT_GROUP
                            && ui
                                .button(t("Delete group"))
                                .on_hover_text(t("Its projects move to Default"))
                                .clicked()
                        {
                            self.act(Action::DeleteGroup(group_id.clone()));
                            ui.close();
                        }
                    });
                    if collapsed {
                        continue;
                    }
                    if projects.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(26.0);
                            ui.label(
                                egui::RichText::new(t("No projects yet"))
                                    .font(theme::body(12.0))
                                    .color(p.muted),
                            );
                        });
                    }
                    for (id, name, colour, count) in projects {
                        let active = on_tasks && self.view == View::Project(id.clone());
                        let response = self.nav_row(
                            ui,
                            &name,
                            Glyph::Dot(colour),
                            Some(count),
                            None,
                            active,
                            14.0,
                        );
                        if response.clicked() {
                            self.act(Action::Go(View::Project(id.clone())));
                        }
                        if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                            self.act(Action::Move(vec![drag.0.clone()], Some(id.clone()), None));
                        }
                        response.context_menu(|ui| {
                            if ui.button(t("Rename project")).clicked() {
                                self.act(Action::Ask(
                                    Prompt::RenameProject(id.clone()),
                                    name.clone(),
                                ));
                                ui.close();
                            }
                            ui.menu_button(t("Color"), |ui| {
                                if let Some(hex) = colour_grid(ui, &p, colour) {
                                    self.checkpoint(t("Change project color"));
                                    self.data.recolour_project(&id, hex);
                                    self.settings_changed();
                                    ui.close();
                                }
                            });
                            if ui.button(t("Add section")).clicked() {
                                self.act(Action::Ask(
                                    Prompt::NewSection(id.clone()),
                                    String::new(),
                                ));
                                ui.close();
                            }
                            ui.menu_button(t("Move to group"), |ui| {
                                let groups: Vec<(String, String)> = self
                                    .data
                                    .groups_sorted()
                                    .into_iter()
                                    .map(|g| (g.id.clone(), g.name.clone()))
                                    .collect();
                                for (gid, gname) in groups {
                                    if ui.button(gname).clicked() {
                                        self.checkpoint(t("Move project"));
                                        if let Some(pr) =
                                            self.data.projects.iter_mut().find(|pr| pr.id == id)
                                        {
                                            pr.parent_id = Some(gid);
                                        }
                                        self.settings_changed();
                                        ui.close();
                                    }
                                }
                            });
                            if ui.button(t("Save as template")).clicked() {
                                self.act(Action::SaveTemplate(None, Some(id.clone())));
                                ui.close();
                            }
                            let share_label = if self.is_shared(&id) {
                                t("Sharing…")
                            } else {
                                t("Share project…")
                            };
                            if ui.button(share_label).clicked() {
                                self.open_share(&id);
                                ui.close();
                            }
                            if ui
                                .button(t("Archive project"))
                                .on_hover_text(t(
                                    "Put it away: out of the sidebar and the other lists",
                                ))
                                .clicked()
                            {
                                self.act(Action::ArchiveProject(id.clone(), true));
                                ui.close();
                            }
                            ui.separator();
                            if ui.button(t("Delete project")).clicked() {
                                self.act(Action::AskDeleteProject(id.clone()));
                                ui.close();
                            }
                        });
                    }
                }
                self.sidebar_archived(ui, on_tasks);
                self.section_label(ui, t("PLAN"));
                let focus_label = self.focus_badge().unwrap_or_else(|| t("Focus").into());
                let review_label = if crate::core::review::due(&self.data, self.today()) {
                    format!("{} •", t("Weekly review"))
                } else {
                    t("Weekly review").to_string()
                };
                for (label, glyph, page) in [
                    (focus_label.as_str(), Glyph::Focus, Page::Focus),
                    (review_label.as_str(), Glyph::Review, Page::Review),
                    (t("Habits"), Glyph::Habits, Page::Habits),
                    (t("Logbook"), Glyph::Logbook, Page::Logbook),
                    (t("Trash"), Glyph::Trash, Page::Trash),
                    (t("Statistics"), Glyph::Stats, Page::Stats),
                    (t("Templates"), Glyph::Templates, Page::Templates),
                ] {
                    if self
                        .nav_row(ui, label, glyph, None, None, self.page == page, 0.0)
                        .clicked()
                    {
                        self.act(Action::GoPage(page));
                    }
                }
                if self.narrow() {
                    self.integrations_row(ui);
                }
                ui.add_space(12.0);
            });
    }
}

/// The 5 × 4 grid of project colours. Returns the one clicked.
fn colour_grid(ui: &mut Ui, p: &Pal, current: Color32) -> Option<&'static str> {
    let mut picked = None;
    let size = 26.0;
    let gap = 6.0;
    for row in crate::core::model::PROJECT_COLOURS.chunks(5) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for hex in row {
                let colour = theme::parse_hex(hex).unwrap_or(p.muted);
                let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                let label = hex.to_string();
                response.widget_info(move || {
                    egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &label)
                });
                let painter = ui.painter();
                let radius = if response.hovered() {
                    size / 2.0
                } else {
                    size / 2.0 - 2.0
                };
                painter.circle_filled(rect.center(), radius, colour);
                if colour == current {
                    painter.circle_stroke(
                        rect.center(),
                        size / 2.0 - 7.0,
                        Stroke::new(2.0, Color32::WHITE),
                    );
                }
                if response.clicked() {
                    picked = Some(*hex);
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
    picked
}
