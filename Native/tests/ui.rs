//! Drives the real window code through its accessibility tree: the sidebar,
//! the three task views, the task details, the dialogs and the pages.

use chrono::NaiveDate;
use dolisty::core::model::AppData;
use dolisty::core::ops::View;
use dolisty::core::store::Store;
use dolisty::ui::app::{Action, Dialog, Layout, Mode};
use dolisty::ui::{demo, theme, App, Page};
use eframe::egui;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn noon() -> chrono::NaiveDateTime {
    // A Monday.
    NaiveDate::from_ymd_opt(2026, 12, 7)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap()
}

struct T {
    h: Harness<'static, App>,
}

fn harness(app: App) -> T {
    harness_sized(app, 1240.0, 800.0)
}

fn harness_sized(app: App, width: f32, height: f32) -> T {
    let mut fonts = false;
    let mut h = Harness::builder()
        .with_size((width, height))
        .with_max_steps(40)
        .build_ui_state(
            move |ui, app: &mut App| {
                if !fonts {
                    theme::install_fonts(ui.ctx());
                    fonts = true;
                }
                app.draw(ui)
            },
            app,
        );
    h.run_steps(4);
    T { h }
}

fn demo_app() -> App {
    let mut app = App::new(demo::data(noon()), None);
    app.fixed_now = Some(noon());
    app.data.settings.theme = "light".into();
    app.view = View::Today;
    app
}

fn start() -> T {
    harness(demo_app())
}

/// A phone-sized window.
fn start_narrow() -> T {
    harness_sized(demo_app(), 420.0, 760.0)
}

impl T {
    fn app(&mut self) -> &mut App {
        self.h.state_mut()
    }
    fn steps(&mut self) {
        self.h.run_steps(4);
    }
    fn click(&mut self, label: &str) {
        self.h.get_by_label(label).click();
        self.steps();
    }
    fn click_first(&mut self, label: &str) {
        self.h
            .get_all_by_label(label)
            .next()
            .unwrap_or_else(|| panic!("no control labelled {label}"))
            .click();
        self.steps();
    }
    fn tick(&mut self, title: &str) {
        self.h
            .get_by_role_and_label(Role::CheckBox, &format!("Complete {title}"))
            .click();
        self.steps();
    }
    fn has(&self, label: &str) -> bool {
        self.h.query_all_by_label(label).next().is_some()
    }
    fn has_text(&self, text: &str) -> bool {
        self.h.query_all_by_label_contains(text).next().is_some()
    }
    fn task(&mut self, title: &str) -> dolisty::core::model::Task {
        self.app()
            .data
            .tasks
            .iter()
            .find(|t| t.title == title)
            .unwrap_or_else(|| panic!("no task {title}"))
            .clone()
    }
    fn type_into_quick_add(&mut self, text: &str) {
        self.app().focus_quick = true;
        self.steps();
        self.h
            .get_by(|n| n.is_focused() && n.role() == Role::TextInput)
            .type_text(text);
        self.steps();
        self.h.key_press(egui::Key::Enter);
        self.steps();
    }
}

#[test]
fn today_lists_overdue_and_today_with_subtasks() {
    let t = start();
    assert!(t.has("Overdue"));
    assert!(t.has("Reply to Mira about the venue"));
    assert!(t.has("Finish the brand book"));
    assert!(
        t.has("Pick the final red"),
        "open subtasks show under their parent"
    );
    assert!(
        !t.has("Pay electricity bill"),
        "tomorrow's task is not in Today"
    );
}

#[test]
fn sidebar_moves_between_views_and_pages() {
    // Tall enough for every project above the sidebar's foot.
    let mut t = harness_sized(demo_app(), 1240.0, 900.0);
    t.click("Inbox");
    assert_eq!(t.app().view, View::Inbox);
    assert!(t.has("Buy oat milk"));
    t.click("Upcoming");
    assert!(t.has("Pay electricity bill"));
    t.click("Launch");
    assert!(matches!(t.app().view, View::Project(_)));
    assert!(t.has("Windows installer"));
    t.click("design");
    assert_eq!(t.app().view, View::Tag("design".into()));
    assert!(t.has("App icon in three sizes"));
    for (label, page) in [
        ("Karma & Activity", Page::Karma),
        ("History Log", Page::History),
        ("Integrations", Page::Integrations),
        ("Settings", Page::Settings),
    ] {
        t.click_first(label);
        assert_eq!(t.app().page, page);
    }
    t.click("Today");
    assert_eq!(t.app().page, Page::Tasks);
}

#[test]
fn quick_add_understands_what_is_typed() {
    let mut t = start();
    t.type_into_quick_add("Call the plumber tomorrow 9am p1 #Home @calls");
    let task = t.task("Call the plumber");
    assert_eq!(task.priority, 1);
    assert_eq!(task.due_date, NaiveDate::from_ymd_opt(2026, 12, 8));
    assert_eq!(task.due_time.as_deref(), Some("09:00"));
    assert_eq!(task.tags, vec!["calls".to_string()]);
    let project = task.project_id.clone();
    assert_eq!(t.app().data.project_name(project.as_deref()), "Home");
    assert!(t.app().quick.is_empty());
}

#[test]
fn quick_add_lands_in_the_open_view() {
    let mut t = start();
    t.type_into_quick_add("Stretch");
    assert_eq!(
        t.task("Stretch").due_date,
        Some(noon().date()),
        "added from Today, so due today"
    );
    assert!(t.has("Stretch"));
}

#[test]
fn ticking_a_task_earns_karma_and_undo_brings_it_back() {
    let mut t = start();
    let before = t
        .app()
        .data
        .action_logs
        .iter()
        .filter(|l| l.action_type == "completed")
        .count();
    let karma_before = dolisty::core::karma::karma(&t.app().data, noon().date()).points;
    t.tick("Buy oat milk");
    assert_eq!(
        dolisty::core::karma::karma(&t.app().data, noon().date()).points,
        karma_before + 10
    );
    assert!(t.task("Buy oat milk").is_checked);
    assert_eq!(
        t.app()
            .data
            .action_logs
            .iter()
            .filter(|l| l.action_type == "completed")
            .count(),
        before + 1
    );
    assert!(!t.has("Buy oat milk"), "completed tasks leave the list");
    t.app().act(Action::Undo);
    t.steps();
    assert!(!t.task("Buy oat milk").is_checked);
    assert!(t.has("Buy oat milk"));
}

#[test]
fn ticking_a_repeating_task_makes_the_next_one() {
    let mut t = start();
    t.tick("Water the plants");
    let all: Vec<_> = t
        .app()
        .data
        .tasks
        .iter()
        .filter(|x| x.title == "Water the plants")
        .cloned()
        .collect();
    assert_eq!(all.len(), 2);
    let next = all.iter().find(|x| !x.is_checked).expect("follow-up");
    assert_eq!(next.due_date, NaiveDate::from_ymd_opt(2026, 12, 10));
}

#[test]
fn a_row_opens_the_details_and_edits_stick() {
    let mut t = start();
    t.click("Finish the brand book");
    assert!(t.app().detail.is_some());
    assert!(t.has_text("Subtasks"));
    t.click("P3");
    assert_eq!(t.task("Finish the brand book").priority, 3);
    assert!(
        t.has_text("Write the voice chapter"),
        "subtasks show without switching tabs"
    );
    t.click("Close");
    assert!(t.app().detail.is_none());
}

#[test]
fn deleting_asks_first_and_takes_the_subtasks_along() {
    let mut t = start();
    let id = t.task("Finish the brand book").id;
    let count = t.app().data.tasks.len();
    t.app().act(Action::AskDelete(vec![id]));
    t.steps();
    assert!(t.has_text("3 subtasks will be deleted too"));
    assert_eq!(
        t.app().data.tasks.len(),
        count,
        "nothing is deleted before the answer"
    );
    t.click("Delete");
    assert_eq!(t.app().data.tasks.len(), count - 4);
    t.app().act(Action::Undo);
    t.steps();
    assert_eq!(t.app().data.tasks.len(), count);
}

#[test]
fn board_and_calendar_show_the_same_tasks() {
    let mut t = start();
    t.click("Board");
    assert_eq!(t.app().mode, Mode::Board);
    assert!(t.has("Overdue"));
    assert!(t.has("Book dentist appointment"));
    t.tick("Book dentist appointment");
    assert!(t.task("Book dentist appointment").is_checked);
    t.click("Upcoming");
    t.click("Calendar");
    assert_eq!(t.app().mode, Mode::Calendar);
    assert!(t.has_text("December 2026"));
    assert!(t.has_text("Pay electricity bill"));
    t.click("Week");
    assert!(t.app().week_view);
}

#[test]
fn search_finds_tasks_everywhere() {
    let mut t = start();
    t.app().search = "installer".into();
    t.app().view = View::Search("installer".into());
    t.steps();
    assert!(t.has("Windows installer"));
    assert!(!t.has("Buy oat milk"));
}

#[test]
fn every_page_draws_in_every_theme() {
    for theme in theme::THEMES.iter().map(|t| t.id) {
        let mut t = start();
        t.app().data.settings.theme = theme.into();
        for page in [
            Page::Tasks,
            Page::Karma,
            Page::History,
            Page::Labels,
            Page::Settings,
            Page::Integrations,
        ] {
            t.app().page = page;
            t.steps();
        }
        t.app().page = Page::Tasks;
        for mode in [Mode::List, Mode::Board, Mode::Calendar] {
            t.app().mode = mode;
            t.steps();
        }
        let id = t.task("Finish the brand book").id;
        t.app().open_detail(&id);
        t.steps();
    }
}

#[test]
fn an_empty_start_explains_itself() {
    let mut app = App::new(AppData::default(), None);
    app.fixed_now = Some(noon());
    let t = harness(app);
    assert!(t.has("Inbox"));
    assert!(
        t.has_text("The Inbox is empty"),
        "the empty state has words"
    );
}

#[test]
fn changes_are_saved_and_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let (data, note) = store.load();
    assert!(note.is_none());
    let mut app = App::new(data, Some(store));
    app.fixed_now = Some(noon());
    let mut t = harness(app);
    t.type_into_quick_add("Remember me p2");
    t.app().shutdown();
    let (again, note) = Store::new(dir.path().to_path_buf()).load();
    assert!(note.is_none());
    let task = again
        .tasks
        .iter()
        .find(|x| x.title == "Remember me")
        .expect("saved task");
    assert_eq!(task.priority, 2);
}

#[test]
fn a_backup_from_the_old_app_imports() {
    let old = r##"{"tasks":[{"id":"a1","title":"From the old app","notes":"","isChecked":false,"priority":2,"isRecurring":false,"dueDate":"2026-12-09T23:00:00.000Z","kanbanOrder":1,"createdDate":"2026-11-01T10:00:00.000Z","projectId":"p1","tags":["old"],"attachments":[],"comments":[],"updatedAt":"2026-11-01T10:00:00.000Z"}],"projects":[{"id":"p1","name":"Legacy","color":"#DB4035","viewStyle":"list","groupBy":"default","sortBy":"default","showCompleted":false,"order":0,"projectGroup":"default"}],"projectGroups":[],"sections":[],"actionLogs":[]}"##;
    let mut t = start();
    t.app().import_text(old);
    t.steps();
    let task = t.task("From the old app");
    assert_eq!(task.priority, 2);
    assert!(task.due_date.is_some());
    assert!(t.has("Legacy"), "the imported project is in the sidebar");
}

#[test]
fn the_title_bar_buttons_drive_the_window() {
    use egui::ViewportCommand as C;
    let mut t = start();
    assert!(t.has("Dolisty title bar"));
    t.click("Minimize window");
    t.click("Maximize window");
    t.click("Close window");
    assert_eq!(
        t.app().window_cmd,
        vec![C::Minimized(true), C::Maximized(true), C::Close]
    );
    // Once maximised the middle button puts the window back.
    t.app().window_cmd.clear();
    t.app().maximized = true;
    t.steps();
    t.click("Restore window");
    assert_eq!(t.app().window_cmd, vec![C::Maximized(false)]);
}

#[test]
fn without_the_title_bar_the_lockup_moves_to_the_sidebar() {
    let mut t = start();
    t.app().chrome = false;
    t.steps();
    assert!(!t.has("Dolisty title bar"));
    assert!(!t.has("Close window"));
    assert!(t.has("Today"));
}

#[test]
fn the_window_buttons_work_while_a_task_is_open() {
    use egui::ViewportCommand as C;
    let mut t = start();
    t.click("Finish the brand book");
    assert!(t.app().detail.is_some());
    t.click("Minimize window");
    assert_eq!(t.app().window_cmd, vec![C::Minimized(true)]);
    assert!(
        t.app().detail.is_some(),
        "the click went to the title bar, not the dialog's backdrop"
    );
}

#[test]
fn a_wide_window_docks_the_sidebar_and_keeps_its_own_compact_setting() {
    let mut app = demo_app();
    app.data.settings.compact_mode = false;
    // Roomy rows need a little more width for every header control to fit
    // beside the title; narrower, they fold into the view options menu.
    let mut t = harness_sized(app, 1440.0, 800.0);
    assert_eq!(t.app().layout, Layout::Wide);
    assert!(
        !t.app().compact(),
        "the demo has compact mode off and the window is large"
    );
    assert!(t.has("Sort by"));
    assert!(t.has("Group by"));
    assert!(
        !t.has("Menu"),
        "the sidebar is docked, so there is no menu button"
    );
}

#[test]
fn a_medium_window_switches_compact_mode_on_by_itself() {
    let mut app = demo_app();
    app.data.settings.compact_mode = false;
    let mut t = harness_sized(app, 960.0, 720.0);
    assert_eq!(t.app().layout, Layout::Medium);
    assert!(t.app().compact());
    assert!(
        !t.app().data.settings.compact_mode,
        "the saved setting is left alone"
    );
    assert!(
        !t.has("Sort by"),
        "sorting moved into the view options menu"
    );
    t.click("View options");
    assert!(t.has_text("Group by"));
    t.click_first("Priority");
    assert_eq!(t.app().group(), dolisty::core::ops::GroupBy::Priority);
    // Grouping is the page's own: another page keeps the default.
    let first = t.app().view.clone();
    let other = if first == View::Today {
        View::Inbox
    } else {
        View::Today
    };
    t.app().view = other.clone();
    let default = dolisty::core::ops::GroupBy::from_id(&t.app().data.settings.default_group_by);
    assert_eq!(t.app().group(), default);
    t.app().toggle_completed();
    let shown = t.app().show_completed();
    t.app().view = first;
    assert_eq!(t.app().group(), dolisty::core::ops::GroupBy::Priority);
    assert_ne!(t.app().show_completed(), shown);
    t.app().view = other;
    assert_eq!(t.app().show_completed(), shown);
}

#[test]
fn a_narrow_window_turns_the_sidebar_into_a_drawer() {
    let mut t = start_narrow();
    assert_eq!(t.app().layout, Layout::Narrow);
    assert!(t.app().compact());
    assert!(!t.has("Inbox"), "no docked sidebar");
    assert!(t.has("Reply to Mira about the venue"));
    t.click("Menu");
    assert!(t.app().drawer_open);
    t.click("Upcoming");
    assert_eq!(t.app().view, View::Upcoming);
    assert!(!t.app().drawer_open, "picking a view closes the drawer");
    assert!(t.has("Pay electricity bill"));
}

#[test]
fn a_narrow_window_shows_the_week_as_a_list() {
    let mut t = start_narrow();
    t.app().act(Action::Go(View::Upcoming));
    t.steps();
    t.click("Calendar");
    t.click("Week");
    assert!(t.app().week_view, "mode {:?}", t.app().mode);
    assert!(t.has("Monday 7 December"));
    assert!(t.has("Book dentist appointment"));
    t.click("Book dentist appointment");
    assert!(t.app().detail.is_some());
}

#[test]
fn every_page_draws_in_a_narrow_window() {
    let mut t = start_narrow();
    for page in [
        Page::Tasks,
        Page::Karma,
        Page::History,
        Page::Labels,
        Page::Settings,
    ] {
        t.app().page = page;
        t.steps();
    }
    t.app().page = Page::Tasks;
    for mode in [Mode::List, Mode::Board, Mode::Calendar] {
        t.app().mode = mode;
        t.steps();
    }
    let id = t.task("Finish the brand book").id;
    t.app().open_detail(&id);
    t.steps();
    assert!(t.has("Close"));
}

#[test]
fn notes_subtasks_files_and_comments_share_one_page() {
    let mut t = start();
    t.click("Finish the brand book");
    for heading in [
        "Notes",
        "Subtasks",
        "Files",
        "Comments",
        "Write the voice chapter",
    ] {
        assert!(t.has_text(heading), "{heading} is on the task page");
    }
    assert!(t.has_text("Mind map"), "the mind map keeps its own tab");
    assert!(!t.has("+ Node"), "the mind map waits behind its tab");
    t.click("Mind map");
    assert_eq!(
        t.app().detail.as_ref().unwrap().tab,
        dolisty::ui::app::Tab::MindMap
    );
    t.click("Details");
    assert!(t.has_text("Write the voice chapter"));
}

/// The web addresses the last frame asked to open.
fn opened(t: &T) -> Vec<String> {
    t.h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            egui::OutputCommand::OpenUrl(u) => Some(u.url.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_link_in_notes_opens_and_the_rest_of_the_notes_edits() {
    let mut t = start();
    let id = t.task("Finish the brand book").id;
    t.app()
        .data
        .tasks
        .iter_mut()
        .find(|x| x.id == id)
        .unwrap()
        .notes = "dolisty.app/brand\n\nRead the brief first.".into();
    t.click("Finish the brand book");
    assert!(t.app().detail.as_ref().unwrap().preview);
    // A click on the address opens it and leaves the notes as they read.
    t.h.get_by_label("dolisty.app/brand").click();
    t.h.step();
    assert_eq!(opened(&t), vec!["https://dolisty.app/brand".to_string()]);
    t.steps();
    assert!(t.app().detail.as_ref().unwrap().preview);
    // A click elsewhere in the notes edits them.
    t.h.get_by_label("Read the brief first.").click();
    t.h.step();
    assert!(opened(&t).is_empty());
    t.steps();
    assert!(!t.app().detail.as_ref().unwrap().preview);
}

#[test]
fn a_subtask_added_on_the_task_page_lands_under_it() {
    let mut t = start();
    t.click("Finish the brand book");
    let parent = t.task("Finish the brand book").id;
    let field = egui::Id::unique("detail-subtask");
    t.h.ctx.memory_mut(|m| m.request_focus(field));
    t.steps();
    t.h.get_by(|n| n.is_focused() && n.role() == Role::TextInput)
        .type_text("Pick the photos");
    t.steps();
    t.h.key_press(egui::Key::Enter);
    t.steps();
    assert_eq!(
        t.task("Pick the photos").parent_id.as_deref(),
        Some(parent.as_str())
    );
}

#[test]
fn a_due_task_shows_a_reminder_that_can_snooze_and_open() {
    let mut t = start();
    let id = t.task("Book dentist appointment").id;
    let later = noon().date().and_hms_opt(15, 31, 0).unwrap();
    t.app().fixed_now = Some(later);
    t.app().check_due(false);
    t.steps();
    assert_eq!(t.app().reminders.len(), 1);
    assert!(t.has("Reminder"));
    assert!(t.has_text("due 15:30"));
    t.click("30 min");
    assert!(t.app().reminders.is_empty(), "snoozing closes the reminder");
    let snoozed = t.app().snoozed.clone();
    assert_eq!(snoozed.len(), 1);
    assert_eq!(snoozed[0].0, id);
    assert_eq!(snoozed[0].1, later + chrono::Duration::minutes(30));

    // Half an hour on, it comes back; Open shows the task.
    t.app().fixed_now = Some(later + chrono::Duration::minutes(31));
    t.app().check_due(false);
    t.steps();
    assert_eq!(t.app().reminders.len(), 1);
    t.click("Open");
    assert!(t.app().reminders.is_empty());
    assert_eq!(t.app().detail.as_ref().map(|d| d.id.clone()), Some(id));
}

#[test]
fn reminders_already_due_at_start_stay_quiet_and_can_be_switched_off() {
    let mut t = start();
    let later = noon().date().and_hms_opt(15, 31, 0).unwrap();
    t.app().fixed_now = Some(later);
    t.app().check_due(true);
    assert!(t.app().reminders.is_empty(), "nothing pops up at start");
    t.app().check_due(false);
    assert!(
        t.app().reminders.is_empty(),
        "and it is not announced later"
    );

    let mut t = start();
    t.app().data.settings.notifications = false;
    t.app().fixed_now = Some(later);
    t.app().check_due(false);
    assert!(t.app().reminders.is_empty());
}

#[test]
fn attached_pictures_and_texts_show_a_preview() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let picture = dir.path().join("sketch.png");
    image::RgbaImage::from_pixel(40, 20, image::Rgba([232, 50, 31, 255]))
        .save(&picture)
        .unwrap();
    let text = dir.path().join("plan.txt");
    std::fs::write(&text, "Step one\nStep two\n").unwrap();
    let png = store.attach(&picture).unwrap();
    let txt = store.attach(&text).unwrap();

    let mut app = App::new(demo::data(noon()), Some(store));
    app.fixed_now = Some(noon());
    app.data.settings.theme = "light".into();
    app.view = View::Today;
    let id = app
        .data
        .tasks
        .iter()
        .find(|t| t.title == "Finish the brand book")
        .unwrap()
        .id
        .clone();
    app.data.edit(&id, "attachments", |t| {
        t.attachments = vec![png.clone(), txt]
    });
    let mut t = harness(app);
    t.click("Finish the brand book");
    assert!(t.has("Preview sketch.png"));
    assert!(t.has("Preview plan.txt"));
    // The files sit below the fold of the task page.
    t.h.get_by_label("Preview sketch.png").click_accesskit();
    t.steps();
    assert_eq!(t.app().preview_open.as_deref(), Some(png.as_str()));
    assert!(t.has("Open in its app"));
}

#[test]
fn comments_can_be_searched() {
    let mut t = start();
    let id = t.task("Finish the brand book").id;
    t.app().data.edit(&id, "comments", |task| {
        task.comments.push(dolisty::core::model::Comment {
            text: "Printer wants the files by Friday".into(),
            ..Default::default()
        })
    });
    t.click("Finish the brand book");
    assert!(t.has_text("Printer wants the files"));
    let before = t.h.query_all_by_label_contains("Printer").count();
    t.app().detail.as_mut().unwrap().comment_search = "zzz".into();
    t.steps();
    assert!(!t.has_text("Printer wants the files"));
    assert!(t.has_text("No comments with"));
    t.app().detail.as_mut().unwrap().comment_search = "printer".into();
    t.steps();
    assert_eq!(t.h.query_all_by_label_contains("Printer").count(), before);
}

#[test]
fn task_properties_sit_in_a_side_pane_or_their_own_tab() {
    let mut t = start();
    t.click("Finish the brand book");
    assert!(t.has("Priority"), "wide: the pane shows next to the notes");
    assert!(!t.has("Properties"));
    t.click("Close");

    let mut t = start_narrow();
    let id = t.task("Finish the brand book").id;
    t.app().act(Action::Open(id));
    t.steps();
    assert!(
        !t.has("Priority"),
        "narrow: the properties wait behind a tab"
    );
    t.click("Properties");
    assert!(t.has("Priority"));
    t.click("P2");
    assert_eq!(t.task("Finish the brand book").priority, 2);
}

#[test]
fn a_deleted_task_waits_in_the_trash_and_comes_back() {
    let mut t = start();
    let id = t.task("Finish the brand book").id;
    let count = t.app().data.tasks.len();
    t.app().act(Action::Delete(vec![id.clone()]));
    t.steps();
    assert_eq!(t.app().data.tasks.len(), count - 4);
    t.app().act(Action::GoPage(Page::Trash));
    t.steps();
    assert!(t.has_text("Finish the brand book"));
    assert!(t.has_text("3 subtasks"));
    t.click("Restore");
    assert_eq!(t.app().data.tasks.len(), count);
    assert!(t.app().data.trash.is_empty());
    assert!(t.has_text("The trash is empty."));
}

#[test]
fn a_task_shows_its_links_and_its_timer() {
    let mut t = start();
    let target = t.task("Finish the brand book").id;
    let from = t.app().data.tasks.iter().find(|x| x.id != target && x.parent_id.is_none()).unwrap().id.clone();
    t.app().data.edit(&from, "notes", |x| x.notes = "See [[Finish the brand book]]".into());
    t.app().act(Action::Open(target.clone()));
    t.steps();
    assert!(t.has_text("Linked from"));
    t.h.get_by_label("Start timer").scroll_to_me();
    t.steps();
    t.click("Start timer");
    assert!(t.task("Finish the brand book").timer_started.is_some());
    t.h.get_by_label("Stop timer").scroll_to_me();
    t.steps();
    t.click("Stop timer");
    assert!(t.task("Finish the brand book").timer_started.is_none());
}

#[test]
fn matrix_and_timeline_show_the_tasks() {
    let mut t = start();
    t.app().act(Action::SetMode(Mode::Matrix));
    t.steps();
    assert!(t.has_text("Reply to Mira about the venue"));
    t.app().act(Action::SetMode(Mode::Timeline));
    t.steps();
    assert_eq!(t.app().mode, Mode::Timeline);
    assert!(t.has_text("Reply to Mira about the venue"));
}

#[test]
fn plan_my_day_moves_through_the_tasks() {
    let mut t = start();
    t.click("Plan my day");
    assert!(t.has_text("Today"));
    let first = match &t.app().dialog {
        dolisty::ui::app::Dialog::PlanDay { ids, .. } => ids[0].clone(),
        _ => panic!("no plan dialog"),
    };
    t.click_first("Tomorrow");
    let due = t.app().data.task(&first).unwrap().due_date;
    assert_eq!(due, NaiveDate::from_ymd_opt(2026, 12, 8));
}

#[test]
fn new_pages_open() {
    let mut t = start();
    for (label, page) in [
        ("Focus", Page::Focus),
        ("Habits", Page::Habits),
        ("Logbook", Page::Logbook),
        ("Statistics", Page::Stats),
        ("Templates", Page::Templates),
    ] {
        t.app().act(Action::GoPage(page));
        t.steps();
        assert_eq!(t.app().page, page, "{label}");
    }
    t.app().act(Action::GoPage(Page::Stats));
    t.steps();
    assert!(t.has_text("Completed per day"));
    t.app().act(Action::EditFilter(None));
    t.steps();
    assert!(t.has_text("Quick wins"), "the filter editor shows examples");
}

#[test]
fn a_saved_filter_lists_what_matches() {
    let mut t = start();
    t.app()
        .act(Action::SaveFilter(None, "Design".into(), "@design".into()));
    t.steps();
    let id = t.app().data.filters[0].id.clone();
    t.app().act(Action::Go(View::Filter(id)));
    t.steps();
    assert!(t.has("App icon in three sizes"));
    assert!(!t.has("Buy oat milk"));
}

#[test]
fn pasting_a_dashed_list_adds_tasks_and_subtasks() {
    let mut t = start();
    t.app().focus_quick = true;
    t.steps();
    t.h.event(egui::Event::Paste(
        "- Plan the party p1\n\t- Invite friends\n\t- Order cake\n- Clean up".into(),
    ));
    t.steps();
    let party = t.task("Plan the party");
    assert_eq!(party.priority, 1);
    assert_eq!(party.due_date, Some(noon().date()), "added from Today");
    assert_eq!(
        t.task("Order cake").parent_id.as_deref(),
        Some(party.id.as_str())
    );
    assert!(t.task("Clean up").parent_id.is_none());
    assert!(t.app().quick.is_empty(), "nothing is left in the field");
}

#[test]
fn cloud_sync_asks_for_a_passphrase_and_reports_a_bad_server() {
    // Tall enough that the whole Settings page is on screen.
    let mut t = harness_sized(demo_app(), 1240.0, 7000.0);
    t.app().page = Page::Settings;
    t.steps();
    assert!(t.has("Cloud sync"));
    assert!(t.has("Sign in with Dropbox"));
    t.click("Sign in with Dropbox");
    assert!(
        t.app().cloud_ui.pkce.is_none(),
        "no sign-in without a passphrase"
    );
    assert!(t.has("WebDAV (Nextcloud and others)"));
    t.app().cloud_ui.provider = "webdav".into();
    t.steps();
    assert!(t.has("Folder address"));
    t.app().cloud_ui.passphrase = "a long passphrase".into();
    t.app().cloud_ui.webdav_url = "http://127.0.0.1:9/nowhere".into();
    t.steps();
    t.click("Connect");
    assert!(t.app().cloud_ui.waiting.is_some() || t.app().cloud_ui.error.is_some());
    let start = std::time::Instant::now();
    while t.app().cloud_ui.waiting.is_some() {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(50));
        t.steps();
    }
    assert!(
        t.app().cloud_ui.error.is_some(),
        "the failed check is shown"
    );
    assert!(!t.app().data.settings.cloud.enabled);
}

#[test]
fn ai_access_is_off_until_turned_on_in_integrations() {
    let mut t = harness_sized(demo_app(), 1240.0, 7000.0);
    t.app().page = Page::Settings;
    t.steps();
    // Settings points to the page.
    t.click("Open Integrations");
    assert_eq!(t.app().page, Page::Integrations);
    assert!(t.has("AI apps (MCP)"));
    assert!(!t.app().data.settings.mcp.enabled);
    assert!(!t.has_text("claude mcp add"), "no setup until it is on");
    t.click("Let AI apps use Dolisty");
    assert!(t.app().data.settings.mcp.enabled);
    assert!(t.has_text("claude mcp add --scope user dolisty"));
    assert!(t.has_text("codex mcp add dolisty"));
    assert!(t.has("Cursor"));
    assert!(t.has("VS Code (GitHub Copilot)"));
    t.click("Read only: AI apps can look at tasks but not change them");
    assert!(t.app().data.settings.mcp.read_only);
}

#[test]
fn integrations_page_sets_up_webhooks_and_opens_each_card() {
    let mut t = harness_sized(demo_app(), 1240.0, 4000.0);
    t.click_first("Integrations");
    assert_eq!(t.app().page, Page::Integrations);
    t.click_first("Webhooks");
    assert_eq!(
        t.app().integration,
        dolisty::ui::connect::Integration::Webhooks
    );
    t.click("Add a webhook");
    assert_eq!(t.app().data.settings.webhooks.len(), 1);
    t.app().data.settings.webhooks[0].url = "https://hooks.slack.com/services/T/B/x".into();
    t.steps();
    assert!(t.has_text("Slack message"));
    t.click("Sign requests");
    assert_eq!(t.app().data.settings.webhooks[0].secret.len(), 48);
    t.click("a task is deleted");
    assert!(t.app().data.settings.webhooks[0].wants("task.deleted"));
    t.click("Remove");
    assert!(t.app().data.settings.webhooks.is_empty());
    // Every card opens, and those kept in Settings lead there.
    for which in dolisty::ui::connect::Integration::ALL {
        t.app().integration = which;
        t.steps();
    }
    t.app().integration = dolisty::ui::connect::Integration::Calendars;
    t.steps();
    t.click("Open calendar settings");
    assert_eq!(t.app().page, Page::Settings);
}

#[test]
fn settings_offer_the_terminal_command() {
    let mut t = harness_sized(demo_app(), 1240.0, 7000.0);
    t.app().page = Page::Settings;
    t.steps();
    assert!(t.has("Terminal command"));
    assert!(
        t.has("Add the dolisty command") || t.has("Repair"),
        "a button registers or repairs the command"
    );
}

#[test]
fn a_place_can_be_set_on_a_task_by_its_coordinates() {
    let mut t = start();
    t.click("Finish the brand book");
    // The button sits low in the properties pane.
    t.h.get_by_label("Remind me at a place").scroll_to_me();
    t.steps();
    t.click("Remind me at a place");
    t.h.get_by(|n| n.role() == Role::TextInput && n.placeholder() == Some("Latitude"))
        .scroll_to_me();
    t.steps();
    assert!(t.has_text("When arriving"));
    for (hint, value) in [("Latitude", "48.1486"), ("Longitude", "17.1077")] {
        t.h.get_by(|n| n.role() == Role::TextInput && n.placeholder() == Some(hint))
            .focus();
        t.steps();
        t.h.get_by(|n| n.is_focused() && n.role() == Role::TextInput)
            .type_text(value);
        t.steps();
    }
    t.h.get_by_label("Save").scroll_to_me();
    t.steps();
    t.click("Save");
    let place = t
        .task("Finish the brand book")
        .location
        .expect("a place is saved");
    assert!((place.latitude - 48.1486).abs() < 1e-6);
    assert!(!place.on_leave);
    assert!(!t.has("Save"), "the editor closes");
}

#[test]
fn a_right_click_menu_in_the_drawer_shows_above_it() {
    // Layers paint in order: whatever the drawer opens has to come after it.
    fn above_drawer(t: &T) -> bool {
        let order: Vec<egui::LayerId> = t.h.ctx.memory(|m| m.layer_ids().collect());
        let drawer = [egui::Id::unique("drawer"), egui::Id::unique("drawer-shade")];
        let at = order.iter().position(|l| l.id == drawer[0]);
        let last = order
            .iter()
            .rposition(|l| l.order == egui::Order::Foreground && !drawer.contains(&l.id));
        matches!((at, last), (Some(a), Some(b)) if b > a)
    }
    let mut t = start_narrow();
    t.click("Menu");
    assert!(t.app().drawer_open);
    t.h.get_by_label("Work group").click_secondary();
    t.steps();
    assert!(t.has("Rename group"), "the group's menu is open");
    assert!(
        above_drawer(&t),
        "the drawer covers its own right-click menu"
    );
    t.steps();
    assert!(above_drawer(&t), "the menu stays above the drawer");
    t.click("Rename group");
    if t.app().drawer_open {
        assert!(above_drawer(&t), "the drawer covers the rename dialog");
    }
}

#[test]
fn timeline_bars_resize_and_move_and_stay_that_way() {
    let mut app = demo_app();
    app.view = View::Upcoming;
    app.mode = Mode::Timeline;
    let mut t = harness(app);
    let before = t.task("Water the plants");
    let bar =
        t.h.get_by_role_and_label(Role::Button, "Water the plants")
            .rect();
    let day =
        (t.h.get_by_role_and_label(Role::Button, "Pay electricity bill")
            .rect()
            .left()
            - bar.left())
        .max(1.0);
    let drag = |t: &mut T, from: egui::Pos2, dx: f32| {
        t.h.event(egui::Event::PointerMoved(from));
        t.steps();
        t.h.event(egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        t.steps();
        for i in 1..=4 {
            t.h.event(egui::Event::PointerMoved(
                from + egui::vec2(dx * i as f32 / 4.0, 0.0),
            ));
            t.steps();
        }
        t.h.event(egui::Event::PointerButton {
            pos: from + egui::vec2(dx, 0.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        t.steps();
    };
    // The right end: two more days.
    drag(
        &mut t,
        egui::pos2(bar.right() - 2.0, bar.center().y),
        day * 2.0,
    );
    let after = t.task("Water the plants");
    assert_eq!(after.due_date, before.due_date);
    assert_eq!(after.duration, Some(3 * 1440));
    // The middle: one day later, keeping the length.
    let bar =
        t.h.get_by_role_and_label(Role::Button, "Water the plants")
            .rect();
    drag(&mut t, bar.center(), day);
    let moved = t.task("Water the plants");
    assert_eq!(
        moved.due_date,
        before.due_date.map(|d| d + chrono::Duration::days(1))
    );
    assert_eq!(moved.duration, Some(3 * 1440));
}

#[test]
fn a_project_takes_a_colour_from_the_palette() {
    let mut t = start();
    t.h.get_by_label("Home")
        .click_button(egui::PointerButton::Secondary);
    t.steps();
    t.click("Color");
    assert_eq!(
        t.h.query_all_by_label_contains("#").count(),
        20,
        "a 5 × 4 palette"
    );
    t.click("#2BB3C0");
    let home = t
        .app()
        .data
        .projects
        .iter()
        .find(|p| p.name == "Home")
        .unwrap()
        .color
        .clone();
    assert_eq!(home, "#2BB3C0");
    // Undo puts the old colour back.
    t.app().act(Action::Undo);
    t.steps();
    assert_ne!(
        t.app()
            .data
            .projects
            .iter()
            .find(|p| p.name == "Home")
            .unwrap()
            .color,
        "#2BB3C0"
    );
}

#[test]
fn the_mac_key_symbols_draw() {
    // A Mac says ⌘Z and ⇧⌘Z where the others say Ctrl+Z and Ctrl+Y.
    let mut t = start();
    let text = dolisty::i18n::mac_keys(
        "Deleted 1 task. Ctrl+Z brings it back, Ctrl+Y does it again. ⌫ ⌥ ⌃",
    );
    assert!(text.contains("⌘Z") && text.contains("⇧⌘Z"));
    t.app().toast(text);
    t.steps();
    assert!(t.has_text("⇧⌘Z"));
}

#[test]
fn calendar_sync_finds_calendars_and_starts() {
    let mut t = harness_sized(demo_app(), 1240.0, 7000.0);
    t.app().page = Page::Settings;
    t.steps();
    assert!(t.has("Calendar sync"));
    t.click("iCloud");
    assert_eq!(t.app().caldav_ui.server, "https://caldav.icloud.com");
    t.click("Fastmail");
    assert_eq!(t.app().caldav_ui.server, "https://caldav.fastmail.com");
    // A live server when one is given (see tests/caldav.rs), else one that
    // does not answer.
    let live = std::env::var("DOLISTY_CALDAV_TEST").ok();
    let (server, user, password) = match &live {
        Some(url) => {
            let (scheme, rest) = url.split_once("://").unwrap();
            let (auth, host) = rest.rsplit_once('@').unwrap_or(("", rest));
            let (u, p) = auth.split_once(':').unwrap_or((auth, ""));
            (format!("{scheme}://{host}"), u.to_string(), p.to_string())
        }
        None => ("http://127.0.0.1:9/".into(), "me".into(), "pw".into()),
    };
    t.click("Other CalDAV");
    t.app().caldav_ui.server = server;
    t.app().caldav_ui.user = user;
    t.app().caldav_ui.password = password;
    t.steps();
    t.click("Find calendars");
    let wait = |t: &mut T| {
        let start = std::time::Instant::now();
        while t.app().caldav_ui.found.is_none() && t.app().caldav_ui.error.is_none() {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            std::thread::sleep(std::time::Duration::from_millis(50));
            t.steps();
        }
        t.steps();
    };
    wait(&mut t);
    if live.is_none() {
        assert!(
            t.app().caldav_ui.error.is_some(),
            "the failed search is shown"
        );
        assert!(t.app().data.settings.calendar_syncs.is_empty());
        return;
    }
    let before = t.app().caldav_ui.found.as_ref().unwrap().calendars.len();
    t.click("Make a new Dolisty calendar");
    let start = std::time::Instant::now();
    while t.app().caldav_ui.found.as_ref().unwrap().calendars.len() == before {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(50));
        t.steps();
    }
    t.steps();
    t.click("To-dos, with their tick");
    t.click("Start calendar sync");
    let s = t.app().data.settings.calendar_syncs[0].clone();
    assert!(s.enabled);
    assert_eq!(s.view, "upcoming", "Upcoming by default");
    assert_eq!(s.kind, "todo");
    assert!(s.calendar_url.contains("dolisty-"));
    assert!(t.has("Sync now"));
    t.click("Stop");
    assert!(t.app().data.settings.calendar_syncs.is_empty());
    let _ = std::process::Command::new("curl")
        .args([
            "-s",
            // Its answer would run into the line with this test's result.
            "-o",
            "/dev/null",
            "-u",
            &format!("{}:{}", s.user, s.password),
            "-X",
            "DELETE",
            &s.calendar_url,
        ])
        .status();
}

#[test]
fn a_calendar_view_syncs_with_google_or_a_live_file() {
    // The live file runs on the real clock, so the demo tasks are dated
    // around today: dated around a fixed day, they would fall out of the
    // Upcoming view once that day is past and the file would hold nothing.
    let today = dolisty::core::ops::now();
    let mut app = App::new(demo::data(today), None);
    app.fixed_now = Some(today);
    app.data.settings.theme = "light".into();
    let mut t = harness_sized(app, 1240.0, 7000.0);
    // The calendar's Sync menu opens Settings for the view on screen.
    t.app().view = View::Today;
    t.app().mode = Mode::Calendar;
    t.steps();
    t.click("Sync…");
    t.click("Sync with Google Calendar…");
    t.steps();
    assert!(t.app().page == Page::Settings);
    assert_eq!(t.app().caldav_ui.view, "today");
    // Sign in with Google first: the client of a Google Cloud app of one's
    // own, with the steps to make one.
    assert!(t.app().caldav_ui.google_oauth);
    assert!(t.has("Client ID") && t.has("Client secret") && t.has("Other calendars"));
    assert!(!t.has("Make an app password"));
    t.click("How to get a client ID (once, about five minutes)");
    t.steps();
    assert!(t.has("2. Under APIs & Services → Library, find CalDAV API and click Enable."));
    // Without a client ID there is nothing to sign in with, nor calendars
    // to find.
    assert!(!t.app().caldav_ui.google_signed.is_some());
    t.app().caldav_ui.google_client_id = "not an id".into();
    t.steps();
    assert!(t.has("That does not look like a client ID: it ends in .apps.googleusercontent.com."));
    t.app().caldav_ui.google_client_id = "123-abc.apps.googleusercontent.com".into();
    t.steps();
    assert!(!t.has("That does not look like a client ID: it ends in .apps.googleusercontent.com."));
    // Signed in (the browser part is in tests/google.rs): a sync started
    // now keeps the sign-in, not a password, at the CalDAV API's address.
    t.app().caldav_ui.user = "someone@gmail.com".into();
    t.app().caldav_ui.google_signed = Some(dolisty::cloud::google::GoogleAuth {
        client_id: "123-abc.apps.googleusercontent.com".into(),
        client_secret: "GOCSPX-x".into(),
        refresh_token: "1//refresh".into(),
    });
    t.steps();
    assert!(t.has("Signed in as someone@gmail.com."));
    {
        use dolisty::cloud::caldav::{Calendar, Found};
        t.app().caldav_ui.found = Some(Found {
            calendars: vec![Calendar {
                url: dolisty::cloud::google::address("someone@gmail.com", true),
                name: "someone@gmail.com".into(),
                events: true,
                todos: false,
            }],
            home: None,
        });
        t.app().caldav_ui.google_map.clear();
    }
    t.steps();
    t.click("Start calendar sync");
    t.steps();
    let s = t.app().data.settings.calendar_syncs[0].clone();
    assert_eq!(s.google_refresh_token, "1//refresh");
    assert_eq!(s.google_client_id, "123-abc.apps.googleusercontent.com");
    assert!(s.password.is_empty());
    assert!(s
        .calendar_url
        .starts_with("https://apidata.googleusercontent.com/caldav/v2/"));
    assert!(t.app().caldav_ui.google_signed.is_none());
    t.app().fixed_now = Some(t.app().now());
    t.app().data.settings.calendar_syncs.clear();
    t.app().fixed_now = None;
    t.steps();

    // The app password at Google's older address is still offered.
    t.click("App password (Google's older address)");
    t.steps();
    assert!(t.has("Gmail address") && t.has("Other calendars"));
    assert!(t.has("Make an app password") && t.has("Choose calendars to sync"));
    // An address and an app password that cannot work here: the search fails
    // and says so, nothing starts.
    t.app().caldav_ui.user = "someone@gmail.com".into();
    t.app().caldav_ui.password = "abcd efgh ijkl mnop".into();
    t.steps();
    t.click("Find calendars");
    let start = std::time::Instant::now();
    while t.app().caldav_ui.found.is_none() && t.app().caldav_ui.error.is_none() {
        assert!(start.elapsed() < std::time::Duration::from_secs(30));
        std::thread::sleep(std::time::Duration::from_millis(50));
        t.steps();
    }
    t.steps();
    assert!(t.app().data.settings.calendar_syncs.is_empty());

    // Calendars found: tick projects and pick each one's calendar.
    use dolisty::cloud::caldav::{Calendar, Found};
    let cal = |id: &str, name: &str| Calendar {
        url: format!("https://www.google.com/calendar/dav/{id}/events/"),
        name: name.into(),
        events: true,
        todos: false,
    };
    let first_project = t.app().data.projects[0].clone();
    t.app().caldav_ui.found = Some(Found {
        calendars: vec![
            cal("someone@gmail.com", "someone@gmail.com"),
            cal("abc@group.calendar.google.com", &first_project.name),
            cal("xyz@group.calendar.google.com", "Gym"),
        ],
        home: None,
    });
    t.app().caldav_ui.google_map = [("inbox".to_string(), 0usize)].into();
    t.steps();
    assert!(t.has("Projects and their Google calendars"));
    t.h.get_by_role_and_label(Role::CheckBox, &first_project.name)
        .click();
    t.steps();
    t.click("Gym");
    t.steps();
    let gym = t
        .app()
        .data
        .projects
        .iter()
        .find(|p| p.name == "Gym")
        .expect("made")
        .id
        .clone();
    let map = t.app().caldav_ui.google_map.clone();
    assert_eq!(map.get(&format!("project:{}", first_project.id)), Some(&1));
    assert_eq!(map.get(&format!("project:{gym}")), Some(&2));
    t.click("Start syncing the ticked projects");
    let syncs = t.app().data.settings.calendar_syncs.clone();
    assert_eq!(syncs.len(), 3);
    assert!(syncs
        .iter()
        .all(|s| s.service == "google" && s.kind == "event"));
    assert!(syncs
        .iter()
        .any(|s| s.view == "inbox" && s.calendar_url.contains("someone@gmail.com")));
    // Every event a task, as a choice.
    t.click("Every event is a task");
    assert!(t.app().data.settings.calendar_events_as_tasks);
    t.app().data.settings.calendar_syncs.clear();
    t.app().fixed_now = Some(t.app().now());
    t.steps();

    // A live file for the Upcoming view: written now, and edits made to it
    // come back.
    let dir = std::env::temp_dir().join(format!("dolisty-live-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("upcoming.ics");
    let _ = std::fs::remove_file(&path);
    t.app().live_file_start(
        "upcoming",
        path.display().to_string(),
        dolisty::core::caldav::Kind::Event,
    );
    t.app().fixed_now = None;
    let wait = |t: &mut T, what: &dyn Fn(&mut T) -> bool| {
        let start = std::time::Instant::now();
        while !what(t) {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            std::thread::sleep(std::time::Duration::from_millis(100));
            t.steps();
        }
    };
    wait(&mut t, &|_| path.exists());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("X-WR-CALNAME:Dolisty · Upcoming"), "{text}");
    assert!(!t.app().data.settings.calendar_syncs[0].links.is_empty());
    // Another app renames the first event.
    let line = text
        .lines()
        .find(|l| l.starts_with("SUMMARY:"))
        .unwrap()
        .to_string();
    let edited = text.replacen(&line, "SUMMARY:Renamed elsewhere", 1);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    std::fs::write(&path, edited).unwrap();
    wait(&mut t, &|t| {
        t.app()
            .data
            .tasks
            .iter()
            .any(|x| x.title == "Renamed elsewhere")
    });
    t.app().page = Page::Settings;
    t.steps();
    assert!(t.has("Show the file"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn settings_list_their_sections_and_jump_to_one() {
    let mut t = harness_sized(demo_app(), 1240.0, 800.0);
    t.app().page = Page::Settings;
    t.steps();
    let entry = |t: &T, name: &str, selected: bool| {
        t.h.query_all_by(|n| {
            n.role() == Role::Button
                && n.label().as_deref() == Some(name)
                && (!selected || n.toggled() == Some(egui::accesskit::Toggled::True))
        })
        .next()
        .is_some()
    };
    // The list beside the page names every section, the first one current.
    assert!(entry(&t, "Appearance", true));
    assert!(
        entry(&t, "Danger zone", false),
        "the last section is listed"
    );
    // Picking a section far down scrolls there and marks it.
    t.h.get_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Data"))
        .click();
    for _ in 0..10 {
        t.steps();
    }
    assert!(entry(&t, "Data", true), "the picked section is current");
    assert!(!entry(&t, "Appearance", true));
}

#[test]
fn narrow_settings_show_sections_above_the_page() {
    let mut t = start_narrow();
    t.app().page = Page::Settings;
    t.steps();
    assert!(t
        .h
        .query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Preferences"))
        .next()
        .is_some());
}

#[test]
fn week_view_tasks_stretch_and_move_in_snapped_steps() {
    let mut app = demo_app();
    app.view = View::Upcoming;
    app.mode = Mode::Calendar;
    app.week_view = true;
    app.month = noon().date();
    let id = app
        .data
        .tasks
        .iter()
        .find(|t| t.title == "Pay electricity bill")
        .unwrap()
        .id
        .clone();
    app.data.edit(&id, "time", |t| {
        t.due_time = Some("13:00".into());
        t.duration = Some(60);
    });
    let mut t = harness(app);
    let drag = |t: &mut T, from: egui::Pos2, dy: f32| {
        t.h.event(egui::Event::PointerMoved(from));
        t.steps();
        t.h.event(egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        t.steps();
        for i in 1..=4 {
            t.h.event(egui::Event::PointerMoved(
                from + egui::vec2(0.0, dy * i as f32 / 4.0),
            ));
            t.steps();
        }
        t.h.event(egui::Event::PointerButton {
            pos: from + egui::vec2(0.0, dy),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
        t.steps();
    };
    // An hour is 44 points tall: the bottom edge dragged 24 points down
    // (33 minutes) ends the task half an hour later.
    let edge =
        t.h.get_by_role_and_label(Role::Splitter, "Change when Pay electricity bill ends")
            .rect();
    drag(&mut t, edge.center(), 24.0);
    let after = t.task("Pay electricity bill");
    assert_eq!(after.duration, Some(90));
    assert_eq!(after.due_time.as_deref(), Some("13:00"));
    // The chip dragged 12 points down (16 minutes) starts a quarter later.
    let chip =
        t.h.get_by_role_and_label(Role::Button, "Pay electricity bill")
            .rect();
    drag(&mut t, chip.center(), 12.0);
    let moved = t.task("Pay electricity bill");
    assert_eq!(moved.due_time.as_deref(), Some("13:15"));
    assert_eq!(moved.duration, Some(90));
    // With hour steps a small drag back up lands on the whole hour.
    t.app().data.settings.calendar_snap_minutes = 60;
    t.steps();
    let chip =
        t.h.get_by_role_and_label(Role::Button, "Pay electricity bill")
            .rect();
    drag(&mut t, chip.center(), -12.0);
    assert_eq!(
        t.task("Pay electricity bill").due_time.as_deref(),
        Some("13:00")
    );
}

#[test]
fn shift_click_selects_every_task_shown_in_between() {
    let mut t = start();
    let shown = t.app().shown_rows.clone();
    assert!(shown.len() >= 4, "Today shows several tasks: {shown:?}");
    t.app().act(Action::Select(shown[1].clone()));
    t.steps();
    t.app().act(Action::SelectRange(shown[3].clone()));
    t.steps();
    let picked: Vec<String> = t.app().selected.iter().cloned().collect();
    let mut want = shown[1..=3].to_vec();
    want.sort();
    assert_eq!(picked, want);
    // Upwards from the same anchor adds the tasks above it too.
    t.app().act(Action::SelectRange(shown[0].clone()));
    t.steps();
    assert_eq!(t.app().selected.len(), 4);
    // Export follows the order shown, not the order of the ids.
    let ids = t.app().export_ids();
    assert_eq!(ids, shown[0..=3].to_vec());
    t.app().act(Action::ClearSelection);
    t.steps();
    // A shift-click with nothing selected selects just that task.
    t.app().act(Action::SelectRange(shown[2].clone()));
    t.steps();
    assert_eq!(t.app().selected.len(), 1);
}

#[test]
fn export_without_a_selection_takes_the_whole_view_in_order() {
    let mut t = start();
    let shown = t.app().shown_rows.clone();
    let ids = t.app().export_ids();
    assert_eq!(ids, shown, "every open task of Today, as listed");
    let tasks: Vec<&dolisty::core::model::Task> = ids
        .iter()
        .filter_map(|id| t.h.state().data.task(id))
        .collect();
    let csv = dolisty::core::store::export_csv_tasks(&t.h.state().data, &tasks);
    let mut at = 0;
    for id in &ids {
        let found = csv[at..]
            .find(&format!("\"{id}\","))
            .expect("each task has a row");
        at += found + 1;
    }
    assert!(csv.contains("Reply to Mira about the venue"));
    assert!(
        !csv.contains("Pay electricity bill"),
        "tomorrow's task is not in Today"
    );
}

#[test]
fn email_to_task_is_set_up_with_the_browser_extension() {
    let mut t = harness_sized(demo_app(), 1240.0, 4000.0);
    t.app().page = Page::Integrations;
    t.app().integration = dolisty::ui::connect::Integration::Capture;
    t.steps();
    assert!(t.has("Get the Send to Dolisty browser extension"));
    assert!(!t.has("Check now"));
    t.click("Turn new emails in a mail folder into tasks");
    assert!(t.app().data.settings.mail_inbox.enabled);
    assert!(t.has_text("IMAP server"));
    assert!(t.has("Check now"));
    t.click("Mark the emails read once they are tasks");
    assert!(!t.app().data.settings.mail_inbox.mark_read);
    // Demo data and tests never reach a mail server.
    t.click("Check now");
    assert!(t.app().mail_status().is_none());
}

#[test]
fn hebrew_mirrors_the_window_and_clicks_land_where_they_show() {
    let mut app = demo_app();
    app.data.settings.language = "he".into();
    let mut t = harness(app);
    t.steps();
    // The sidebar sits on the right and the tasks on the left.
    let inbox =
        t.h.get_all_by_label("תיבת הדואר הנכנס")
            .map(|n| n.rect())
            .fold(egui::Rect::NOTHING, |a, b| a.union(b));
    assert!(inbox.left() > 620.0, "sidebar at {inbox:?}");
    let task =
        t.h.get_by_role_and_label(Role::Button, "Water the plants")
            .rect();
    assert!(task.right() < inbox.left(), "task at {task:?}");
    // A click where the Inbox item shows (pointer events at its mirrored
    // place) opens the Inbox.
    t.click("תיבת הדואר הנכנס");
    assert_eq!(t.app().view, View::Inbox);
    dolisty::i18n::set_thread("en");
}

impl T {
    /// Drag the row of `title` with the mouse and let go at `to`.
    fn drag_row(&mut self, title: &str, to: egui::Pos2) {
        let from = self
            .h
            .get_by_role_and_label(Role::Button, title)
            .rect()
            .center();
        self.h.hover_at(from);
        self.h.run();
        self.h.drag_at(from);
        self.h.run();
        for i in 1..=6 {
            self.h.hover_at(from + (to - from) * (i as f32 / 6.0));
            self.h.run();
        }
        self.h.drop_at(to);
        self.steps();
    }
}

#[test]
fn a_subtask_dragged_out_of_its_parent_becomes_a_task_of_its_own() {
    let mut t = start();
    let parent = t.task("Pick the final red").parent_id;
    assert!(parent.is_some(), "the demo's subtask has a parent");
    // Below the rows: out of the parent, everything else kept.
    let due = t.task("Pick the final red").due_date;
    let x =
        t.h.get_by_role_and_label(Role::Button, "Pick the final red")
            .rect()
            .center()
            .x;
    t.drag_row("Pick the final red", egui::pos2(x, 780.0));
    let task = t.task("Pick the final red");
    assert!(task.parent_id.is_none(), "no longer a subtask");
    assert_eq!(task.due_date, due);
    // Undo puts it back under its parent.
    t.app().act(Action::Undo);
    t.steps();
    assert_eq!(t.task("Pick the final red").parent_id, parent);
}

#[test]
fn a_project_is_shared_and_joined_by_invitation_link() {
    let mut t = start();
    let id = t
        .app()
        .data
        .tasks
        .iter()
        .find_map(|task| task.project_id.clone())
        .unwrap();
    t.app().open_share(&id);
    t.steps();
    assert!(t.has("Create invitation link"));
    assert!(!t.has("File address"), "the WebDAV form waits behind a button");
    t.click("Create invitation link");
    let share = t.app().data.settings.shares[0].clone();
    assert_eq!(share.project_id, id);
    let link = dolisty::cloud::invite::link(&share).unwrap();
    assert!(t.has("Copy link"), "the dialog stays open on the link");
    t.click("Close");

    // Someone else pastes it.
    let mut other = start();
    other.app().share_ui = dolisty::ui::share::ShareUi {
        open: Some(String::new()),
        ..Default::default()
    };
    other.steps();
    assert!(other.has("Join"));
    other.app().share_ui.invitation = format!("Join our project: {link}");
    other.steps();
    other.click("Join");
    let joined = &other.app().data.settings.shares[0];
    assert_eq!(joined.project_id, "", "the project is learnt from the file");
    assert_eq!(joined.webdav_url, share.webdav_url);
    assert_eq!(joined.passphrase, share.passphrase);

    // The WebDAV way is still there.
    t.app().open_share(&id);
    t.steps();
    t.click("Stop sharing");
    assert!(t.app().data.settings.shares.is_empty());
    t.app().open_share(&id);
    t.steps();
    t.click("Use your own WebDAV folder instead…");
    assert!(t.has("File address"));
}

#[test]
fn wont_do_closes_a_task_from_its_window_and_reopen_brings_it_back() {
    let mut t = start();
    t.click("Finish the brand book");
    t.click("Won't do");
    let task = t.task("Finish the brand book");
    assert!(task.is_checked && task.cancelled);
    t.click("Reopen");
    let task = t.task("Finish the brand book");
    assert!(!task.is_checked && !task.cancelled);
}

#[test]
fn a_task_waits_on_another_picked_in_its_window() {
    let mut t = start();
    t.click("Finish the brand book");
    t.h.get_by(|n| {
        n.role() == Role::TextInput && n.placeholder() == Some("Search a task it waits on")
    })
    .focus();
    t.steps();
    t.h.get_by(|n| n.is_focused() && n.role() == Role::TextInput)
        .type_text("dentist");
    t.steps();
    // The pick under the search box, not the row in the list behind.
    t.h.get_all_by_label("Book dentist appointment")
        .last()
        .expect("a match")
        .click();
    t.steps();
    let dentist = t.task("Book dentist appointment").id.clone();
    assert_eq!(t.task("Finish the brand book").blocked_by, vec![dentist]);
    assert!(t.has_text("Book dentist appointment"));
}

#[test]
fn a_locked_data_file_opens_with_its_passcode() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::new(dir.path().to_path_buf());
    let mut data = AppData::default();
    data.tasks
        .push(dolisty::core::model::Task::new("Secret plan"));
    store.set_passcode_rounds(Some("2468"), &data, 10).unwrap();
    let store = Store::new(dir.path().to_path_buf());
    assert!(store.needs_passcode());
    let (data, _) = store.load();
    let mut t = harness(App::new(data, Some(store)));
    assert!(t.has("Dolisty is locked"));
    assert!(!t.has_text("Secret plan"));
    let field = |t: &mut T| {
        t.h.get_by(|n| n.role() == Role::PasswordInput || (n.is_focused() && n.role() == Role::TextInput))
            .type_text("1111");
    };
    field(&mut t);
    t.steps();
    t.click("Unlock");
    assert!(t.has("That is not the passcode."));
    t.h.get_by(|n| n.role() == Role::PasswordInput || (n.is_focused() && n.role() == Role::TextInput))
        .type_text("2468");
    t.steps();
    t.click("Unlock");
    t.steps();
    assert!(!t.has("Dolisty is locked"));
    assert!(t.app().data.tasks.iter().any(|x| x.title == "Secret plan"));
    // Locking again hides the tasks until the passcode is typed.
    t.app().lock_now();
    t.steps();
    assert!(t.has("Dolisty is locked"));
}

/// The data file is there but cannot be read (a folder in its place).
fn held_app(dir: &std::path::Path) -> App {
    let store = Store::new(dir.to_path_buf());
    std::fs::create_dir(store.file()).unwrap();
    let (data, _) = store.load();
    let mut app = App::new(data, Some(store));
    app.fixed_now = Some(noon());
    app
}

#[test]
fn a_held_data_file_is_waited_for_and_never_overwritten() {
    const HELD: &str = "Your saved tasks cannot be read right now. Nothing is saved over them, and Dolisty tries again every few seconds. What you add until then joins them.";
    let dir = tempfile::tempdir().unwrap();
    let mut t = harness(held_app(dir.path()));
    let file = dir.path().join("data.json");
    assert!(t.has(HELD));
    t.type_into_quick_add("Added meanwhile");
    t.app().save_now();
    t.app().read_again();
    t.app().act(Action::ClearAll);
    t.steps();
    assert!(file.is_dir());
    assert!(t.has(HELD));
    // The file can be read again: the saved tasks are back, with the new one.
    let mut saved = AppData::default();
    saved.project_groups[0].name = "Renamed".into();
    saved.settings.theme = "dark".into();
    saved.tasks.push(dolisty::core::model::Task::new("Saved before"));
    std::fs::remove_dir(&file).unwrap();
    Store::new(dir.path().to_path_buf()).save(&saved).unwrap();
    t.app().read_again();
    t.steps();
    assert!(!t.has(HELD));
    assert_eq!(t.app().data.settings.theme, "dark");
    t.app().shutdown();
    let (back, note) = Store::new(dir.path().to_path_buf()).load();
    assert!(note.is_none());
    let titles: Vec<&str> = back.tasks.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(titles, ["Saved before", "Added meanwhile"]);
    assert_eq!(back.project_groups[0].name, "Renamed");
}

#[test]
fn a_held_locked_file_asks_for_its_passcode_later() {
    let dir = tempfile::tempdir().unwrap();
    let mut t = harness(held_app(dir.path()));
    t.type_into_quick_add("Added meanwhile");
    std::fs::remove_dir(dir.path().join("data.json")).unwrap();
    let mut saved = AppData::default();
    saved.tasks.push(dolisty::core::model::Task::new("Secret plan"));
    let mut store = Store::new(dir.path().to_path_buf());
    store.set_passcode_rounds(Some("2468"), &saved, 10).unwrap();
    t.app().read_again();
    t.steps();
    assert!(t.has("Dolisty is locked"));
    t.h.get_by(|n| n.role() == Role::PasswordInput || (n.is_focused() && n.role() == Role::TextInput))
        .type_text("2468");
    t.steps();
    t.click("Unlock");
    t.steps();
    let titles: Vec<&str> = t.app().data.tasks.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(titles, ["Secret plan", "Added meanwhile"]);
}

#[test]
fn a_save_takes_in_what_another_program_added_just_before() {
    let dir = tempfile::tempdir().unwrap();
    let task = dolisty::core::model::Task::new;
    let store = Store::new(dir.path().to_path_buf());
    store.save(&AppData::default()).unwrap();
    let mut app = App::new(store.load().0, Some(store.clone()));
    app.fixed_now = Some(noon());
    let mut t = harness(app);
    // `dolisty add` in a terminal, a moment before the window saves.
    std::thread::sleep(std::time::Duration::from_millis(20));
    let mut other = store.load().0;
    other.tasks.push(task("From the terminal"));
    store.save(&other).unwrap();
    t.type_into_quick_add("From the window");
    t.app().save_now();
    assert!(t.app().finish_saves(std::time::Duration::from_secs(20)));
    for data in [store.load().0, t.app().data.clone()] {
        let mut titles: Vec<&str> = data.tasks.iter().map(|t| t.title.as_str()).collect();
        titles.sort();
        assert_eq!(titles, ["From the terminal", "From the window"]);
    }
}

#[test]
fn settings_go_back_to_an_earlier_day_and_undo_returns() {
    let dir = tempfile::tempdir().unwrap();
    let task = dolisty::core::model::Task::new;
    let mut data = AppData {
        tasks: vec![task("Kept"), task("Lost by mistake")],
        ..AppData::default()
    };
    let store = Store::new(dir.path().to_path_buf());
    store.save(&data).unwrap();
    data.tasks.pop();
    let label = store.good_copies()[0].label(store.good_copies()[0].day());
    let mut app = App::new(data, Some(store));
    app.fixed_now = Some(chrono::Local::now().naive_local());
    app.data.settings.compact_mode = false;
    let mut t = harness_sized(app, 1240.0, 6000.0);
    t.app().page = Page::Settings;
    t.steps();
    t.click("Go back to an earlier day…");
    assert!(t.has("2 open tasks"));
    t.click(&format!("Go back to {label}"));
    let titles = |t: &mut T| -> Vec<String> {
        t.app().data.tasks.iter().map(|t| t.title.clone()).collect()
    };
    assert_eq!(titles(&mut t), ["Kept", "Lost by mistake"]);
    assert!(!t.app().data.settings.compact_mode);
    t.app().act(Action::Undo);
    t.steps();
    assert_eq!(titles(&mut t), ["Kept"]);
    // Erase means erase: the copies go too.
    t.app().act(Action::ClearAll);
    t.steps();
    let (left, _) = Store::new(dir.path().to_path_buf()).load();
    assert!(!left.tasks.iter().any(|t| t.title == "Lost by mistake"));
    assert!(Store::new(dir.path().to_path_buf()).good_copies().is_empty());
}

#[test]
fn the_weekly_review_walks_its_steps_and_finishes() {
    let mut t = start();
    t.app().act(Action::GoPage(Page::Review));
    t.steps();
    assert!(t.has_text("Step 1 of 7"));
    for _ in 0..6 {
        t.click("Next step");
    }
    assert!(t.has_text("Step 7 of 7"));
    t.click("Finish the review");
    assert_eq!(t.app().data.settings.last_review, "2026-12-07");
    assert!(!dolisty::core::review::due(&t.app().data, NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()));
}

#[test]
fn files_show_their_progress_and_whether_they_are_here() {
    use dolisty::core::files::Transfer;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let source = dir.path().join("here.mov");
    std::fs::write(&source, [0u8; 64]).unwrap();
    let here = store.attach(&source).unwrap();
    let away = "044efa49-Záznam obrazovky 2026-12-29 o 14.44.53.mov".to_string();
    let mut app = App::new(demo::data(noon()), Some(store));
    app.fixed_now = Some(noon());
    app.view = View::Today;
    let id = app
        .data
        .tasks
        .iter()
        .find(|t| t.title == "Finish the brand book")
        .unwrap()
        .id
        .clone();
    app.data.edit(&id, "attachments", |t| {
        t.attachments = vec![here.clone(), away.clone()]
    });
    let mut t = harness(app);
    t.click("Finish the brand book");
    assert!(t.has("Not on this device yet"));
    assert_eq!(t.h.query_all_by_label("Save as…").count(), 2);
    // Opening a file that is not here says so instead of a system error.
    let open = t.h.query_all_by_label("Open").last().unwrap();
    open.click_accesskit();
    t.steps();
    assert!(t.has_text("is not on this device"));
    let files = t.app().files.clone().unwrap();
    files.set(
        &here,
        Transfer::Sending {
            done: 16,
            total: 64,
        },
    );
    files.set(&away, Transfer::Receiving { done: 1, total: 2 });
    t.steps();
    assert!(t.has("Uploading 25%"));
    assert!(t.has("Downloading 50%"));
}

#[test]
fn a_new_version_shows_a_note_until_it_is_closed() {
    use dolisty::update::Found;
    let folder = tempfile::tempdir().unwrap();
    let mut app = demo_app();
    app.updates.start(folder.path());
    app.update_take(Ok(Found::Newer("99.1.0".into())));
    let mut t = harness(app);
    assert!(t.has("New version 99.1.0"));
    t.click("Hide until the next version");
    assert!(!t.has("New version 99.1.0"));

    // Closed stays closed after a restart; the one after it shows again.
    let mut app = demo_app();
    app.updates.start(folder.path());
    assert_eq!(app.new_version().as_deref(), Some("99.1.0"));
    let mut t = harness(app);
    assert!(!t.has("New version 99.1.0"));
    t.app().update_take(Ok(Found::Newer("99.2.0".into())));
    t.steps();
    assert!(t.has("New version 99.2.0"));

    // Unsigned or switched off: no note.
    t.app().update_take(Ok(Found::Unsigned("99.3.0".into())));
    t.steps();
    assert!(!t.has("New version 99.3.0") && !t.has("New version 99.2.0"));
    t.app().update_take(Ok(Found::Newer("99.4.0".into())));
    t.app().data.settings.check_updates = false;
    t.steps();
    assert!(!t.has("New version 99.4.0"));
}

/// Every control a person can reach says what it is: a screen reader has
/// only the name to go by.
fn unnamed(t: &T) -> Vec<String> {
    fn walk(node: egui_kittest::Node<'_>, out: &mut Vec<String>) {
        let n = node.accesskit_node();
        // Something to click that does not even say what kind of thing it is.
        let nameless = n.role() == Role::Unknown && node.rect().width() > 1.0 && n.data().supports_action(egui::accesskit::Action::Click);
        let wants = nameless || matches!(
            n.role(),
            Role::Button
                | Role::CheckBox
                | Role::RadioButton
                | Role::ComboBox
                | Role::Link
                | Role::Slider
                | Role::SpinButton
                | Role::TextInput
                | Role::MultilineTextInput
                | Role::ColorWell
                | Role::Image
        );
        // The hint of a text field is gone once something is typed, so it
        // does not count.
        let named = n.label().is_some_and(|l| !l.trim().is_empty());
        if wants && !named {
            out.push(format!("{:?} {:?} {:?} at {:?}", n.role(), n.value(), n.placeholder(), node.rect()));
        }
        for child in node.children() {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(t.h.root(), &mut out);
    out
}

#[test]
fn every_control_has_a_name_for_screen_readers() {
    let pages = [
        "today", "upcoming", "board", "calendar", "week", "matrix", "timeline", "karma", "history",
        "tags", "settings", "stats", "habits", "focus", "review", "logbook", "trash", "templates",
        "integrations", "integrations-ai", "integrations-webhooks", "integrations-email", "plan",
        "setup",
        "task",
    ];
    let mut wrong = Vec::new();
    for page in pages {
        // Tall, so that what is below the fold is looked at too.
        let mut t = harness_sized(demo_app(), 1240.0, if page == "settings" { 7000.0 } else { 1600.0 });
        dolisty::ui::open_page(t.app(), page);
        t.steps();
        wrong.extend(unnamed(&t).into_iter().map(|w| format!("{page}: {w}")));
    }
    assert!(wrong.is_empty(), "no name:\n{}", wrong.join("\n"));
}

const PALETTE: &str = "Type a command, project, setting or task";

#[test]
fn the_palette_finds_commands_places_settings_and_tasks() {
    let mut t = start();
    t.h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    t.steps();
    t.h.get_by_role_and_label(Role::TextInput, PALETTE)
        .type_text("board v");
    t.steps();
    assert!(t.has("Board view"));
    // The keyboard is in the field, and a screen reader on the chosen row.
    t.h.get_by(|n| n.is_focused() && n.label().as_deref() == Some("Board view"));
    t.h.key_press(egui::Key::Enter);
    t.steps();
    assert!(t.app().mode == Mode::Board && matches!(t.app().dialog, Dialog::None));

    let mut pick = |query: &str| {
        t.app().toggle_palette();
        t.steps();
        t.h.get_by_role_and_label(Role::TextInput, PALETTE)
            .type_text(query);
        t.steps();
        t.h.key_press(egui::Key::Enter);
        t.steps();
        (t.app().page, t.app().view.clone(), t.app().detail.is_some())
    };
    let (page, view, _) = pick("launch");
    assert!(page == Page::Tasks && matches!(view, View::Project(_)));
    let (_, _, open) = pick("finish the brand");
    assert!(open, "a task opens its details");
    // Over the open task: it makes way.
    let (page, _, open) = pick("week starts");
    assert!(page == Page::Settings && !open);
}

#[test]
fn the_palette_opens_while_typing_and_arrows_choose() {
    let mut t = start();
    t.app().focus_quick = true;
    t.steps();
    t.h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    t.steps();
    assert!(matches!(t.app().dialog, Dialog::Palette));
    let first = t.app().palette.hits[0].name.clone();
    t.h.key_press(egui::Key::ArrowDown);
    t.steps();
    assert_eq!(t.app().palette.at, 1);
    t.h.key_press(egui::Key::ArrowUp);
    t.h.key_press(egui::Key::ArrowUp);
    t.steps();
    let last = t.app().palette.hits.len() - 1;
    assert_eq!(t.app().palette.at, last, "around from {first}");
    t.h.key_press(egui::Key::Escape);
    t.steps();
    assert!(matches!(t.app().dialog, Dialog::None));
    // Back in the field it was opened from.
    t.h.get_by(|n| n.is_focused() && n.role() == Role::TextInput)
        .type_text("Water plants");
    t.steps();
    assert_eq!(t.app().quick, "Water plants");
}

#[test]
fn the_keys_that_can_follow_are_shown() {
    let mut t = start();
    t.h.event(egui::Event::Text("v".into()));
    t.h.step();
    assert!(!t.has("and then"), "not for somebody who knows the keys");
    t.h.run_steps(3);
    assert!(t.has("and then") && t.has("Priority matrix"));
    t.h.event(egui::Event::Text("m".into()));
    t.steps();
    assert!(t.app().mode == Mode::Matrix && !t.has("and then"));
    // Escape only closes the box.
    t.h.event(egui::Event::Text("g".into()));
    t.h.run_steps(3);
    assert!(t.has("Go to Today"));
    t.h.key_press(egui::Key::Escape);
    t.steps();
    assert!(!t.has("and then"));
    t.h.event(egui::Event::Text("t".into()));
    t.steps();
    assert!(t.app().mode == Mode::Matrix);
}

#[test]
fn shortcuts_can_be_changed_and_say_who_had_the_keys() {
    let mut t = harness_sized(demo_app(), 1240.0, 7000.0);
    t.app().page = Page::Settings;
    t.steps();
    t.click("Change the keys of Go to Today");
    assert!(t.has("New keys for Go to Today"));
    t.h.event(egui::Event::Text("q".into()));
    t.steps();
    assert!(t.has_text("Used by: Quick add"));
    t.h.get_by_role_and_label(Role::Button, "Save").click();
    t.steps();
    assert_eq!(t.app().keys_of("today").as_deref(), Some("Q"));
    assert_eq!(t.app().keys_of("quick-add"), None);
    t.h.event(egui::Event::Text("q".into()));
    t.steps();
    assert!(t.app().page == Page::Tasks && t.app().view == View::Today);

    // A combination, saved with Enter, that works at once.
    t.app().page = Page::Settings;
    t.steps();
    t.click("Change the keys of Logbook");
    t.h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::B);
    t.steps();
    t.h.key_press(egui::Key::Enter);
    t.steps();
    assert_eq!(t.app().keys_of("logbook").as_deref(), Some("Ctrl+Shift+B"));
    t.h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::B);
    t.steps();
    assert!(t.app().page == Page::Logbook);

    t.app().page = Page::Settings;
    t.steps();
    t.click("Reset all shortcuts");
    assert!(t.app().data.settings.shortcuts.is_empty());
}

#[test]
fn the_settings_search_leads_to_every_setting() {
    use dolisty::ui::settings_search::SETTINGS;
    let mut t = start();
    t.app().page = Page::Settings;
    t.steps();
    for (i, setting) in SETTINGS.iter().enumerate().filter(|(_, s)| s.shown()) {
        // The app lock needs a data file, which the demo does not have.
        if setting.section == "App lock" {
            continue;
        }
        let ctx = t.h.ctx.clone();
        t.app().open_setting(&ctx, i);
        t.steps();
        let lit = dolisty::ui::settings_search::lit(&ctx);
        assert!(
            setting.name == setting.section || lit == Some(setting.name),
            "{} is not marked on the page with .named(…)",
            setting.name
        );
        assert!(t.has(setting.name), "{} is not on screen", setting.name);
    }
}

#[test]
fn typing_in_the_settings_search_lists_what_fits() {
    for width in [1240.0, 420.0] {
        let mut t = harness_sized(demo_app(), width, 800.0);
        t.app().page = Page::Settings;
        t.steps();
        t.h.get_by_role_and_label(Role::TextInput, "Search settings").focus();
        t.steps();
        t.h.get_by(|n| n.is_focused() && n.role() == Role::TextInput)
            .type_text("pomodoro");
        t.steps();
        t.h.get_by_role_and_label(Role::Button, "Focus timer").click();
        t.steps();
        assert_eq!(
            dolisty::ui::settings_search::lit(&t.h.ctx),
            Some("Focus timer"),
            "{width} wide"
        );
    }
}

#[test]
fn nothing_moves_with_animations_off() {
    let mut t = start();
    assert!(t.h.ctx.global_style().animation_time > 0.0);
    t.app().data.settings.animations = false;
    t.steps();
    let style = t.h.ctx.global_style();
    assert_eq!(style.animation_time, 0.0);
    assert!(!style.visuals.text_cursor.blink);
    // Another theme brings its own style, and stays still.
    t.app().data.settings.theme = "dark".into();
    t.steps();
    assert_eq!(t.h.ctx.global_style().animation_time, 0.0);
}

#[test]
fn messages_and_dialogs_speak_to_screen_readers() {
    use eframe::egui::accesskit::Live;
    let mut t = start();
    t.app().toast("Saved.");
    t.steps();
    let live = t
        .h
        .query_all(egui_kittest::kittest::by().value("Saved."))
        .any(|n| n.accesskit_node().live() == Live::Polite);
    assert!(live, "a message is read out as it appears");

    // A question asked from the keyboard: it has a name, the keyboard is on
    // the button that changes nothing, and goes back afterwards.
    let id = t.task("Finish the brand book").id;
    t.app().selected.insert(id);
    t.steps();
    t.h.key_press(egui::Key::Delete);
    t.h.run_steps(6);
    t.h.get_by_role_and_label(Role::Dialog, "Delete \"Finish the brand book\"?");
    t.h.get_by(|n| n.is_focused() && n.label().as_deref() == Some("Cancel"));
    t.h.key_press(egui::Key::Enter);
    t.steps();
    assert!(matches!(t.app().dialog, Dialog::None));
    t.task("Finish the brand book");
}

#[test]
fn a_reminder_is_inside_the_window_for_a_screen_reader() {
    let mut t = start();
    t.app().test_reminder();
    t.steps();
    assert!(t.app().said().contains("This is how reminders look"));
    assert!(t.has("Dismiss"));
    // It waits: finding the button takes longer than 8 seconds.
    t.h.run_steps(60);
    t.h.run_steps(600);
    t.click("Dismiss");
    assert!(t.app().reminders.is_empty());
}

#[test]
fn the_first_start_asks_for_the_main_choices() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    assert!(store.is_new());
    let mut app = App::new(AppData::default(), Some(store));
    app.start_setup();
    let mut t = harness_sized(app, 420.0, 480.0);
    t.h.get_by_role_and_label(Role::Dialog, "Welcome to Dolisty");
    // Nor does the palette open over it.
    t.h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    t.steps();
    assert!(matches!(t.app().dialog, Dialog::None));
    t.h.get_by_role_and_label(Role::RadioButton, "Dark").click();
    t.steps();
    assert_eq!(t.app().data.settings.theme, "dark");
    // Shortcuts wait until it is closed.
    t.h.key_press(egui::Key::Comma);
    t.steps();
    assert_eq!(t.app().page, Page::Tasks);
    // The buttons are in a low window too.
    let button = t.h.get_by_label("Start using Dolisty").rect();
    assert!(button.bottom() < 480.0, "{button:?}");
    t.click("Start using Dolisty");
    assert!(!t.has("Welcome to Dolisty"));
    t.app().save_now();
    assert!(t.app().finish_saves(std::time::Duration::from_secs(20)));
    let store = Store::new(dir.path().to_path_buf());
    assert!(!store.is_new());
    assert_eq!(store.load().0.settings.theme, "dark");
}

#[test]
fn skipping_the_first_start_changes_nothing() {
    let mut app = demo_app();
    app.start_setup();
    let mut t = harness(app);
    t.h.get_by_role_and_label(Role::RadioButton, "Dark").click();
    t.steps();
    t.click("Skip");
    assert!(!t.has("Welcome to Dolisty"));
    assert_eq!(t.app().data.settings.theme, "light");
}

#[test]
fn profiles_are_made_switched_and_deleted() {
    let mut t = start();
    assert!(!t.has_text("Profile: "), "one profile needs no switch");
    t.app().act(Action::Answer(
        dolisty::ui::app::Prompt::NewProfile,
        "Work".into(),
    ));
    t.steps();
    t.app().data.settings.theme = "dark".into();
    t.steps();
    t.click("Profile: Work");
    t.click("Default");
    assert_eq!(t.app().data.settings.theme, "light");
    assert!(t.has("Profile: Default"));
    let work = t.app().profile_list()[1].0.clone();
    t.app().act(Action::UseProfile(work.clone()));
    t.steps();
    assert_eq!(t.app().data.settings.theme, "dark");
    t.app().act(Action::AskDeleteProfile(work));
    t.steps();
    t.click("Delete");
    assert_eq!(t.app().data.settings.theme, "light");
    assert!(!t.has_text("Profile: "));
}

#[test]
fn a_background_picture_is_kept_shown_and_removed() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(AppData::default(), Some(Store::new(dir.path().into())));
    app.data.settings.theme = "light".into();
    let mut t = harness(app);
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(64, 32, image::Rgb([0, 0, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let ctx = t.h.ctx.clone();
    t.app().pick_background(&ctx, png.into_inner());
    for _ in 0..200 {
        if t.app().has_backdrop() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        t.steps();
    }
    assert!(t.app().has_backdrop());
    let folder = dir.path().join("backgrounds");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    // A second profile shows the same picture until it gets its own.
    let work = t.app().data.settings.add_profile("Work");
    t.app().page = Page::Settings;
    t.steps();
    t.click("Remove picture");
    assert!(!t.app().has_backdrop());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    t.app().act(Action::UseProfile("default".into()));
    t.steps();
    t.app().act(Action::DeleteProfile(work));
    t.steps();
    t.click("Remove picture");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

/// The background work of a window that is minimized: no frame is drawn.
fn minimized(app: &mut App, focused: bool) -> egui::LogicOutput {
    let ctx = egui::Context::default();
    let mut input = egui::RawInput {
        focused,
        ..Default::default()
    };
    let window = input.viewports.entry(egui::ViewportId::ROOT).or_default();
    window.minimized = Some(true);
    window.occluded = Some(false);
    ctx.run_logic(&input, |ctx| app.background(ctx))
}

#[test]
fn a_minimized_window_saves_and_asks_for_one_frame_for_a_reminder() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(AppData::default(), Some(Store::new(dir.path().to_path_buf())));
    app.data.settings.notification_sound = false;
    app.act(Action::Add("Buy bulbs".into(), Default::default()));
    minimized(&mut app, false);
    assert!(app.data.tasks.iter().any(|t| t.title == "Buy bulbs"));
    std::thread::sleep(std::time::Duration::from_millis(700));
    minimized(&mut app, false);
    // Written on another thread.
    let start = std::time::Instant::now();
    let saved = || {
        std::fs::read_to_string(dir.path().join("data.json"))
            .is_ok_and(|text| text.contains("Buy bulbs"))
    };
    while !saved() && start.elapsed().as_secs() < 20 {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(saved());

    let asks = |out: egui::LogicOutput| {
        out.viewport_commands
            .values()
            .flatten()
            .filter(|c| **c == egui::ViewportCommand::RequestPaintWhileHidden)
            .count()
    };
    assert_eq!(asks(minimized(&mut app, false)), 0);
    app.fixed_now = Some(noon());
    app.test_reminder();
    assert_eq!(asks(minimized(&mut app, false)), 1);
    assert_eq!(asks(minimized(&mut app, false)), 0, "once for each reminder");
}

#[test]
fn a_minimized_window_locks_itself() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::new(dir.path().to_path_buf());
    let data = AppData::default();
    store.set_passcode_rounds(Some("2468"), &data, 10).unwrap();
    assert!(store.unlock("2468"));
    let mut app = App::new(data, Some(store));
    app.data.settings.lock_after_minutes = 0;
    minimized(&mut app, true);
    assert!(!app.is_locked());
    minimized(&mut app, false);
    assert!(app.is_locked());
}

#[test]
fn undo_works_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let open = || {
        let store = Store::new(dir.path().to_path_buf());
        let (data, note) = store.load();
        let mut app = App::new(data, Some(store));
        app.load_note = note;
        app.take_up_history();
        harness(app)
    };
    let mut t = open();
    t.type_into_quick_add("Buy milk");
    let id = t.task("Buy milk").id;
    t.app().act(Action::Priority(vec![id.clone()], 1));
    t.steps();
    t.app().act(Action::Delete(vec![id]));
    t.steps();
    t.app().shutdown();

    let mut t = open();
    assert!(t.app().data.tasks.is_empty());
    t.h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    t.steps();
    assert_eq!(t.task("Buy milk").priority, 1);
    t.app().act(Action::Undo);
    t.steps();
    assert_eq!(t.task("Buy milk").priority, 4);
    t.app().shutdown();

    let mut t = open();
    t.app().act(Action::Redo);
    t.steps();
    assert_eq!(t.task("Buy milk").priority, 1);

    // Deleting everything takes the steps along.
    t.app().act(Action::ClearAll);
    t.steps();
    t.app().shutdown();
    assert!(!dir.path().join("undo.jsonl").exists());
}

#[test]
fn an_error_on_a_page_leaves_the_rest_of_the_window_working() {
    let mut t = start();
    dolisty::crash::watch_this_thread(true);
    t.app().break_page();
    t.steps();
    t.h.get_by_label("List stopped because of an error.");
    // Another view is drawn again, and so is this one when asked.
    t.app().view = View::Inbox;
    t.steps();
    assert!(t.h.query_by_label("List stopped because of an error.").is_none());
    t.app().break_page();
    t.steps();
    t.click("Try again");
    assert!(t.h.query_by_label("List stopped because of an error.").is_none());
    dolisty::crash::watch_this_thread(false);
}

#[test]
fn a_crash_is_told_with_its_likely_cause_and_the_report() {
    let dir = tempfile::tempdir().unwrap();
    let reports = dir.path().join("reports");
    std::fs::create_dir_all(&reports).unwrap();
    let file = reports.join("crash-20261207-120000.txt");
    std::fs::write(&file, "Kind: crash\nWhen: 2026-12-07 12:00:00 +00:00\nDoing: Window > Calendar\nIn: nvoglv64.dll\n").unwrap();
    let mut app = App::new(AppData::default(), Some(Store::new(dir.path().into())));
    app.open_reports(dolisty::crash::Report::read(&file));
    let mut t = harness(app);
    t.h.get_by_label("Dolisty closed unexpectedly");
    t.h.get_by_label_contains("graphics driver (nvoglv64.dll)");
    t.click_first("2026-12-07 12:00  ·  Crash: Calendar");
    t.h.get_by_label("Report on GitHub…");
    t.steps();
    t.click("Delete all reports");
    assert!(!file.exists());
    t.click("Close");
    assert!(t.app().reports.is_none());
}

#[test]
fn the_title_bar_shows_how_sync_is_doing() {
    let mut t = start();
    assert!(t.app().sync_mark().is_none(), "no sync, no mark");
    t.app().data.settings.cloud.enabled = true;
    t.steps();
    t.click("Cloud sync: The passphrase is missing.");
    assert_eq!(t.app().page, Page::Integrations);
    assert!(t.has("Turn off and sign out"), "the details are open");
    t.app().data.settings.cloud.passphrase = "long enough".into();
    t.steps();
    assert!(t.has("Cloud sync: Waiting to sync."));
}

/// Runs the window's background work until `done`, or fails after a while.
fn work_until(app: &mut App, done: impl Fn(&App) -> bool) {
    for _ in 0..200 {
        minimized(app, true);
        if done(app) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("nothing came of it: {:?}", app.toast_texts());
}

#[test]
fn sign_ins_are_sealed_in_the_file_and_open_at_the_next_start() {
    use dolisty::core::secrets::SecretKey;
    use std::sync::Arc;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("data.json");
    let open = || {
        let store = Store::new(dir.path().to_path_buf());
        let (data, note) = store.load();
        assert_eq!(note, None);
        App::new(data, Some(store))
    };
    let mut old = AppData::default();
    old.settings.mail_inbox.password = "hush".into();
    Store::new(dir.path().to_path_buf()).save(&old).unwrap();
    assert!(std::fs::read_to_string(&file).unwrap().contains("hush"));

    // The first start with a credential store seals what was in the open.
    let key = SecretKey::random().unwrap();
    let source = {
        let key = key.clone();
        Arc::new(move || Ok(key.clone()))
    };
    let mut app = open();
    app.vault.source = Some(source.clone());
    work_until(&mut app, |_| {
        !std::fs::read_to_string(&file).unwrap().contains("hush")
    });
    assert_eq!(app.data.settings.mail_inbox.password, "hush");
    // Nor do the daily copies keep any in the open.
    let copies: Vec<_> = std::fs::read_dir(dir.path().join("good-copies"))
        .unwrap()
        .flatten()
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect();
    assert!(!copies.is_empty() && copies.iter().all(|c| !c.contains("hush")));

    // Another program (the command line) keeps them as they are.
    let outside = Store::new(dir.path().to_path_buf());
    let (data, _) = outside.load();
    assert_eq!(data.settings.mail_inbox.password, "");
    outside.save(&data).unwrap();

    // A store that takes its time: the tasks can be used and saved
    // meanwhile, and the sign-ins survive that.
    let (give, wait) = std::sync::mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let mut app = open();
    app.vault.source = Some(Arc::new(move || {
        wait.lock().unwrap().recv().unwrap();
        Ok(key.clone())
    }));
    app.act(Action::Add("Buy bulbs".into(), Default::default()));
    work_until(&mut app, |_| {
        std::fs::read_to_string(&file).unwrap().contains("Buy bulbs")
    });
    assert_eq!(app.data.settings.mail_inbox.password, "");
    give.send(()).unwrap();
    work_until(&mut app, |a| a.data.settings.mail_inbox.password == "hush");

    // Without the store the file keeps them for later, and says so.
    let mut app = open();
    app.vault.source = Some(Arc::new(|| Err("switched off".into())));
    work_until(&mut app, |a| {
        a.toast_texts().iter().any(|t| t.contains("switched off"))
    });
    app.save_now();
    let mut app = open();
    app.vault.source = Some(source);
    work_until(&mut app, |a| a.data.settings.mail_inbox.password == "hush");

    // On another computer the key is another one.
    let mut app = open();
    app.vault.source = Some(Arc::new(|| Ok(SecretKey::random().unwrap())));
    work_until(&mut app, |a| {
        a.toast_texts().iter().any(|t| t.contains("another computer"))
    });
}

/// Draw until a label is there.
fn until_shown(t: &mut T, label: &str) {
    for _ in 0..200 {
        t.steps();
        if t.h.query_all_by_label_contains(label).next().is_some() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("{label} did not come up: {:?}", t.app().toast_texts());
}

#[test]
fn a_backup_brings_everything_back_on_a_new_computer() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("backups");
    let start = |home: &str, data: AppData| App::new(data, Some(Store::new(dir.path().join(home))));

    let mut data = AppData::default();
    data.tasks.push(dolisty::core::model::Task::new("Buy bulbs"));
    data.settings.theme = "dark".into();
    data.settings.updated_at = Some(chrono::Utc::now());
    let auto = &mut data.settings.auto_export;
    auto.enabled = true;
    auto.folder = folder.display().to_string();
    auto.encrypt = true;
    let mut old = start("old", data);
    let stored = Store::new(dir.path().join("old"))
        .attach_bytes("bulb.txt", b"E27")
        .unwrap();
    // Encrypted without a password: nothing is written in the open.
    old.back_up_now();
    assert!(old.toast_texts().iter().any(|t| t.contains("password")));
    assert!(!folder.exists());
    old.data.settings.auto_export.password = "correct horse".into();
    old.back_up_now();
    work_until(&mut old, |a| {
        a.toast_texts().iter().any(|t| t.contains("written and checked"))
    });
    old.shutdown();
    let files: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().collect();
    assert_eq!(files.len(), 1);
    let file = files[0].path();
    assert!(file.display().to_string().ends_with(".zip.age"));

    let mut t = harness(start("new", AppData::default()));
    t.app().open_restore(Some(file));
    let field = "Backup password";
    until_shown(&mut t, field);
    for (password, then) in [
        ("wrong horse", "This is not the password"),
        ("correct horse", "1 attached file"),
    ] {
        t.h.get_by_role_and_label(Role::PasswordInput, field).focus();
        t.steps();
        t.h.get_by_role_and_label(Role::PasswordInput, field)
            .type_text(password);
        t.steps();
        t.click("Open");
        until_shown(&mut t, then);
    }
    t.click("Restore");
    until_shown(&mut t, "The backup is restored");
    let new = t.app();
    assert_eq!(new.data.tasks[0].title, "Buy bulbs");
    assert_eq!(new.data.settings.theme, "dark");
    assert_eq!(new.data.settings.auto_export.folder, "");
    let there = Store::new(dir.path().join("new"));
    assert_eq!(there.read_attachment(&stored).unwrap(), b"E27");
    new.act(Action::Undo);
    t.steps();
    assert!(t.app().data.tasks.is_empty());
}
