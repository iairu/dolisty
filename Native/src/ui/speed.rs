//! `DOLISTY_SPEED=<folder>`: how fast the window is, for `bench/speed.py`.
//!
//! The first frame writes `<folder>/started`. The window is then left alone
//! for [`QUIET`], in which the script measures what an idle Dolisty costs.
//! After that it scrolls a long list, types in the search field, drags a task
//! and leafs through the calendar and the board, with the input a person
//! would give, writes the time of each frame to `<folder>/frames.json` and
//! closes the window.

use super::app::{Action, App, Mode, Page};
use crate::core::ops::View;
use eframe::egui::{self, pos2, vec2, Event, Key, Modifiers, PointerButton, Pos2};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const SPEED_ENV: &str = "DOLISTY_SPEED";
/// How long the window is left alone. The script knows this number too.
const QUIET: Duration = Duration::from_secs(10);
/// Frames left out when a scene begins: they build what the later ones use.
const WARM_UP: usize = 5;
const FRAMES: usize = 120;
const TYPED: &str = "report";

/// What is done, in this order. The names are in the script's limits.
const SCENES: [&str; 5] = ["list", "search", "drag", "calendar", "board"];

/// The milliseconds of each frame of one scene.
#[derive(Default, serde::Serialize)]
struct Times {
    /// Dolisty's own work: what a slow list or search adds to.
    app: Vec<f64>,
    /// With handing the picture to the graphics driver.
    whole: Vec<f64>,
    /// The input did what it should: typed, dragged, switched the view.
    worked: bool,
}

pub struct Speed {
    dir: PathBuf,
    first: Option<Instant>,
    scene: usize,
    frame: usize,
    began: Instant,
    times: Vec<Times>,
    /// Where the dragged task was taken.
    from: Option<Pos2>,
}

impl Speed {
    pub fn from_env() -> Option<Speed> {
        let dir = PathBuf::from(std::env::var_os(SPEED_ENV).filter(|v| !v.is_empty())?);
        Some(Speed {
            dir,
            first: None,
            scene: 0,
            frame: 0,
            began: Instant::now(),
            times: SCENES.iter().map(|_| Times::default()).collect(),
            from: None,
        })
    }

    fn running(&self) -> bool {
        self.first.is_some_and(|at| at.elapsed() >= QUIET) && self.scene < SCENES.len()
    }

    /// Before each frame: the input of the scene.
    pub fn input(&mut self, ctx: &egui::Context, app: &mut App, raw: &mut egui::RawInput) {
        self.began = Instant::now();
        if !self.running() {
            return;
        }
        let n = self.frame;
        let middle = ctx.content_rect().center() + vec2(100.0, 0.0);
        match SCENES[self.scene] {
            "list" => {
                if n == 0 {
                    app.page = Page::Tasks;
                    // The project with the most tasks.
                    let big = app.data.projects.first().map(|p| p.id.clone());
                    app.act(Action::Go(View::Project(big.unwrap_or_default())));
                    app.act(Action::SetMode(Mode::List));
                    raw.events.push(Event::PointerMoved(middle));
                } else {
                    raw.events.push(Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, -160.0),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Wheel,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
            // A letter every fourth frame, then all of them away again.
            "search" => {
                let letters = TYPED.len();
                if n == 0 {
                    app.start_search();
                } else if n.is_multiple_of(4) {
                    let at = (n / 4 - 1) % (letters * 2);
                    if at < letters {
                        raw.events.push(Event::Text(TYPED[at..=at].into()));
                    } else {
                        raw.events.push(Event::Key {
                            key: Key::Backspace,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers: Modifiers::NONE,
                        });
                    }
                }
            }
            "drag" => {
                if n == 0 {
                    app.search.clear();
                    app.act(Action::Go(View::Today));
                    app.drawn_rows = Some(Vec::new());
                } else if n == 3 {
                    let rows = app.drawn_rows.take().unwrap_or_default();
                    let row = rows.iter().find(|(_, _, r)| r.width() > 80.0);
                    self.from = row.map(|(_, _, r)| pos2(r.left() + r.width() * 0.6, r.center().y));
                    if let Some(at) = self.from {
                        raw.events.push(Event::PointerMoved(at));
                        raw.events.push(press(at, true));
                    }
                } else if let Some(from) = self.from.filter(|_| n > 3) {
                    let at = from + vec2(-1.5, 3.0) * (n - 3) as f32;
                    raw.events.push(Event::PointerMoved(at));
                    if n + 1 == FRAMES {
                        raw.events.push(press(at, false));
                        raw.events.push(Event::PointerGone);
                    }
                }
            }
            "calendar" => {
                if n == 0 {
                    app.act(Action::Go(View::Upcoming));
                    app.act(Action::SetMode(Mode::Calendar));
                } else if n.is_multiple_of(6) {
                    let by = if n < FRAMES / 2 { 1 } else { -1 };
                    app.month = super::widgets::shift_month(app.month, by);
                }
            }
            _ => {
                if n == 0 {
                    let big = app.data.projects.first().map(|p| p.id.clone());
                    app.act(Action::Go(View::Project(big.unwrap_or_default())));
                    app.act(Action::SetMode(Mode::Board));
                    raw.events.push(Event::PointerMoved(middle));
                } else {
                    raw.events.push(Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, if n < FRAMES / 2 { -160.0 } else { 160.0 }),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Wheel,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
        }
    }

    /// After each frame: its time, and on to the next.
    pub fn after_frame(&mut self, ctx: &egui::Context, app: &App, before: Option<f32>) {
        let Some(first) = self.first else {
            self.first = Some(Instant::now());
            let _ = std::fs::write(self.dir.join("started"), "");
            ctx.request_repaint_after(QUIET);
            return;
        };
        if !self.running() {
            if let Some(left) = QUIET.checked_sub(first.elapsed()) {
                ctx.request_repaint_after(left);
            }
            return;
        }
        ctx.request_repaint();
        self.times[self.scene].worked |= match SCENES[self.scene] {
            "list" => matches!(app.view, View::Project(_)) && app.mode == Mode::List,
            "search" => app.view == View::Search(TYPED.into()),
            "drag" => egui::DragAndDrop::has_any_payload(ctx),
            "calendar" => app.mode == Mode::Calendar,
            _ => app.mode == Mode::Board,
        };
        let ms = |seconds: f64| (seconds * 100_000.0).round() / 100.0;
        if self.frame >= WARM_UP {
            let times = &mut self.times[self.scene];
            times.app.push(ms(self.began.elapsed().as_secs_f64()));
            // eframe tells the time of the frame before this one.
            if let Some(whole) = before.filter(|_| self.frame > WARM_UP) {
                times.whole.push(ms(whole.into()));
            }
        }
        self.frame += 1;
        if self.frame < FRAMES {
            return;
        }
        self.frame = 0;
        self.scene += 1;
        if self.scene == SCENES.len() {
            let all: std::collections::BTreeMap<_, _> = SCENES.iter().zip(&self.times).collect();
            // Whole or not at all: the script waits for this file.
            let part = self.dir.join("frames.part");
            let written = serde_json::to_vec(&all)
                .map_err(std::io::Error::from)
                .and_then(|text| std::fs::write(&part, text))
                .and_then(|()| std::fs::rename(&part, self.dir.join("frames.json")));
            if let Err(e) = written {
                eprintln!("{SPEED_ENV}: {e}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
