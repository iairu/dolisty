//! The window: its state, the actions the views ask for, keyboard
//! shortcuts, dialogs, toasts and the frame loop that ties them together.

use super::a11y;
use super::theme::{self, Pal};
use super::widgets;
use crate::core::history::History;
use crate::core::karma;
use crate::core::model::*;
use crate::core::ops::{self, AddContext, GroupBy, SortBy, Target, View};
use crate::core::parser;
#[cfg(not(target_arch = "wasm32"))]
use crate::core::saving;
use crate::core::store::{self, Store};
use crate::i18n::{t, tf, tn};
use chrono::{Duration, NaiveDate};
use eframe::egui::{self, vec2, Align2, Color32, CornerRadius, Id, Key, Pos2, Stroke, Ui};
use std::collections::{BTreeSet, HashSet};
use web_time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Tasks,
    Karma,
    History,
    Labels,
    Settings,
    Logbook,
    /// Deleted tasks, kept for 30 days.
    Trash,
    Stats,
    Templates,
    Habits,
    Focus,
    /// AI apps, webhooks, calendars, sync and the other connections.
    Integrations,
    /// The guided weekly review.
    Review,
}

impl Page {
    const ALL: [Page; 13] = [
        Page::Tasks,
        Page::Karma,
        Page::History,
        Page::Labels,
        Page::Settings,
        Page::Logbook,
        Page::Trash,
        Page::Stats,
        Page::Templates,
        Page::Habits,
        Page::Focus,
        Page::Integrations,
        Page::Review,
    ];

    /// The page by its name in the code, such as `Settings`.
    pub fn from_name(name: &str) -> Option<Page> {
        Page::ALL.into_iter().find(|p| format!("{p:?}") == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    List,
    Board,
    Calendar,
    /// Eisenhower matrix: urgent against important.
    Matrix,
    /// Gantt-style bars over five weeks.
    Timeline,
}

impl Mode {
    pub fn from_id(id: &str) -> Mode {
        match id {
            "board" => Mode::Board,
            "calendar" => Mode::Calendar,
            "matrix" => Mode::Matrix,
            "timeline" => Mode::Timeline,
            _ => Mode::List,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Mode::List => "list",
            Mode::Board => "board",
            Mode::Calendar => "calendar",
            Mode::Matrix => "matrix",
            Mode::Timeline => "timeline",
        }
    }
}

/// What a task carries while it is dragged.
pub const SIDEBAR_W: f32 = 264.0;

/// The three widths the window lays itself out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Room for everything: docked sidebar, every control in the header.
    Wide,
    /// Docked sidebar, compact rows, view options in one menu.
    Medium,
    /// The sidebar becomes a drawer behind the menu button.
    Narrow,
}

impl Layout {
    pub const NARROW_BELOW: f32 = 760.0;
    pub const MEDIUM_BELOW: f32 = 1100.0;

    pub fn for_width(width: f32) -> Layout {
        if width < Self::NARROW_BELOW {
            Layout::Narrow
        } else if width < Self::MEDIUM_BELOW {
            Layout::Medium
        } else {
            Layout::Wide
        }
    }
}

#[derive(Clone, Debug)]
pub struct TaskDrag(pub String);

#[derive(Clone, Debug, PartialEq)]
pub enum Prompt {
    NewProject(String),
    RenameProject(String),
    NewGroup,
    RenameGroup(String),
    NewSection(String),
    RenameSection(String),
    RenameTag(String),
    NewProfile,
    RenameProfile(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Export {
    Json,
    Csv,
    Ics,
    Outline,
    /// The tasks of the open view (or only the selected ones) as CSV.
    ViewCsv,
}

#[derive(Clone, Debug)]
pub enum Action {
    /// Several pasted lines: a dashed or indented list becomes tasks.
    AddOutline(String, AddContext),
    Go(View),
    GoPage(Page),
    SetMode(Mode),
    Add(String, AddContext),
    Toggle(String, Option<Pos2>),
    Open(String),
    /// Start or stop the timer of a task.
    StartTimer(String),
    StopTimer(String),
    /// Bring a task back from the trash, or delete it for good.
    Restore(String),
    DeleteForever(String),
    AskEmptyTrash,
    EmptyTrash,
    /// Print the open list (or save it as a PDF).
    Print,
    AskDelete(Vec<String>),
    Delete(Vec<String>),
    Complete(Vec<String>),
    /// Close tasks without doing them ("won't do").
    Cancel(Vec<String>),
    /// Put a finished project away, or bring it back.
    ArchiveProject(String, bool),
    Priority(Vec<String>, u8),
    Due(Vec<String>, Option<NaiveDate>),
    Move(Vec<String>, Option<String>, Option<String>),
    Drop(String, Target),
    /// A task dropped outside any task in the list (on a heading or below
    /// the rows): the drop's target, and out of its parent.
    DropOut(String, Target),
    SetParent(String, Option<String>),
    Duplicate(String),
    Collapse(String),
    Select(String),
    /// Shift-click: select every task shown between the last one clicked
    /// and this one.
    SelectRange(String),
    ClearSelection,
    Undo,
    Redo,
    Ask(Prompt, String),
    Answer(Prompt, String),
    AskDeleteProject(String),
    DeleteProject(String),
    DeleteGroup(String),
    ToggleGroup(String),
    DeleteSection(String),
    DeleteTag(String),
    Export(Export),
    Import,
    AskClearAll,
    ClearAll,
    OpenDataFolder,
    Toast(String),
    /// Park tasks for some day, or bring them back.
    Someday(Vec<String>, bool),
    /// Open the filter editor: a new filter, or one to change.
    EditFilter(Option<String>),
    SaveFilter(Option<String>, String, String),
    DeleteFilter(String),
    /// Save a task or a project as a template.
    SaveTemplate(Option<String>, Option<String>),
    FocusOn(String),
    PlanDay,
    /// Switch to another settings profile.
    UseProfile(String),
    AskDeleteProfile(String),
    DeleteProfile(String),
}

pub enum Dialog {
    None,
    QuickAdd,
    Cheatsheet,
    Palette,
    /// Bringing a backup back.
    #[cfg(not(target_arch = "wasm32"))]
    Restore,
    /// New keys for a command: the ones pressed so far.
    Shortcut {
        command: &'static str,
        presses: Vec<super::commands::Press>,
    },
    Confirm {
        title: String,
        body: String,
        confirm: String,
        action: Box<Action>,
    },
    Prompt {
        kind: Prompt,
        title: String,
        value: String,
    },
    /// A saved filter being made or changed.
    Filter {
        id: Option<String>,
        name: String,
        query: String,
    },
    /// Going through the day's tasks one at a time.
    PlanDay {
        ids: Vec<String>,
        at: usize,
        planned: usize,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    /// Notes, subtasks, files and comments on one page.
    Details,
    /// Priority, date, repeat, project and tags; a pane of its own when
    /// the window is wide.
    Properties,
    MindMap,
}

/// The open task and the text being typed into its fields.
pub struct Detail {
    pub id: String,
    pub tab: Tab,
    pub title: String,
    pub notes: String,
    pub preview: bool,
    /// Put the cursor in the notes on the next frame.
    pub focus_notes: bool,
    pub sub_input: String,
    pub comment_input: String,
    /// Filters the task's comments.
    pub comment_search: String,
    pub tag_input: String,
    pub assignee_input: String,
    pub due_input: String,
    pub time_input: String,
    pub repeat_input: String,
    pub deadline_input: String,
    pub start_input: String,
    /// Searches the tasks this one could wait on.
    pub blocker_input: String,
    pub duration_input: String,
    /// Time to log on the task, such as 15m.
    pub spent_input: String,
    pub reminder_input: String,
    pub month: NaiveDate,
    pub picker_open: bool,
    pub pan: egui::Vec2,
    pub zoom: f32,
    pub node: Option<String>,
    pub link_from: Option<String>,
}

pub(crate) struct Toast {
    pub(crate) text: String,
    until: f64,
    karma: bool,
}

struct Sparkle {
    origin: Pos2,
    angle: f32,
    speed: f32,
    born: f64,
    violet: bool,
}

pub struct App {
    pub data: AppData,
    pub store: Option<Store>,
    pub history: History,
    pub pal: Pal,
    pub view: View,
    pub page: Page,
    pub mode: Mode,
    /// Subtasks under a task's details show completed ones too, whatever
    /// the page's choice.
    pub completed_override: bool,
    /// The sidebar lists the archived projects.
    pub show_archived: bool,
    pub quick: String,
    pub search: String,
    pub selected: BTreeSet<String>,
    /// The task last clicked to select or deselect, where a shift-click
    /// range starts.
    pub select_anchor: Option<String>,
    /// The tasks the list (or matrix or board) showed this frame, top to
    /// bottom, for shift-click ranges.
    pub shown_rows: Vec<String>,
    pub detail: Option<Detail>,
    pub dialog: Dialog,
    pub dialog_text: String,
    pub actions: Vec<Action>,
    pub month: NaiveDate,
    pub week_view: bool,
    pub history_rows: usize,
    pub load_note: Option<String>,
    /// Draw the title bar and window buttons (the system ones are off).
    pub chrome: bool,
    /// The system draws the window's edges, corners and buttons (the Mac's
    /// red, yellow and green buttons at the top left, over Dolisty's own
    /// title bar): the bar leaves room for them and draws no buttons of
    /// its own.
    pub system_frame: bool,
    /// Where each task row and card was drawn this frame, for the click
    /// check in the real window (`DOLISTY_FLOW`); `None` when not kept.
    pub drawn_rows: Option<Vec<(&'static str, String, egui::Rect)>>,
    /// How wide the window is, set every frame.
    pub layout: Layout,
    /// The window is short: compact rows.
    pub short: bool,
    /// The sidebar drawer of a narrow window is open.
    pub drawer_open: bool,
    pub maximized: bool,
    /// Window commands asked for this frame; the window sends them on.
    pub window_cmd: Vec<egui::ViewportCommand>,
    /// Fixed "today" for tests and screenshots; the real clock otherwise.
    pub fixed_now: Option<chrono::NaiveDateTime>,
    pub(crate) focus_search: bool,
    pub focus_quick: bool,
    pub(crate) focus_dialog: bool,
    pub(crate) toasts: Vec<Toast>,
    sparkles: Vec<Sparkle>,
    /// Keys pressed that wait for the rest of their shortcut.
    pub(crate) pending: super::commands::Pending,
    pub palette: super::palette::Palette,
    pub(crate) motion: super::motion::Motion,
    pub(crate) a11y: super::a11y::Focus,
    notified: HashSet<String>,
    pub(crate) previews: super::preview::Cache,
    /// The picture behind the pages.
    pub(crate) backdrop: super::backdrop::Backdrop,
    /// The first start's choices, while they are asked for.
    pub(crate) setup: Option<super::setup::Setup>,
    /// The attached file shown large, by stored name.
    pub preview_open: Option<String>,
    /// Reminders waiting to be shown, the first one on screen.
    pub reminders: std::collections::VecDeque<super::reminder::Reminder>,
    /// Snoozed reminders: task id and when to show it again.
    pub snoozed: Vec<(String, chrono::NaiveDateTime)>,
    /// Reminders handed to the system's notifications (Windows).
    pub(crate) system: super::notify::SystemReminders,
    /// Stamps changed records so sync knows which copy is newer.
    pub(crate) tracker: crate::core::sync::Tracker,
    /// Sync with other computers, while it is switched on.
    pub(crate) sync: Option<crate::net::Sync>,
    /// Sync through Dropbox or WebDAV, while it is switched on.
    pub(crate) cloud: Option<crate::cloud::Sync>,
    /// The attached files on their way to and from other devices.
    pub files: Option<crate::core::files::Files>,
    /// The calendar feed in the cloud storage, while it is switched on.
    pub(crate) feed: Option<crate::cloud::feed::Feed>,
    pub cloud_ui: super::cloud::CloudUi,
    /// Calendar syncs with a CalDAV server that are on, by their id.
    pub(crate) caldav: Vec<(String, crate::cloud::caldav::Sync)>,
    /// Live .ics files that are on, by their id.
    pub(crate) live_files: std::collections::HashMap<String, super::caldav::LiveFile>,
    pub caldav_ui: super::caldav::CalDavUi,
    /// Other apps' events in the synced calendars, shown like followed
    /// calendars, by sync.
    pub(crate) caldav_events:
        std::collections::HashMap<String, Vec<crate::core::model::CalendarEvent>>,
    pub(crate) shares: crate::cloud::shares::Shares,
    pub share_ui: super::share::ShareUi,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) saver: saving::Saver,
    /// The time the data file had when this window last read or wrote it.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) file_written: Option<std::time::SystemTime>,
    pub(crate) last_file_check: Instant,
    /// When calendar files were last read, and which.
    pub(crate) calendars_read: Option<(Instant, Vec<String>)>,
    pub(crate) focus: super::more::FocusTimer,
    pub(crate) habit_draft: super::more::HabitDraft,
    pub(crate) logbook_search: String,
    pub(crate) logbook_rows: usize,
    pub(crate) stats_days: i64,
    /// Quick add was opened by the global shortcut while the window was
    /// hidden (true) or minimised (false): put it back afterwards.
    pub quick_return: Option<bool>,
    /// The window is hidden in the tray.
    pub hidden: bool,
    /// A frame was asked for to open a reminder over an unseen window.
    pub(crate) reminder_asked: bool,
    /// The free part of the screen Dolisty is on, read before a reminder
    /// opens.
    pub(crate) work_area: Option<crate::screen::WorkArea>,
    /// Where the open reminder window belongs.
    pub(crate) reminder_spot: Option<super::reminder::Spot>,
    pub(crate) dirty: bool,
    /// Why the last save did not work. It is tried again by itself, and
    /// the window says so until it works.
    pub save_trouble: Option<String>,
    /// The data file was there at the start but could not be read, so the
    /// open data is an empty start and not what is saved (see
    /// `App::read_again`).
    pub(crate) unread: bool,
    changed_at: Instant,
    last_due_check: Option<Instant>,
    #[cfg(not(target_arch = "wasm32"))]
    last_auto_export: Instant,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) backups: super::backups::Backups,
    applied_theme: Option<(Pal, u32, theme::Smooth)>,
    /// The language in use, and whether the fonts for every language are
    /// loaded (for the language list in Settings).
    applied_lang: Option<(String, theme::Letters)>,
    /// Ctrl with the mouse wheel: what is left of a zoom step.
    pub(crate) zoom_rest: f32,
    /// The list of installed fonts, while it is open.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) font_list: Option<super::fontlist::FontList>,
    /// The header width the full set of header controls needed when they
    /// last did not fit (longer labels in some languages); below it the
    /// header folds the view options into one menu.
    pub(crate) wide_header_needs: f32,
    /// The width the one-row view header needs (title, view switch and
    /// options side by side); below it the header takes two rows.
    pub(crate) header_row_needs: f32,
    /// The assistant pane's conversation and its Ollama connection.
    pub assistant: super::assistant::Assistant,
    /// The tasks as webhooks last saw them; `None` while none is on.
    pub(crate) hook_seen: Option<crate::core::webhook::Snapshot>,
    /// The integration open on the Integrations page.
    pub integration: super::connect::Integration,
    /// Parts that had an error (see `ui::reports`).
    pub(crate) stopped: super::reports::Stopped,
    /// Started safely: no sync, calendars, email or webhooks.
    pub safe: bool,
    /// The list of reports, while it is open.
    #[cfg(not(target_arch = "wasm32"))]
    pub reports: Option<super::reports::ReportsWindow>,
    /// Email to task: the looks at the mail folder.
    pub(crate) mail: super::mailbox::MailCheck,
    /// The daily look for a new version.
    pub updates: super::updates::Updates,
    /// App lock: whether the passcode is being asked for, and its forms.
    pub(crate) lock: super::lock::LockState,
    /// The weekly review's open step.
    pub(crate) review_step: usize,
    /// The key of the saved sign-ins.
    pub vault: super::vault::Vault,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) earlier_days: super::going_back::EarlierDays,
}

/// How long after a save that failed the next one is tried.
const SAVE_AGAIN_MS: u128 = 5_000;

/// The web app keeps little in the browser's storage, so there a file is
/// fetched only when it is asked for.
pub(crate) fn attached_files(store: &Store) -> crate::core::files::Files {
    let limit = if crate::WEB { 0 } else { u64::MAX };
    crate::core::files::Files::with_limit(store.dir.clone(), limit)
}

impl App {
    pub fn new(data: AppData, store: Option<Store>) -> App {
        let today = ops::today();
        let settings = data.settings.clone();
        let files = store.as_ref().map(attached_files);
        let unread = store.as_ref().is_some_and(|s| s.unreadable());
        #[cfg(not(target_arch = "wasm32"))]
        let file_written = store.as_ref().filter(|_| !unread).and_then(saving::modified);
        #[cfg(target_arch = "wasm32")]
        let file_written = None;
        crate::i18n::set(&settings.language);
        let store_locked = store.as_ref().is_some_and(|s| s.needs_passcode());
        App {
            store,
            history: History::default(),
            pal: Pal::light(),
            view: View::Inbox,
            page: Page::Tasks,
            mode: Mode::from_id(&settings.default_view),
            completed_override: false,
            show_archived: false,
            quick: String::new(),
            search: String::new(),
            selected: BTreeSet::new(),
            select_anchor: None,
            shown_rows: Vec::new(),
            detail: None,
            dialog: Dialog::None,
            dialog_text: String::new(),
            actions: Vec::new(),
            month: widgets::first_of_month(today),
            week_view: false,
            history_rows: 5,
            load_note: None,
            chrome: true,
            system_frame: false,
            drawn_rows: None,
            layout: Layout::Wide,
            short: false,
            drawer_open: false,
            maximized: false,
            window_cmd: Vec::new(),
            fixed_now: None,
            focus_search: false,
            focus_quick: false,
            focus_dialog: false,
            toasts: Vec::new(),
            sparkles: Vec::new(),
            pending: Default::default(),
            palette: Default::default(),
            motion: Default::default(),
            a11y: Default::default(),
            notified: HashSet::new(),
            previews: Default::default(),
            backdrop: Default::default(),
            setup: None,
            preview_open: None,
            reminders: Default::default(),
            snoozed: Vec::new(),
            system: Default::default(),
            tracker: crate::core::sync::Tracker::new(&data),
            sync: None,
            cloud: None,
            files,
            feed: None,
            cloud_ui: Default::default(),
            caldav: Vec::new(),
            live_files: Default::default(),
            caldav_ui: Default::default(),
            caldav_events: Default::default(),
            shares: Default::default(),
            share_ui: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            saver: Default::default(),
            file_written,
            last_file_check: Instant::now(),
            calendars_read: None,
            focus: Default::default(),
            habit_draft: Default::default(),
            logbook_search: String::new(),
            logbook_rows: 100,
            stats_days: 30,
            quick_return: None,
            hidden: false,
            reminder_asked: false,
            work_area: None,
            reminder_spot: None,
            dirty: false,
            save_trouble: None,
            unread,
            changed_at: Instant::now(),
            last_due_check: None,
            #[cfg(not(target_arch = "wasm32"))]
            last_auto_export: Instant::now(),
            #[cfg(not(target_arch = "wasm32"))]
            backups: Default::default(),
            applied_theme: None,
            applied_lang: None,
            zoom_rest: 0.0,
            #[cfg(not(target_arch = "wasm32"))]
            font_list: None,
            wide_header_needs: 0.0,
            header_row_needs: 0.0,
            assistant: Default::default(),
            hook_seen: None,
            integration: Default::default(),
            stopped: Default::default(),
            safe: false,
            #[cfg(not(target_arch = "wasm32"))]
            reports: None,
            mail: Default::default(),
            updates: Default::default(),
            lock: super::lock::LockState::new(store_locked),
            review_step: 0,
            vault: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            earlier_days: Default::default(),
            data,
        }
    }

    pub fn narrow(&self) -> bool {
        self.layout == Layout::Narrow
    }
    /// Compact rows: chosen in Settings, or automatic in a small window.
    pub fn compact(&self) -> bool {
        self.data.settings.compact_mode || self.auto_compact()
    }
    /// The window is small enough that compact rows are switched on for it.
    pub fn auto_compact(&self) -> bool {
        self.layout != Layout::Wide || self.short
    }
    /// Keyboard hints on buttons, left out when the window is small.
    pub fn hints(&self) -> bool {
        self.data.settings.keyboard_hints && self.layout == Layout::Wide
    }

    pub fn now(&self) -> chrono::NaiveDateTime {
        self.fixed_now.unwrap_or_else(ops::now)
    }
    pub fn today(&self) -> NaiveDate {
        self.now().date()
    }
    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }
    pub fn toast(&mut self, text: impl Into<String>) {
        let text = self.with_undo_keys(text.into());
        self.toasts.push(Toast {
            text,
            until: -1.0,
            karma: false,
        });
    }
    pub fn toast_texts(&self) -> Vec<&str> {
        self.toasts.iter().map(|t| t.text.as_str()).collect()
    }
    pub(crate) fn touch(&mut self) {
        self.dirty = true;
        self.changed_at = Instant::now();
    }
    /// Remember the data as it is, then change it.
    pub(crate) fn change(&mut self, label: &str, f: impl FnOnce(&mut AppData)) {
        self.history.checkpoint(label, &self.data);
        f(&mut self.data);
        self.touch();
    }
    /// Settings changes are saved but are not undo steps.
    /// The open page's grouping (its own, or the default one).
    pub fn group(&self) -> GroupBy {
        GroupBy::from_id(&self.data.settings.group_for(&self.view.sync_id()))
    }
    /// The open page's order (its own, or the default one).
    pub fn sort(&self) -> SortBy {
        SortBy::from_id(&self.data.settings.sort_for(&self.view.sync_id()))
    }
    /// Whether the open page shows completed tasks.
    pub fn show_completed(&self) -> bool {
        self.completed_override || self.data.settings.show_completed_for(&self.view.sync_id())
    }
    pub fn set_group(&mut self, group: GroupBy) {
        if group != self.group() {
            let key = self.view.sync_id();
            self.data.settings.view_prefs_mut(&key).group_by = Some(group.id().into());
            self.settings_changed();
        }
    }
    pub fn set_sort(&mut self, sort: SortBy) {
        if sort != self.sort() {
            let key = self.view.sync_id();
            self.data.settings.view_prefs_mut(&key).sort = Some(sort.id().into());
            self.settings_changed();
        }
    }
    pub fn set_show_completed(&mut self, show: bool) {
        let key = self.view.sync_id();
        self.data.settings.view_prefs_mut(&key).show_completed = Some(show);
        self.settings_changed();
    }
    pub fn toggle_completed(&mut self) {
        let show = self.show_completed();
        self.set_show_completed(!show);
    }

    pub fn settings_changed(&mut self) {
        self.data.settings.updated_at = Some(chrono::Utc::now());
        // Remember the last light and the last dark theme for the switch.
        let s = &mut self.data.settings;
        if s.theme != "system" {
            if theme::is_dark(&s.theme) {
                s.last_dark_theme = s.theme.clone();
            } else {
                s.last_light_theme = s.theme.clone();
            }
        }
        self.touch();
    }

    /// Switch between the last light and the last dark theme.
    pub fn flip_theme(&mut self) {
        let s = &mut self.data.settings;
        s.theme = if self.pal.dark {
            s.last_light_theme.clone()
        } else {
            s.last_dark_theme.clone()
        };
        self.settings_changed();
    }
    /// Hand the data to sync and save it. The writing is done on another
    /// thread; `take_saves` hears how it went.
    pub fn save_now(&mut self) {
        self.tracker.stamp(&mut self.data);
        if let Some(sync) = &mut self.sync {
            sync.publish(&self.data);
        }
        if let Some(cloud) = &mut self.cloud {
            cloud.publish(&self.data);
        }
        self.caldav_publish();
        self.shares.publish(&self.data);
        #[cfg(target_arch = "wasm32")]
        if let Some(store) = &self.store {
            if let Err(e) = store.save(&self.data) {
                self.save_failed(e.to_string());
                return;
            }
            store.save_history(&self.history, &self.data);
            self.save_trouble = None;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(store) = &self.store {
            let ics = self.data.settings.ics_export.trim();
            self.saver.save(saving::Job {
                store: store.clone(),
                data: self.data.clone(),
                seen: self.file_written,
                undo: self.history.save(&self.data),
                ics: (!ics.is_empty()).then(|| ics.into()),
            });
        }
        self.dirty = false;
        self.publish_feed();
        self.hooks_fire();
    }

    /// Still to be saved: `work_tick` tries again in a few seconds.
    pub(crate) fn save_failed(&mut self, error: String) {
        self.save_trouble = Some(error);
        self.dirty = true;
        self.changed_at = Instant::now();
    }

    /// Look at how the saves on the other thread went.
    #[cfg(not(target_arch = "wasm32"))]
    fn take_saves(&mut self) {
        for saved in self.saver.results() {
            match saved {
                saving::Saved::Done(at) => {
                    self.file_written = at;
                    self.save_trouble = None;
                }
                saving::Saved::Failed(error) => self.save_failed(error),
                saving::Saved::ChangedOutside => {
                    self.touch();
                    self.watch_disk();
                }
                saving::Saved::NoCalendar { path, error } => self.toast(tf!(
                    "Could not write the calendar file {path}: {error}",
                    path = path.display(),
                    error = error
                )),
            }
        }
    }

    /// Save what is not saved yet and wait for it, at most for `limit`.
    /// Returns whether everything is saved.
    pub fn finish_saves(&mut self, limit: std::time::Duration) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = limit;
            if self.dirty {
                self.save_now();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let end = Instant::now() + limit;
            loop {
                if self.dirty {
                    self.save_now();
                }
                let done = self
                    .saver
                    .wait(end.saturating_duration_since(Instant::now()));
                self.take_saves();
                if !self.dirty || !done || self.unread {
                    break;
                }
                // It failed, or another program's change came first.
                if self.save_trouble.is_some() {
                    if Instant::now() >= end {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
            }
        }
        !self.dirty
    }

    /// Take up the undo steps from before the restart. Not when the data
    /// could not be read: they belong to other data than what is shown.
    pub fn take_up_history(&mut self) {
        if let Some(store) = &self.store {
            if self.load_note.is_none() && !self.unread && !store.needs_passcode() {
                self.history = store.load_history(&self.data);
            }
        }
    }

    /// Over every page while the data file cannot be read or written: what
    /// is wrong, and that nothing is lost.
    fn trouble_strip(&mut self, ui: &mut Ui) {
        let unreadable = self.store.as_ref().is_some_and(|s| s.unreadable());
        let text = if unreadable {
            t("Your saved tasks cannot be read right now. Nothing is saved over them, and Dolisty tries again every few seconds. What you add until then joins them.").to_string()
        } else if let Some(error) = &self.save_trouble {
            tf!("Your latest changes could not be saved: {error} Dolisty tries again every few seconds.", error = format!("{}.", error.trim_end_matches('.')))
        } else {
            return;
        };
        let p = self.pal;
        egui::Panel::top("trouble")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.accent.gamma_multiply(if p.dark { 0.28 } else { 0.14 }))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(text)
                            .color(p.text)
                            .font(theme::body(13.0)),
                    )
                    .wrap(),
                );
            });
    }

    /// Where a task typed into quick add lands, given what is on screen.
    pub fn add_context(&self) -> AddContext {
        match &self.view {
            View::Project(id) => AddContext {
                project_id: Some(id.clone()),
                ..Default::default()
            },
            View::Today => AddContext {
                due_date: Some(self.today()),
                ..Default::default()
            },
            View::Tag(tag) => AddContext {
                tag: Some(tag.clone()),
                ..Default::default()
            },
            _ => AddContext::default(),
        }
    }

    pub fn view_title(&self) -> String {
        match (&self.page, &self.view) {
            (Page::Karma, _) => t("Karma & Activity").into(),
            (Page::History, _) => t("History Log").into(),
            (Page::Labels, _) => t("Tags").into(),
            (Page::Settings, _) => t("Settings").into(),
            (Page::Logbook, _) => t("Logbook").into(),
            (Page::Trash, _) => t("Trash").into(),
            (Page::Stats, _) => t("Statistics").into(),
            (Page::Templates, _) => t("Templates").into(),
            (Page::Habits, _) => t("Habits").into(),
            (Page::Focus, _) => t("Focus").into(),
            (Page::Integrations, _) => t("Integrations").into(),
            (Page::Review, _) => t("Weekly review").into(),
            (_, View::Inbox) => t("Inbox").into(),
            (_, View::Today) => t("Today").into(),
            (_, View::Upcoming) => t("Upcoming").into(),
            (_, View::Project(id)) => self.data.project_name(Some(id)),
            (_, View::Tag(tag)) => format!("@{tag}"),
            (_, View::Search(q)) => tf!("Search: {query}", query = q),
            (_, View::Someday) => t("Someday").into(),
            (_, View::Filter(id)) => self
                .data
                .filters
                .iter()
                .find(|f| f.id == *id)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| t("Filter").into()),
        }
    }

    pub fn open_detail(&mut self, id: &str) {
        let Some(task) = self.data.task(id) else {
            return;
        };
        self.detail = Some(Detail {
            id: id.to_string(),
            tab: Tab::Details,
            title: task.title.clone(),
            notes: task.notes.clone(),
            preview: !task.notes.is_empty(),
            focus_notes: false,
            sub_input: String::new(),
            comment_input: String::new(),
            comment_search: String::new(),
            tag_input: String::new(),
            assignee_input: String::new(),
            due_input: String::new(),
            time_input: task.due_time.clone().unwrap_or_default(),
            repeat_input: String::new(),
            deadline_input: String::new(),
            start_input: String::new(),
            blocker_input: String::new(),
            duration_input: task
                .duration
                .map(crate::core::parser::format_duration)
                .unwrap_or_default(),
            spent_input: String::new(),
            reminder_input: String::new(),
            month: widgets::first_of_month(task.due_date.unwrap_or_else(|| self.today())),
            picker_open: false,
            pan: egui::Vec2::ZERO,
            zoom: 1.0,
            node: None,
            link_from: None,
        });
    }

    /// Edit the open task. Consecutive edits to the same field share one undo step.
    pub fn edit_task(&mut self, id: &str, field: &str, change: impl FnOnce(&mut Task)) {
        self.history
            .checkpoint(&tf!("Edit {field}", field = field), &self.data);
        self.data.edit(id, field, change);
        self.touch();
    }
    /// Change a task without an undo step or a log entry (layout, typing).
    pub fn edit_quietly(&mut self, id: &str, change: impl FnOnce(&mut Task)) {
        if let Some(task) = self.data.task_mut(id) {
            change(task);
            self.touch();
        }
    }
    pub(crate) fn stamp_changes(&mut self) {
        self.tracker.stamp(&mut self.data);
    }
    pub(crate) fn reset_tracker(&mut self) {
        self.tracker.reset(&self.data);
    }
    pub fn checkpoint(&mut self, label: &str) {
        self.history.checkpoint(label, &self.data);
    }

    fn after_completion(&mut self, before: karma::Karma, at: Option<Pos2>) {
        let today = self.today();
        if self.data.settings.completion_sound && self.fixed_now.is_none() {
            crate::sound::play(crate::sound::Sound::Complete);
        }
        if self.data.settings.sparkles && self.animate() {
            if let Some(origin) = at {
                for i in 0..12 {
                    self.sparkles.push(Sparkle {
                        origin,
                        angle: i as f32 * std::f32::consts::FRAC_PI_6 + 0.2,
                        speed: 34.0 + (i % 3) as f32 * 14.0,
                        born: -1.0,
                        violet: self.data.settings.game_mode && i % 2 == 0,
                    });
                }
            }
        }
        let unlocked = karma::unlock_new(&mut self.data, today);
        if !self.data.settings.game_mode {
            return;
        }
        let after = karma::karma(&self.data, today);
        if after.level.level > before.level.level {
            self.toasts.push(Toast {
                text: tf!(
                    "Level {level}. Next level at {karma} karma.",
                    level = after.level.level,
                    karma = after.level.next
                ),
                until: -1.0,
                karma: true,
            });
        } else if before.today == 0 && after.today == 1 {
            self.toasts.push(Toast {
                text: tf!(
                    "Done. +{karma} karma. First one today.",
                    karma = karma::POINTS_PER_TASK
                ),
                until: -1.0,
                karma: true,
            });
        }
        if after.streak > before.streak && after.streak >= 2 {
            self.toasts.push(Toast {
                text: tn!("{n}-day streak.", "{n}-day streak.", after.streak),
                until: -1.0,
                karma: true,
            });
        }
        for a in unlocked {
            self.toasts.push(Toast {
                text: tf!(
                    "Unlocked: {title}. {description}.",
                    title = t(a.title),
                    description = t(a.description)
                ),
                until: -1.0,
                karma: true,
            });
        }
    }

    pub fn apply(&mut self, action: Action) {
        let now = self.now();
        match action {
            Action::Go(view) => {
                if !matches!(view, View::Search(_)) {
                    self.search.clear();
                }
                if let View::Project(id) = &view {
                    // A project opens the way it was last looked at.
                    if let Some(style) = self.data.project(id).map(|p| p.view_style.clone()) {
                        self.mode = if style == "board" {
                            Mode::Board
                        } else if self.mode == Mode::Board {
                            Mode::List
                        } else {
                            self.mode
                        };
                    }
                }
                self.view = view;
                self.page = Page::Tasks;
                self.selected.clear();
                self.drawer_open = false;
            }
            Action::GoPage(page) => {
                self.page = page;
                self.selected.clear();
                self.drawer_open = false;
            }
            Action::SetMode(mode) => {
                self.mode = mode;
                self.page = Page::Tasks;
                if let (View::Project(id), true) =
                    (self.view.clone(), matches!(mode, Mode::List | Mode::Board))
                {
                    if let Some(p) = self.data.projects.iter_mut().find(|p| p.id == id) {
                        p.view_style = if mode == Mode::Board {
                            "board".into()
                        } else {
                            "list".into()
                        };
                        self.touch();
                    }
                }
            }
            Action::AddOutline(text, ctx) => {
                self.history.checkpoint(t("Add pasted tasks"), &self.data);
                let n = crate::core::outline::add(&mut self.data, &text, &ctx, now);
                if n == 0 {
                    self.history.discard();
                    return;
                }
                self.touch();
                self.toast(tn!(
                    "Added {n} task from the pasted list. Ctrl+Z takes it back.",
                    "Added {n} tasks from the pasted list. Ctrl+Z takes them back.",
                    n
                ));
            }
            Action::Add(text, ctx) => {
                let parsed = parser::parse_in(&text, now, &self.data.project_names());
                if parsed.title.trim().is_empty() {
                    return;
                }
                self.history.checkpoint(t("Add task"), &self.data);
                if self.data.add_parsed(parsed, &ctx).is_some() {
                    self.touch();
                } else {
                    self.history.discard();
                }
            }
            Action::Toggle(id, at) => {
                let before = karma::karma(&self.data, now.date());
                let mut result = Default::default();
                self.change(t("Complete task"), |d| result = d.toggle(&id, now));
                let result: ops::Toggled = result;
                if result.completed {
                    self.after_completion(before, at);
                    if let Some(next) = result
                        .next_id
                        .as_deref()
                        .and_then(|n| self.data.task(n))
                        .and_then(|t| t.due_date)
                    {
                        self.toast(tf!(
                            "Repeats {day}.",
                            day = ops::day_label(next, now.date()).to_lowercase()
                        ));
                    }
                }
            }
            Action::Complete(ids) => {
                let before = karma::karma(&self.data, now.date());
                self.change(t("Complete tasks"), |d| {
                    for id in &ids {
                        if d.task(id).is_some_and(|t| !t.is_checked) {
                            d.toggle(id, now);
                        }
                    }
                });
                self.after_completion(before, None);
                self.selected.clear();
            }
            Action::Cancel(ids) => {
                let open: Vec<String> = ids
                    .into_iter()
                    .filter(|id| self.data.task(id).is_some_and(|t| !t.is_checked))
                    .collect();
                if open.is_empty() {
                    return;
                }
                self.change(t("Won't do"), |d| {
                    for id in &open {
                        d.cancel(id, now);
                    }
                });
                self.selected.clear();
                self.toast(tn!(
                    "{n} task marked as won't do. Ctrl+Z brings it back.",
                    "{n} tasks marked as won't do. Ctrl+Z brings them back.",
                    open.len()
                ));
            }
            Action::ArchiveProject(id, archived) => {
                let Some(name) = self.data.project(&id).map(|p| p.name.clone()) else {
                    return;
                };
                self.change(
                    if archived {
                        t("Archive project")
                    } else {
                        t("Unarchive project")
                    },
                    |d| d.archive_project(&id, archived),
                );
                self.toast(if archived {
                    tf!(
                        "\"{name}\" is archived. Find it under Archived projects.",
                        name = name
                    )
                } else {
                    tf!("\"{name}\" is back in the sidebar.", name = name)
                });
            }
            Action::Open(id) => self.open_detail(&id),
            Action::AskDelete(ids) => {
                if ids.is_empty() {
                    return;
                }
                if !self.data.settings.confirm_delete {
                    return self.apply(Action::Delete(ids));
                }
                let nested: usize = ids.iter().map(|id| self.data.descendants(id).len()).sum();
                let title = if ids.len() == 1 {
                    tf!(
                        "Delete \"{title}\"?",
                        title = self
                            .data
                            .task(&ids[0])
                            .map(|t| t.display_title().to_string())
                            .unwrap_or_default()
                    )
                } else {
                    tn!("Delete {n} task?", "Delete {n} tasks?", ids.len())
                };
                let body = if nested > 0 {
                    tn!(
                        "{n} subtask will be deleted too. You can undo this with Ctrl+Z.",
                        "{n} subtasks will be deleted too. You can undo this with Ctrl+Z.",
                        nested
                    )
                } else {
                    t("You can undo this with Ctrl+Z.").to_string()
                };
                let body = self.with_undo_keys(body);
                self.dialog = Dialog::Confirm {
                    title,
                    body,
                    confirm: t("Delete").into(),
                    action: Box::new(Action::Delete(ids)),
                };
            }
            Action::StartTimer(id) => {
                self.change(t("Start timer"), |d| {
                    d.start_timer(&id);
                });
            }
            Action::StopTimer(id) => {
                let mut added = None;
                self.change(t("Stop timer"), |d| added = d.stop_timer(&id));
                if let Some(minutes) = added {
                    self.toast(tf!(
                        "Logged {time}",
                        time = crate::core::parser::format_duration(minutes)
                    ));
                }
            }
            Action::Restore(id) => {
                let mut back = 0;
                self.change(t("Restore task"), |d| back = d.restore(&id));
                if back > 0 {
                    self.toast(t("Restored from the trash"));
                }
            }
            Action::DeleteForever(id) => {
                self.change(t("Delete for good"), |d| {
                    d.delete_forever(&id);
                });
                self.history.deleted_for_good();
            }
            Action::AskEmptyTrash => {
                self.dialog = Dialog::Confirm {
                    title: t("Empty the trash?").to_string(),
                    body: t("The tasks in it will be gone for good.").to_string(),
                    confirm: t("Empty trash").to_string(),
                    action: Box::new(Action::EmptyTrash),
                };
            }
            Action::EmptyTrash => {
                self.change(t("Empty trash"), |d| {
                    d.empty_trash();
                });
                self.history.deleted_for_good();
            }
            Action::Print => self.print_list(),
            Action::Delete(ids) => {
                let mut removed = 0;
                self.change(t("Delete task"), |d| {
                    for id in &ids {
                        removed += d.delete_task(id);
                    }
                });
                if self
                    .detail
                    .as_ref()
                    .is_some_and(|d| self.data.task(&d.id).is_none())
                {
                    self.detail = None;
                }
                self.selected.clear();
                self.toast(tn!(
                    "Deleted {n} task. Ctrl+Z brings it back.",
                    "Deleted {n} tasks. Ctrl+Z brings them back.",
                    removed
                ));
            }
            Action::Priority(ids, priority) => {
                self.change(t("Change priority"), |d| {
                    for id in &ids {
                        d.edit(id, "priority", |t| t.priority = priority);
                    }
                });
            }
            Action::Due(ids, date) => {
                self.change(t("Change date"), |d| {
                    for id in &ids {
                        d.edit(id, "dueDate", |t| t.due_date = date);
                    }
                });
            }
            Action::Move(ids, project, section) => {
                self.change(t("Move task"), |d| {
                    for id in &ids {
                        d.move_task(id, project.clone(), section.clone());
                    }
                });
                self.selected.clear();
            }
            Action::Drop(id, target) => {
                if target != Target::Nothing {
                    self.change(t("Move task"), |d| d.apply_target(&id, &target));
                }
            }
            Action::DropOut(id, target) => {
                self.change(t("Move task"), |d| {
                    d.apply_target(&id, &target);
                    if d.task(&id).is_some_and(|t| t.parent_id.is_some()) {
                        d.set_parent(&id, None);
                    }
                });
            }
            Action::SetParent(id, parent) => {
                let mut ok = false;
                self.change(t("Nest task"), |d| {
                    ok = d.set_parent(&id, parent.as_deref())
                });
                if !ok {
                    self.history.discard();
                    self.toast(t("A task cannot go under one of its own subtasks."));
                }
            }
            Action::Duplicate(id) => self.change(t("Duplicate task"), |d| {
                d.duplicate_task(&id);
            }),
            Action::Collapse(id) => self.edit_quietly(&id, |t| t.collapsed = !t.collapsed),
            Action::Select(id) => {
                if !self.selected.remove(&id) {
                    self.selected.insert(id.clone());
                }
                self.select_anchor = Some(id);
            }
            Action::SelectRange(id) => {
                let range = self
                    .select_anchor
                    .as_deref()
                    .filter(|_| !self.selected.is_empty())
                    .and_then(|anchor| range_between(&self.shown_rows, anchor, &id));
                match range {
                    Some(ids) => self.selected.extend(ids),
                    None => {
                        self.selected.insert(id.clone());
                        self.select_anchor = Some(id);
                    }
                }
            }
            Action::ClearSelection => {
                self.selected.clear();
                self.select_anchor = None;
            }
            Action::Undo => match self.history.undo(&mut self.data) {
                Some(label) => {
                    self.touch();
                    self.after_history();
                    self.toast(tf!("Undone: {label}.", label = label));
                }
                None => self.toast(t("Nothing to undo.")),
            },
            Action::Redo => match self.history.redo(&mut self.data) {
                Some(label) => {
                    self.touch();
                    self.after_history();
                    self.toast(tf!("Redone: {label}.", label = label));
                }
                None => self.toast(t("Nothing to redo.")),
            },
            Action::Ask(kind, value) => {
                let title = match &kind {
                    Prompt::NewProject(_) => t("New project"),
                    Prompt::RenameProject(_) => t("Rename project"),
                    Prompt::NewGroup => t("New project group"),
                    Prompt::RenameGroup(_) => t("Rename group"),
                    Prompt::NewSection(_) => t("New section"),
                    Prompt::RenameSection(_) => t("Rename section"),
                    Prompt::RenameTag(_) => t("Rename tag"),
                    Prompt::NewProfile => t("New profile"),
                    Prompt::RenameProfile(_) => t("Rename profile"),
                };
                self.dialog = Dialog::Prompt {
                    kind,
                    title: title.into(),
                    value,
                };
                self.focus_dialog = true;
            }
            Action::Answer(kind, value) => {
                let value = value.trim().to_string();
                if value.is_empty() {
                    return;
                }
                match kind {
                    Prompt::NewProject(group) => {
                        let mut id = String::new();
                        self.change(t("Add project"), |d| id = d.add_project(&value, &group));
                        self.apply(Action::Go(View::Project(id)));
                    }
                    Prompt::RenameProject(id) => self.change(t("Rename project"), |d| {
                        if let Some(p) = d.projects.iter_mut().find(|p| p.id == id) {
                            p.name = value;
                        }
                    }),
                    Prompt::NewGroup => self.change(t("Add group"), |d| {
                        d.add_group(&value);
                    }),
                    Prompt::RenameGroup(id) => self.change(t("Rename group"), |d| {
                        if let Some(g) = d.project_groups.iter_mut().find(|g| g.id == id) {
                            g.name = value;
                        }
                    }),
                    Prompt::NewSection(project) => self.change(t("Add section"), |d| {
                        d.add_section(&project, &value);
                    }),
                    Prompt::RenameSection(id) => self.change(t("Rename section"), |d| {
                        if let Some(s) = d.sections.iter_mut().find(|s| s.id == id) {
                            s.name = value;
                        }
                    }),
                    Prompt::NewProfile => {
                        self.data.settings.add_profile(&value);
                        self.settings_changed();
                        self.toast(tf!("Now using the profile \"{name}\".", name = value));
                    }
                    Prompt::RenameProfile(id) => {
                        self.data.settings.rename_profile(&id, &value);
                        self.settings_changed();
                    }
                    Prompt::RenameTag(old) => {
                        let new = value.trim_start_matches('@').replace(' ', "-");
                        self.change(t("Rename tag"), |d| {
                            for t in &mut d.tasks {
                                if let Some(i) = t.tags.iter().position(|x| *x == old) {
                                    if t.tags.contains(&new) {
                                        t.tags.remove(i);
                                    } else {
                                        t.tags[i] = new.clone();
                                    }
                                }
                            }
                        });
                        if self.view == View::Tag(old) {
                            self.view = View::Tag(new);
                        }
                    }
                }
            }
            Action::AskDeleteProject(id) => {
                let name = self.data.project_name(Some(&id));
                let count = self
                    .data
                    .tasks
                    .iter()
                    .filter(|t| t.project_id.as_deref() == Some(id.as_str()))
                    .count();
                let body = if count > 0 {
                    tn!(
                        "Its {n} task moves to the Inbox.",
                        "Its {n} tasks move to the Inbox.",
                        count
                    )
                } else {
                    t("It has no tasks.").to_string()
                };
                self.dialog = Dialog::Confirm {
                    title: tf!("Delete project \"{name}\"?", name = name),
                    body,
                    confirm: t("Delete project").into(),
                    action: Box::new(Action::DeleteProject(id)),
                };
            }
            Action::DeleteProject(id) => {
                self.change(t("Delete project"), |d| d.delete_project(&id));
                if self.view == View::Project(id) {
                    self.view = View::Inbox;
                }
            }
            Action::DeleteGroup(id) => self.change(t("Delete group"), |d| d.delete_group(&id)),
            Action::ToggleGroup(id) => {
                if let Some(g) = self.data.project_groups.iter_mut().find(|g| g.id == id) {
                    g.is_collapsed = !g.is_collapsed;
                    self.touch();
                }
            }
            Action::DeleteSection(id) => {
                self.change(t("Delete section"), |d| d.delete_section(&id))
            }
            Action::DeleteTag(tag) => {
                self.change(t("Delete tag"), |d| {
                    for t in &mut d.tasks {
                        t.tags.retain(|x| *x != tag);
                    }
                });
                if self.view == View::Tag(tag) {
                    self.view = View::Inbox;
                }
            }
            Action::Export(kind) => self.export(kind),
            Action::Import => self.import(),
            Action::AskClearAll => {
                self.dialog = Dialog::Confirm {
                    title: t("Delete all data?").into(),
                    body: tf!("This removes {tasks} tasks, {projects} projects and all karma. Export a backup first if you might want them back. This cannot be undone.", tasks = self.data.tasks.len(), projects = self.data.projects.len()),
                    confirm: t("Delete everything").into(),
                    action: Box::new(Action::ClearAll),
                };
            }
            Action::ClearAll if self.unread => {
                self.toast(t(store::UNREADABLE_NOTE));
            }
            Action::ClearAll => {
                let mut settings = self.data.settings.clone();
                // Erase means erase: attached files go too, and sync stops so
                // paired devices cannot send the deleted tasks straight back.
                settings.sync.enabled = false;
                settings.cloud.enabled = false;
                // Calendar sync would delete the tasks' events too: stop it
                // and forget which item was which.
                for c in settings.calendar_syncs.iter_mut() {
                    c.enabled = false;
                    c.links.clear();
                }
                if let Some(store) = &self.store {
                    store.remove_all_attachments();
                }
                self.data = AppData {
                    settings,
                    ..AppData::default()
                };
                self.history = History::default();
                self.detail = None;
                self.selected.clear();
                self.view = View::Inbox;
                // Saved first: saving keeps a copy of what was there before.
                self.touch();
                self.finish_saves(std::time::Duration::from_secs(5));
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(store) = &self.store {
                    store.remove_good_copies();
                }
                self.toast(t("All data deleted."));
            }
            Action::OpenDataFolder =>
            {
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(store) = &self.store {
                    let _ = std::fs::create_dir_all(&store.dir);
                    if let Err(e) = open::that(&store.dir) {
                        self.toast(tf!(
                            "Could not open {path}: {error}",
                            path = store.dir.display(),
                            error = e
                        ));
                    }
                }
            }
            Action::Toast(text) => self.toast(text),
            Action::UseProfile(id) => self.use_profile(&id),
            Action::AskDeleteProfile(id) => self.ask_delete_profile(id),
            Action::DeleteProfile(id) => self.delete_profile(&id),
            other => self.apply_more(other),
        }
    }

    /// After undo or redo the open task or the current project may be gone.
    pub(crate) fn after_history(&mut self) {
        if self
            .detail
            .as_ref()
            .is_some_and(|d| self.data.task(&d.id).is_none())
        {
            self.detail = None;
        } else if let Some(id) = self.detail.as_ref().map(|d| d.id.clone()) {
            let (tab, pan, zoom) = self
                .detail
                .as_ref()
                .map(|d| (d.tab, d.pan, d.zoom))
                .unwrap_or((Tab::Details, egui::Vec2::ZERO, 1.0));
            self.open_detail(&id);
            if let Some(d) = &mut self.detail {
                d.tab = tab;
                d.pan = pan;
                d.zoom = zoom;
            }
        }
        if let View::Project(id) = &self.view {
            if self.data.project(id).is_none() {
                self.view = View::Inbox;
            }
        }
        self.selected
            .retain(|id| self.data.tasks.iter().any(|t| t.id == *id));
    }

    fn export(&mut self, kind: Export) {
        let (text, name, filter) = match kind {
            Export::Json => (
                store::export_json(&self.data),
                format!("dolisty_backup_{}.json", self.today()),
                "json",
            ),
            Export::Csv => (
                store::export_csv(&self.data),
                format!("dolisty_export_{}.csv", self.today()),
                "csv",
            ),
            Export::Ics => (
                crate::core::ics::export(&self.data),
                "dolisty.ics".to_string(),
                "ics",
            ),
            Export::Outline => (
                crate::core::outline::export(&self.data, self.show_completed()),
                format!("dolisty_tasks_{}.txt", self.today()),
                "txt",
            ),
            Export::ViewCsv => {
                let ids = self.export_ids();
                if ids.is_empty() {
                    self.toast(t("No tasks to export in this view."));
                    return;
                }
                let tasks: Vec<&crate::core::model::Task> =
                    ids.iter().filter_map(|id| self.data.task(id)).collect();
                (
                    store::export_csv_tasks(&self.data, &tasks),
                    format!(
                        "dolisty_{}_{}.csv",
                        file_slug(&self.view_title()),
                        self.today()
                    ),
                    "csv",
                )
            }
        };
        self.save_file(&name, filter, text.as_bytes());
    }

    /// The tasks the open view shows, in its order (by its grouping and
    /// sort, each task followed by its subtasks, folded ones included).
    pub fn view_task_ids(&self) -> Vec<String> {
        let groups = self.data.grouped(
            &self.view,
            self.group(),
            self.sort(),
            self.today(),
            self.show_completed(),
        );
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        fn walk(
            app: &App,
            id: &str,
            depth: usize,
            out: &mut Vec<String>,
            seen: &mut std::collections::HashSet<String>,
        ) {
            if depth > 12 || app.data.task(id).is_none() || !seen.insert(id.to_string()) {
                return;
            }
            out.push(id.to_string());
            for child in app.data.children(id) {
                if child.is_checked && !app.show_completed() {
                    continue;
                }
                walk(app, &child.id, depth + 1, out, seen);
            }
        }
        for group in &groups {
            for id in &group.task_ids {
                walk(self, id, 0, &mut out, &mut seen);
            }
        }
        out
    }

    /// What "Export to CSV" writes: the selected tasks when some are
    /// selected, otherwise every task in the view; in the view's order.
    pub fn export_ids(&self) -> Vec<String> {
        let all = self.view_task_ids();
        if self.selected.is_empty() {
            return all;
        }
        let mut out: Vec<String> = all
            .into_iter()
            .filter(|id| self.selected.contains(id))
            .collect();
        // Selected tasks the view no longer shows go last.
        for id in &self.selected {
            if !out.contains(id) && self.data.task(id).is_some() {
                out.push(id.clone());
            }
        }
        out
    }

    /// Ask where to keep a file and write it there. In the browser the file
    /// is downloaded.
    pub(crate) fn save_file(&mut self, name: &str, filter: &str, bytes: &[u8]) {
        #[cfg(target_arch = "wasm32")]
        {
            let mime = match filter {
                "json" => "application/json",
                "csv" => "text/csv",
                "ics" => "text/calendar",
                "txt" => "text/plain",
                _ => "application/octet-stream",
            };
            match crate::web::download(name, bytes, mime) {
                Ok(()) => self.toast(tf!("Downloaded {name}.", name = name)),
                Err(e) => self.toast(e),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(path) = crate::freeze::file_dialog()
                .set_file_name(name)
                .add_filter(filter, &[filter])
                .save_file()
            else {
                return;
            };
            match crate::core::safe_write::write_export(&path, bytes) {
                Ok(()) => self.toast(tf!("Exported to {path}.", path = path.display())),
                Err(e) => self.toast(tf!(
                    "Could not write {path}: {error}",
                    path = path.display(),
                    error = e
                )),
            }
        }
    }

    /// Take in a file that was picked for importing.
    pub(crate) fn import_file(&mut self, name: &str, bytes: &[u8]) {
        let text = String::from_utf8_lossy(bytes).into_owned();
        if name.to_lowercase().ends_with(".json") {
            self.import_text(&text);
        } else {
            self.import_other(name, &text);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn import(&mut self) {
        crate::web::pick_files(
            crate::web::Purpose::Import,
            ".json,.csv,.ics,.txt,.md,application/json,text/csv,text/calendar,text/plain,text/markdown",
            true,
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn import(&mut self) {
        let Some(paths) = crate::freeze::file_dialog()
            .add_filter(
                t("Dolisty backup, Todoist, TickTick, CSV, .ics or a text list"),
                &["json", "csv", "ics", "txt", "md", "zip", "age"],
            )
            .pick_files()
        else {
            return;
        };
        for path in paths {
            // A backup of auto export has everything: it replaces, and asks.
            let kind = path.extension().unwrap_or_default().to_ascii_lowercase();
            if kind == "zip" || kind == "age" {
                self.open_restore(Some(path));
                continue;
            }
            let text = match std::fs::read(&path) {
                Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                Err(e) => {
                    self.toast(tf!(
                        "Could not read {path}: {error}",
                        path = path.display(),
                        error = e
                    ));
                    continue;
                }
            };
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.import_file(&name, text.as_bytes());
        }
    }

    /// Tasks from another app's export.
    pub fn import_other(&mut self, name: &str, text: &str) {
        match crate::core::import::read(name, text, self.now()) {
            Ok(batch) => {
                let format = batch.format;
                let mut got = Default::default();
                self.change(t("Import"), |d| got = crate::core::import::apply(d, batch));
                let got: crate::core::import::Summary = got;
                self.toast(if got.projects > 0 {
                    tn!(
                        "Imported {n} task from {format}, into {projects} new projects.",
                        "Imported {n} tasks from {format}, into {projects} new projects.",
                        got.tasks,
                        format = format,
                        projects = got.projects
                    )
                } else {
                    tn!(
                        "Imported {n} task from {format}.",
                        "Imported {n} tasks from {format}.",
                        got.tasks,
                        format = format
                    )
                });
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn import_text(&mut self, text: &str) {
        self.history.checkpoint(t("Import"), &self.data);
        match store::import_json(&mut self.data, text) {
            Ok(got) => {
                self.touch();
                self.toast(tf!(
                    "Imported {added} new and {updated} updated tasks, {projects} new projects.",
                    added = got.tasks_added,
                    updated = got.tasks_updated,
                    projects = got.projects
                ));
            }
            Err(e) => {
                self.history.discard();
                self.toast(e);
            }
        }
    }

    /// The interface font picked in Settings and how smooth its letters are.
    fn letters(&self) -> theme::Letters {
        theme::Letters {
            smooth: theme::Smooth::from_setting(&self.data.settings.smooth_font),
            #[cfg(not(target_arch = "wasm32"))]
            faces: match self.data.settings.interface_font.as_str() {
                "" => None,
                name => match crate::fonts::faces(name) {
                    crate::fonts::Answer::Ready(faces) => Some(faces),
                    // Dolisty's own until it is read, or when it is gone.
                    _ => None,
                },
            },
        }
    }

    /// The interface language, and the fonts for it.
    fn lang_tick(&mut self, ctx: &egui::Context) {
        let code = crate::i18n::resolve(&self.data.settings.language);
        crate::i18n::set(&code);
        let want = (code, self.letters());
        if self.applied_lang.as_ref() == Some(&want) {
            return;
        }
        let script = crate::i18n::current().script;
        // Arabic and Hebrew: text right to left (set before any text is laid
        // out again; the fonts below clear the laid-out text).
        let was_rtl = egui::epaint::text::bidi::rtl_interface();
        egui::epaint::text::bidi::set_rtl_interface(script.is_rtl());
        if script.is_rtl() {
            super::mirror::install(ctx);
        }
        let had_extra = self.applied_lang.as_ref().is_some_and(|(c, letters)| {
            *letters != want.1
                || crate::i18n::by_code(c)
                    .is_some_and(|l| l.script != crate::i18n::Script::Bundled)
        });
        let extra = script != crate::i18n::Script::Bundled;
        if extra || had_extra || was_rtl || want.1 != theme::Letters::default() {
            let scripts = if extra { vec![script] } else { Vec::new() };
            theme::install_fonts_with(ctx, &scripts, &want.1);
        }
        self.applied_lang = Some(want);
    }

    /// Everything that goes on whether the window is seen or not: saving,
    /// sync, due reminders, locking and auto export. The window calls this
    /// from `eframe::App::logic`, which also runs while it is minimized or
    /// covered, when nothing is drawn. So nothing here may draw.
    pub fn background(&mut self, ctx: &egui::Context) {
        let (unseen, focused) = ctx.input(|i| {
            (
                i.viewport().visible() == Some(false),
                // `i.focused` is only brought up to date by a drawn frame.
                i.raw.focused,
            )
        });
        let unseen = unseen || self.hidden;
        crate::i18n::set(&crate::i18n::resolve(&self.data.settings.language));
        if unseen {
            self.lock_if_away(focused);
        }
        // Locked since the start: the data file has not been read yet.
        if self.lock.locked && self.lock.at_start {
            return;
        }
        self.work_tick(ctx);
        if self.lock.locked {
            return;
        }
        if unseen {
            self.do_actions(ctx);
            // Nobody sees the messages yet; `draw_toasts` keeps the last few.
            let extra = self.toasts.len().saturating_sub(4);
            self.toasts.drain(..extra);
        }
        // A reminder has a window of its own, but egui opens it while the
        // main window is drawn: ask for that once. From then on the open
        // reminder keeps the frames coming.
        let waiting = unseen && !self.reminders.is_empty();
        if waiting && !self.reminder_asked {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
        self.reminder_asked = waiting;
    }

    /// Bring the window back from the tray or the taskbar, to the front.
    pub(crate) fn show_window(&mut self) {
        self.hidden = false;
        self.window_cmd.extend([
            egui::ViewportCommand::Visible(true),
            egui::ViewportCommand::Minimized(false),
            egui::ViewportCommand::Focus,
        ]);
        // Wayland lets no program raise its own window: ask the desktop to
        // bring it forward (KDE does; GNOME says Dolisty is ready).
        if crate::hotkey::wayland() {
            self.window_cmd
                .push(egui::ViewportCommand::RequestUserAttention(
                    egui::UserAttentionType::Informational,
                ));
        }
    }

    /// The theme, text size and language as Settings want them.
    pub(crate) fn looks_tick(&mut self, ctx: &egui::Context) {
        self.zoom_input(ctx);
        let system_dark = ctx
            .system_theme()
            .map(|t| t == egui::Theme::Dark)
            .unwrap_or(false);
        let s = &self.data.settings;
        let pal = theme::palette_with(
            &s.theme,
            system_dark,
            &s.last_light_theme,
            &s.last_dark_theme,
        );
        self.backdrop_tick(ctx);
        let s = &self.data.settings;
        let zoom = super::zoom::percent(s);
        let smooth = theme::Smooth::from_setting(&s.smooth_font);
        let restyled = self.applied_theme != Some((pal, zoom, smooth));
        if restyled {
            self.pal = pal;
            theme::apply(ctx, &pal, smooth);
            ctx.set_zoom_factor(super::zoom::factor(&self.data.settings));
            self.applied_theme = Some((pal, zoom, smooth));
        }
        self.motion_tick(ctx, restyled);
        self.lang_tick(ctx);
    }

    /// Saving, sync, reminders and the other work that goes on in the
    /// background (also while the app is locked).
    pub(crate) fn work_tick(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let wake = ctx.clone();
            self.saver.on_saved(move || wake.request_repaint());
            self.take_saves();
        }
        // A safe start leaves out whatever talks to other computers.
        let opened = self.vault_tick(ctx);
        if !opened || self.safe {
            self.watch_file();
        } else {
            self.job(&"Sync", |a| {
                a.sync_tick(ctx);
                a.cloud_tick(ctx);
            });
            self.job(&"Calendars", |a| a.caldav_tick(ctx));
            self.job(&"Sharing", |a| a.share_tick(ctx));
            self.job(&"Email", |a| a.mail_tick(ctx));
        }
        if !self.safe {
            self.job(&"Webhooks", App::hooks_tick);
            self.job(&"Files", |a| {
                a.attached_tick(ctx);
                a.files_tick();
            });
        }
        self.job(&"Focus", |a| {
            a.focus_tick(ctx);
            a.plan_day_tick();
        });
        // In safe mode too: a newer version may be the cure.
        self.job(&"About", |a| a.update_tick(ctx));
        #[cfg(target_arch = "wasm32")]
        self.web_tick(ctx);
        // A browser tab can be closed at any moment, so the web app saves
        // sooner.
        let wait = match self.save_trouble {
            Some(_) => SAVE_AGAIN_MS,
            None if crate::WEB => 150,
            None => 600,
        };
        if self.dirty && self.changed_at.elapsed().as_millis() > wait {
            self.job(&"Saving", App::save_now);
        }
        if self.dirty {
            ctx.request_repaint_after(std::time::Duration::from_millis(if crate::WEB {
                200
            } else {
                700
            }));
        }
        if self.fixed_now.is_none()
            && self
                .last_due_check
                .is_none_or(|t| t.elapsed().as_secs() >= 20)
        {
            let first = self.last_due_check.is_none();
            self.last_due_check = Some(Instant::now());
            self.job(&"Reminders", |a| a.check_due(first));
        }
        #[cfg(target_os = "linux")]
        self.system.ctx.get_or_insert_with(|| ctx.clone());
        self.job(&"Reminders", App::system_tick);
        self.open_requests();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.job(&"Auto export", |a| a.backup_tick(ctx));
            let every = self.data.settings.auto_export.interval_minutes.max(1) as u64 * 60;
            if self.last_auto_export.elapsed().as_secs() >= every && self.backup_due() {
                self.last_auto_export = Instant::now();
                self.job(&"Auto export", App::auto_export);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(20));
    }

    /// Queue reminders for tasks that just came due. On the first check
    /// after start, tasks that are already due are only noted, not shown.
    pub fn check_due(&mut self, first: bool) {
        if !self.data.settings.notifications {
            return;
        }
        let now = self.now();
        self.wake_snoozed(now);
        for (id, key) in self.data.reminders_due(now) {
            let fresh = self.notified.insert(key.clone());
            // Windows shows the ones it was handed by itself.
            if fresh && !first && !self.system.handed.contains(&key) {
                if let Some(reminder) = self.reminder_for(&id) {
                    self.remind(reminder);
                }
            }
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        // A button that has the keyboard does not take the letters.
        let typing = ctx.text_edit_focused();
        // The first start's window takes the keys, Esc included.
        if self.setup_shown() {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if !self.pending.presses.is_empty() {
                self.pending.presses.clear();
            } else if !matches!(self.dialog, Dialog::None) {
                self.dialog = Dialog::None;
            } else if self.detail.is_some() {
                self.close_detail();
            } else if !self.selected.is_empty() {
                self.selected.clear();
            } else if !self.search.is_empty() {
                self.search.clear();
                if matches!(self.view, View::Search(_)) {
                    self.view = View::Inbox;
                }
            }
            return;
        }
        self.shortcut_keys(ctx, typing);
    }

    /// The keyboard into the search field, showing the sidebar it is in.
    pub(crate) fn start_search(&mut self) {
        if self.narrow() {
            self.drawer_open = true;
        } else {
            self.data.settings.sidebar_open = true;
        }
        self.focus_search = true;
    }

    /// A command from the Mac's menu bar. The editing ones go to the text
    /// field being typed in, if there is one: they come back as the input
    /// the keys would have given, for the window to hand to egui.
    pub fn menu_command(&mut self, command: super::MenuCommand, typing: bool) -> Vec<egui::Event> {
        use super::MenuCommand as C;
        let key = |key: Key, shift: bool| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                shift,
                ..egui::Modifiers::COMMAND
            },
        };
        match command {
            C::Settings => self.act(Action::GoPage(Page::Settings)),
            C::NewTask => self.open_quick_add(),
            C::NewProject => self.act(Action::Ask(
                Prompt::NewProject(DEFAULT_GROUP.into()),
                String::new(),
            )),
            C::Import => self.act(Action::Import),
            C::ExportJson => self.act(Action::Export(Export::Json)),
            C::ExportViewCsv => self.act(Action::Export(Export::ViewCsv)),
            C::Undo if typing => return vec![key(Key::Z, false)],
            C::Undo => self.act(Action::Undo),
            C::Redo if typing => return vec![key(Key::Z, true)],
            C::Redo => self.act(Action::Redo),
            C::Cut => return vec![egui::Event::Cut],
            C::Copy => return vec![egui::Event::Copy],
            C::SelectAll => return vec![key(Key::A, false)],
            C::Paste => {} // the window reads the clipboard
            C::Find => self.start_search(),
            C::Inbox => self.act(Action::Go(View::Inbox)),
            C::Today => self.act(Action::Go(View::Today)),
            C::Upcoming => self.act(Action::Go(View::Upcoming)),
            C::List => self.act(Action::SetMode(Mode::List)),
            C::Board => self.act(Action::SetMode(Mode::Board)),
            C::Calendar => self.act(Action::SetMode(Mode::Calendar)),
            C::Matrix => self.act(Action::SetMode(Mode::Matrix)),
            C::Timeline => self.act(Action::SetMode(Mode::Timeline)),
            C::Sidebar => self.toggle_sidebar(),
            C::Completed => self.toggle_completed(),
            C::Assistant => self.toggle_assistant(),
            C::Shortcuts => self.dialog = Dialog::Cheatsheet,
            C::Website => {
                #[cfg(not(target_arch = "wasm32"))]
                let _ = open::that("https://dolisty.app");
            }
            C::GetHelp => {
                #[cfg(not(target_arch = "wasm32"))]
                let _ = open::that(crate::support::GET_HELP);
            }
            C::Feedback => {
                #[cfg(not(target_arch = "wasm32"))]
                let _ = open::that(crate::support::feedback_url());
            }
            C::Quit | C::CloseWindow => {} // the window's
        }
        Vec::new()
    }

    pub fn open_quick_add(&mut self) {
        self.dialog = Dialog::QuickAdd;
        self.dialog_text.clear();
        self.focus_dialog = true;
    }

    pub fn close_detail(&mut self) {
        self.detail = None;
    }

    /// Keep where a task row or card was drawn (see `drawn_rows`).
    pub(crate) fn note_row(&mut self, kind: &'static str, id: &str, rect: egui::Rect, ui: &Ui) {
        if let Some(rows) = &mut self.drawn_rows {
            if ui.is_rect_visible(rect) {
                rows.push((kind, id.to_string(), rect.intersect(ui.clip_rect())));
            }
        }
    }

    /// One frame with its background work, as the tests run it.
    pub fn draw(&mut self, ui: &mut Ui) {
        self.background(&ui.ctx().clone());
        self.paint(ui);
    }

    /// Draw the window.
    pub fn paint(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if let Some(rows) = &mut self.drawn_rows {
            rows.clear();
        }
        self.shown_rows.clear();
        a11y::install(&ctx);
        if self.lock_gate(ui) {
            return;
        }
        self.looks_tick(&ctx);
        self.focus_before(&ctx);
        self.keys(&ctx);
        let p = self.pal;
        let full = ui.max_rect();
        // The assistant pane takes its width from the page beside it.
        let window_narrow = Layout::for_width(full.width()) == Layout::Narrow;
        let pane = if self.data.settings.assistant.open && !window_narrow {
            self.assistant_width(full.width())
        } else {
            0.0
        };
        self.layout = Layout::for_width(full.width() - pane);
        self.short = full.height() < 640.0;
        if !self.narrow() {
            self.drawer_open = false;
        }
        let mut bar = None;
        if self.chrome {
            let response = egui::Panel::top("titlebar")
                .exact_size(super::chrome::TITLEBAR_H)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.bg))
                .show(ui, |_| {});
            bar = Some(response.response.rect);
        }
        self.trouble_strip(ui);
        #[cfg(not(target_arch = "wasm32"))]
        self.safe_strip(ui);
        let page = ui.available_rect_before_wrap();
        if self.data.settings.sidebar_open && !self.narrow() {
            egui::Panel::left("sidebar")
                .exact_size(SIDEBAR_W)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.sidebar)
                        .inner_margin(egui::Margin::symmetric(10, 12)),
                )
                .show(ui, |ui| {
                    if p.look == theme::Look::Classic2012 {
                        let rect = ui.max_rect().expand2(vec2(10.0, 12.0));
                        theme::paint_noise(ui.painter(), rect);
                    }
                    self.paint_backdrop(ui.painter(), ui.max_rect().expand2(vec2(10.0, 12.0)));
                    self.plain_scroll_edges(ui);
                    self.part(ui, &"Sidebar", App::sidebar)
                });
        }
        self.job(&"Assistant", |a| a.assistant_tick(&ctx));
        if self.data.settings.assistant.open {
            let narrow = window_narrow;
            let mut panel = egui::Panel::right("assistant")
                .show_separator_line(true)
                .frame(
                    egui::Frame::new()
                        .fill(p.sidebar)
                        .inner_margin(egui::Margin::symmetric(12, 12)),
                );
            panel = if narrow {
                // A small window gives the whole width to the conversation.
                panel.resizable(false).exact_size(page.width())
            } else {
                let most = super::assistant::max_width(full.width());
                panel
                    .resizable(true)
                    .default_size(pane)
                    .size_range(super::assistant::MIN_WIDTH..=most)
            };
            let shown = panel.show(ui, |ui| {
                self.paint_backdrop(ui.painter(), ui.max_rect().expand(12.0));
                self.part(ui, &"Assistant", App::assistant_pane)
            });
            let width = shown.response.rect.width();
            if !narrow && (width - self.data.settings.assistant.width).abs() > 1.0 {
                self.data.settings.assistant.width = width;
                self.touch();
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| {
                if p.look == theme::Look::Classic2012 {
                    theme::paint_noise(ui.painter(), ui.max_rect());
                }
                self.paint_backdrop(ui.painter(), ui.max_rect());
                self.plain_scroll_edges(ui);
                self.page_contained(ui)
            });
        self.overlay(
            &ctx,
            &"Sidebar",
            |a| a.drawer(&ctx, page),
            |a| a.drawer_open = false,
        );
        if let Some(bar) = bar {
            self.titlebar(&ctx, bar);
            if !crate::WEB && !self.system_frame {
                self.window_edges(ui, full);
            }
        }
        self.overlay(&ctx, &"Task details", |a| a.detail_modal(&ctx), App::close_detail);
        self.overlay(&ctx, &"Preview", |a| a.preview_modal(&ctx), |a| a.preview_open = None);
        self.overlay(&ctx, &"Dialog", |a| a.dialogs(&ctx), App::no_dialog);
        self.overlay(
            &ctx,
            &"Sharing",
            |a| a.share_dialog(&ctx),
            |a| a.share_ui = Default::default(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        self.overlay(&ctx, &"Dialog", |a| a.font_dialog(&ctx), |a| a.font_list = None);
        self.overlay(&ctx, &"Dialog", |a| a.setup_window(&ctx), |a| a.setup = None);
        self.drag_ghost(&ctx);
        self.following_keys(&ctx);
        self.draw_toasts(&ctx);
        self.draw_sparkles(&ctx);
        self.overlay(
            &ctx,
            &"Reminders",
            |a| a.reminder_window(&ctx),
            |a| {
                a.reminders.pop_front();
            },
        );
        #[cfg(not(target_arch = "wasm32"))]
        self.reports_window(&ctx);
        self.announce(&ctx);
        self.do_actions(&ctx);
    }

    /// Do what the frame asked for. One action that fails does not keep
    /// the others from being done.
    fn do_actions(&mut self, ctx: &egui::Context) {
        for action in std::mem::take(&mut self.actions) {
            self.overlay(ctx, &"Action", |a| a.apply(action), |_| {});
        }
    }

    pub(crate) fn main(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Tasks => self.tasks_page(ui),
            Page::Karma => self.karma_page(ui),
            Page::History => self.history_page(ui),
            Page::Labels => self.labels_page(ui),
            Page::Settings => self.settings_page(ui),
            Page::Logbook => self.logbook_page(ui),
            Page::Trash => self.trash_page(ui),
            Page::Stats => self.stats_page(ui),
            Page::Templates => self.templates_page(ui),
            Page::Habits => self.habits_page(ui),
            Page::Focus => self.focus_page(ui),
            Page::Integrations => self.integrations_page(ui),
            Page::Review => self.review_page(ui),
        }
    }

    /// The title of the task being dragged, next to the pointer.
    fn drag_ghost(&mut self, ctx: &egui::Context) {
        let Some(drag) = egui::DragAndDrop::payload::<TaskDrag>(ctx) else {
            return;
        };
        let (Some(pos), Some(task)) = (ctx.pointer_latest_pos(), self.data.task(&drag.0)) else {
            return;
        };
        let p = self.pal;
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("drag-ghost"),
        ));
        let galley = widgets::fit(
            &painter,
            task.display_title(),
            theme::body(13.0),
            p.text,
            240.0,
            false,
        );
        let rect =
            egui::Rect::from_min_size(pos + vec2(14.0, 10.0), galley.size() + vec2(20.0, 12.0));
        painter.rect(
            rect,
            CornerRadius::same(8),
            p.bg,
            Stroke::new(1.0, p.accent),
            egui::StrokeKind::Inside,
        );
        painter.galley(rect.min + vec2(10.0, 6.0), galley, p.text);
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let p = self.pal;
        let mut close = false;
        let mut run: Option<Action> = None;
        let mut pasted: Option<String> = None;
        let mut cheatsheet = false;
        match &mut self.dialog {
            Dialog::None
            | Dialog::Filter { .. }
            | Dialog::PlanDay { .. }
            | Dialog::Palette
            | Dialog::Shortcut { .. } => {}
            #[cfg(not(target_arch = "wasm32"))]
            Dialog::Restore => {}
            Dialog::QuickAdd => {
                let response = widgets::dialog(ctx, Id::unique("quick-add"), |ui| {
                    ui.set_width(dialog_width(520.0, ctx));
                    ui.label(egui::RichText::new(t("Quick add")).font(theme::display(18.0)));
                    if let Some(text) = pasted_outline(ui.ctx(), Id::unique("quick-add-input")) {
                        pasted = Some(text);
                    }
                    let edit = ui.add(egui::TextEdit::singleline(&mut self.dialog_text).hint_text("Buy milk tmrw p1 #Personal").desired_width(f32::INFINITY).id(Id::unique("quick-add-input")));
                    a11y::field(&edit, t("Add task"));
                    if self.focus_dialog {
                        edit.request_focus();
                        self.focus_dialog = false;
                    }
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.label(egui::RichText::new(t("p1 to p4 sets priority, #name a project, @name a tag, +name who it is for. Dates and repeats are read from the text.")).color(p.muted).font(theme::body(12.0)));
                    ui.add_space(4.0);
                    let mut add = enter;
                    ui.horizontal(|ui| {
                        add |= widgets::primary_button(ui, &p, t("Add task")).clicked();
                        if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                            close = true;
                        }
                    });
                    add
                });
                a11y::dialog(&response.response, t("Quick add"));
                if response.inner && !self.dialog_text.trim().is_empty() {
                    run = Some(Action::Add(
                        std::mem::take(&mut self.dialog_text),
                        AddContext::default(),
                    ));
                    close = true;
                } else if response.should_close() {
                    close = true;
                }
            }
            Dialog::Cheatsheet => cheatsheet = true,
            Dialog::Confirm {
                title,
                body,
                confirm,
                action,
            } => {
                let response = widgets::dialog(ctx, Id::unique("confirm"), |ui| {
                    ui.set_width(dialog_width(380.0, ctx));
                    ui.label(egui::RichText::new(title.as_str()).font(theme::display(17.0)));
                    ui.label(egui::RichText::new(body.as_str()).color(p.muted));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if widgets::primary_button(ui, &p, confirm).clicked() {
                            run = Some((**action).clone());
                            close = true;
                        }
                        let cancel = widgets::quiet_button(ui, &p, t("Cancel"));
                        // Enter does not delete by accident.
                        if self.a11y.choosing() {
                            cancel.request_focus();
                        }
                        if cancel.clicked() {
                            close = true;
                        }
                    });
                });
                a11y::dialog(&response.response, title);
                close |= response.should_close();
            }
            Dialog::Prompt { kind, title, value } => {
                let response = widgets::dialog(ctx, Id::unique("prompt"), |ui| {
                    ui.set_width(dialog_width(340.0, ctx));
                    ui.label(egui::RichText::new(title.as_str()).font(theme::display(17.0)));
                    let edit = ui.add(
                        egui::TextEdit::singleline(value)
                            .hint_text(t("Name"))
                            .desired_width(f32::INFINITY)
                            .id(Id::unique("prompt-input")),
                    );
                    if self.focus_dialog {
                        edit.request_focus();
                        self.focus_dialog = false;
                    }
                    let mut ok = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ok |= widgets::primary_button(ui, &p, t("Save")).clicked();
                        if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                            close = true;
                        }
                    });
                    if ok && !value.trim().is_empty() {
                        run = Some(Action::Answer(kind.clone(), value.clone()));
                        close = true;
                    }
                });
                a11y::dialog(&response.response, title);
                close |= response.should_close();
            }
        }
        if cheatsheet {
            close |= self.cheatsheet(ctx);
        }
        match self.dialog {
            Dialog::Filter { .. } | Dialog::PlanDay { .. } => self.more_dialogs(ctx),
            Dialog::Palette => self.palette_dialog(ctx),
            #[cfg(not(target_arch = "wasm32"))]
            Dialog::Restore => self.restore_dialog(ctx),
            Dialog::Shortcut { .. } => self.shortcut_dialog(ctx),
            _ => {}
        }
        if let Some(text) = pasted {
            run = Some(Action::AddOutline(text, AddContext::default()));
            close = true;
        }
        if close {
            if matches!(self.dialog, Dialog::QuickAdd) {
                match self.quick_return.take() {
                    Some(true) => {
                        self.hidden = true;
                        self.window_cmd.push(crate::hotkey::hide_command());
                    }
                    Some(false) => self.window_cmd.push(egui::ViewportCommand::Minimized(true)),
                    None => {}
                }
            }
            self.dialog = Dialog::None;
        }
        if let Some(action) = run {
            self.act(action);
        }
    }

    /// The list of shortcuts; returns whether to close it.
    fn cheatsheet(&mut self, ctx: &egui::Context) -> bool {
        let p = self.pal;
        let mut close = false;
        let response = egui::Modal::new(Id::unique("cheatsheet")).show(ctx, |ui| {
            ui.set_width(dialog_width(460.0, ctx));
            ui.label(egui::RichText::new(t("Keyboard shortcuts")).font(theme::display(18.0)));
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 180.0).max(120.0))
                .auto_shrink([false, true])
                .show(ui, |ui| self.shortcut_table(ui));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if widgets::quiet_button(ui, &p, t("Close")).clicked() {
                    close = true;
                }
                if widgets::quiet_button(ui, &p, t("Change shortcuts…")).clicked() {
                    close = true;
                    self.open_settings_at(ctx, t("Keyboard shortcuts"));
                }
            });
        });
        a11y::dialog(&response.response, t("Keyboard shortcuts"));
        close | response.should_close()
    }

    fn draw_toasts(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        for t in &mut self.toasts {
            if t.until < 0.0 {
                t.until = now + 4.5;
            }
        }
        self.toasts.retain(|t| t.until > now);
        if self.toasts.len() > 4 {
            let extra = self.toasts.len() - 4;
            self.toasts.drain(..extra);
        }
        if self.toasts.is_empty() {
            return;
        }
        let p = self.pal;
        let mut dismissed = None;
        egui::Area::new(Id::unique("toasts"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -18.0))
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                // As wide as it needs: not as the message shown before it.
                ui.set_max_width((ctx.content_rect().width() - 40.0).clamp(120.0, 520.0));
                for (i, toast) in self.toasts.iter().enumerate() {
                    let (fill, text) = if toast.karma {
                        (p.karma, if p.dark { p.bg } else { Color32::WHITE })
                    } else if p.dark {
                        (theme::hex(0xF4EEEE), theme::hex(0x1C1718))
                    } else {
                        (theme::hex(0x1C1718), theme::hex(0xF4EEEE))
                    };
                    let response = egui::Frame::new()
                        .fill(fill)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            let label = ui.label(
                                egui::RichText::new(&toast.text)
                                    .color(text)
                                    .font(theme::body(13.5)),
                            );
                            a11y::live(&label);
                        })
                        .response;
                    if response.interact(egui::Sense::click()).clicked() {
                        dismissed = Some(i);
                    }
                }
            });
        if let Some(i) = dismissed {
            self.toasts.remove(i);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    fn draw_sparkles(&mut self, ctx: &egui::Context) {
        if self.sparkles.is_empty() {
            return;
        }
        let now = ctx.input(|i| i.time);
        let p = self.pal;
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("sparkles"),
        ));
        for s in &mut self.sparkles {
            if s.born < 0.0 {
                s.born = now;
            }
            let age = ((now - s.born) / 0.6) as f32;
            if age >= 1.0 {
                continue;
            }
            let eased = 1.0 - (1.0 - age) * (1.0 - age);
            let pos = s.origin + vec2(s.angle.cos(), s.angle.sin()) * s.speed * eased;
            let colour = if s.violet { p.karma } else { p.accent };
            painter.circle_filled(
                pos,
                3.2 * (1.0 - age) + 0.6,
                colour.gamma_multiply(1.0 - age * 0.7),
            );
        }
        self.sparkles.retain(|s| s.born < 0.0 || now - s.born < 0.6);
        ctx.request_repaint();
    }

    /// Save on the way out, with a final auto export if that is switched on.
    /// The web app: take in files the browser has read for us.
    #[cfg(target_arch = "wasm32")]
    fn web_tick(&mut self, ctx: &egui::Context) {
        use crate::web::Purpose;
        self.places_tick();
        self.kept_tick();
        for picked in crate::web::take_picked() {
            match picked.purpose {
                Purpose::Import => self.import_file(&picked.name, &picked.bytes),
                Purpose::Attach(id) => {
                    if self.store.is_some() {
                        crate::web::kept::attach(id, picked.name, picked.bytes);
                    }
                }
                Purpose::Background => self.pick_background(ctx, picked.bytes),
                Purpose::Calendar => {
                    let path = format!("browser:{}", picked.name);
                    let text = String::from_utf8_lossy(&picked.bytes);
                    match crate::web::write_key(
                        &format!("{}{path}", super::integrations::WEB_CALENDAR),
                        &text,
                    ) {
                        Ok(()) => {
                            if !self.data.settings.calendar_files.contains(&path) {
                                self.data.settings.calendar_files.push(path);
                                self.settings_changed();
                            }
                            self.reload_calendars();
                        }
                        Err(e) => self.toast(format!("Could not keep {}: {e}", picked.name)),
                    }
                }
            }
        }
    }

    /// Once on this computer: how to turn off that Windows stretches the
    /// window.
    #[cfg(windows)]
    pub(crate) fn tell_stretched(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        let told = store.dir.join(".stretched-told");
        if crate::sharpness::read().is_some_and(|s| s.stretched()) && !told.exists() {
            let _ = std::fs::write(told, "");
            self.toast(t(STRETCHED));
        }
    }

    pub fn shutdown(&mut self) {
        // Calendar edits still waiting go out now.
        self.caldav_flush();
        #[cfg(not(target_arch = "wasm32"))]
        let limit = saving::LAST_SAVE;
        #[cfg(target_arch = "wasm32")]
        let limit = Default::default();
        self.finish_saves(limit);
        // Last: it can take seconds, and the data file is safe by now.
        #[cfg(not(target_arch = "wasm32"))]
        self.backup_on_exit();
    }
}

/// Seven days from `from`, for the week strip.
pub fn week_from(from: NaiveDate) -> Vec<NaiveDate> {
    (0..7).map(|i| from + Duration::days(i)).collect()
}

/// Said once, and in Settings, while Windows stretches the window.
pub(crate) const STRETCHED: &str = crate::i18n::mark("Windows stretches Dolisty's window, so it looks blurry. To turn that off: right-click dolisty.exe > Properties > Compatibility > Change high DPI settings, and clear \"Override high DPI scaling behavior\".");

/// A dialog's width: as designed, or the window's width less a margin.
pub(crate) fn dialog_width(designed: f32, ctx: &egui::Context) -> f32 {
    designed
        .min(ctx.content_rect().width() - 56.0)
        .max(120.0)
}

/// A paste of several lines into the add field with this id: taken out of
/// the input, so the field does not squash it into one title.
pub(crate) fn pasted_outline(ctx: &egui::Context, id: Id) -> Option<String> {
    if !ctx.memory(|m| m.has_focus(id)) {
        return None;
    }
    ctx.input_mut(|i| {
        let at = i.events.iter().position(
            |e| matches!(e, egui::Event::Paste(t) if crate::core::outline::is_outline(t)),
        )?;
        match i.events.remove(at) {
            egui::Event::Paste(t) => Some(t),
            _ => None,
        }
    })
}

/// The ids from `anchor` to `to` (both included) in the order shown, or
/// `None` when either is not shown.
pub(crate) fn range_between(shown: &[String], anchor: &str, to: &str) -> Option<Vec<String>> {
    let a = shown.iter().position(|id| id == anchor)?;
    let b = shown.iter().position(|id| id == to)?;
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    Some(shown[lo..=hi].to_vec())
}

/// A view's name made safe for a file name.
pub(crate) fn file_slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "tasks".into()
    } else {
        out
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn a_range_runs_either_way_and_needs_both_ends_shown() {
        let shown: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
        assert_eq!(range_between(&shown, "b", "d").unwrap(), ["b", "c", "d"]);
        assert_eq!(range_between(&shown, "c", "a").unwrap(), ["a", "b", "c"]);
        assert_eq!(range_between(&shown, "b", "b").unwrap(), ["b"]);
        assert!(range_between(&shown, "x", "b").is_none());
    }

    #[test]
    fn view_names_make_safe_file_names() {
        assert_eq!(file_slug("Today"), "today");
        assert_eq!(file_slug("@work / Q4!"), "work-q4");
        assert_eq!(file_slug("Úlohy domov"), "úlohy-domov");
        assert_eq!(file_slug("***"), "tasks");
    }
}
