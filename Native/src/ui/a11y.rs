//! For screen readers and the keyboard: messages read aloud as they
//! appear, dialogs with a name, and the keyboard going into a dialog and
//! back to where it was.

use super::app::{App, Dialog};
use eframe::egui::accesskit::{Live, Node, NodeId, Role};
use eframe::egui::{self, accesskit, Event, Id};
use std::collections::HashMap;

/// Has a screen reader say this label when it appears or changes, without
/// cutting off what it is saying.
pub(crate) fn live(response: &egui::Response) {
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_live(Live::Polite));
}

/// Makes a modal a dialog with a name, so that a screen reader says where
/// the keyboard went.
pub(crate) fn dialog(response: &egui::Response, name: &str) {
    let layer = response.layer_id;
    response.ctx.data_mut(|d| d.insert_temp(top_dialog(), layer));
    response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Dialog);
        node.set_modal();
        node.set_label(name);
    });
}

fn top_dialog() -> Id {
    Id::unique("dolisty-top-dialog")
}

/// The first control of the dialog drawn last.
fn first_control(ctx: &egui::Context) -> Option<Id> {
    let layer = ctx.data(|d| d.get_temp::<egui::LayerId>(top_dialog()))?;
    ctx.viewport(|v| {
        v.prev_pass
            .widgets
            .get_layer(layer)
            .find(|w| w.enabled && w.sense.is_focusable())
            .map(|w| w.id)
    })
}

/// Names a field that no text beside it names.
pub(crate) fn field(response: &egui::Response, name: &str) {
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_label(name));
}

/// Gives the fields without a name one: the text in front of them in the
/// same row, as in the forms of Settings, or their hint. (The hint alone is
/// gone once something is typed.)
#[derive(Default)]
struct Names {
    hints: HashMap<NodeId, String>,
}

/// How far in front of a field its name can be, in points.
const NEAR: f64 = 240.0;

/// Before anything else is drawn, so that the names are found in the
/// interface's own coordinates (see `super::mirror`).
pub(crate) fn install(ctx: &egui::Context) {
    let id = Id::unique("dolisty-names-installed");
    if !ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        ctx.data_mut(|d| d.insert_temp(id, true));
        ctx.add_plugin(Names::default());
    }
}

impl egui::Plugin for Names {
    fn debug_name(&self) -> &'static str {
        "Dolisty names for fields"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Some(update) = &mut output.platform_output.accesskit_update {
            self.fill(&mut update.nodes);
        }
    }
}

impl Names {
    fn fill(&mut self, nodes: &mut [(NodeId, Node)]) {
        let is_field = |node: &Node| {
            matches!(
                node.role(),
                Role::TextInput
                    | Role::MultilineTextInput
                    | Role::PasswordInput
                    | Role::ComboBox
                    | Role::SpinButton
                    | Role::Slider
            )
        };
        let bare = |node: &Node| is_field(node) && node.label().is_none_or(|l| l.trim().is_empty());
        if !nodes.iter().any(|(_, n)| bare(n)) {
            return;
        }
        let texts: Vec<(accesskit::Rect, String)> = nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Label)
            .filter_map(|(_, n)| Some((n.bounds()?, n.value().or(n.label())?.trim().to_string())))
            // A name, not a sentence of explanation.
            .filter(|(_, text)| {
                text.chars().any(char::is_alphabetic) && text.chars().count() <= 60
            })
            .collect();
        for (id, node) in nodes.iter_mut().filter(|(_, n)| bare(n)) {
            let hint = match node.placeholder().map(str::trim).filter(|h| !h.is_empty()) {
                Some(hint) => {
                    self.hints.insert(*id, hint.to_string());
                    Some(hint.to_string())
                }
                None => self.hints.get(id).cloned(),
            };
            let before = node.bounds().and_then(|field| {
                let gap = |r: &accesskit::Rect| field.x0 - r.x1;
                texts
                    .iter()
                    // In the field's row, or at the top of the same cell.
                    .filter(|(r, _)| r.y0 < field.y1 && r.y1 > field.y0)
                    .filter(|(r, _)| (-1.0..NEAR).contains(&gap(r)))
                    .min_by(|(a, _), (b, _)| gap(a).total_cmp(&gap(b)))
                    .map(|(_, text)| text.clone())
            });
            if let Some(name) = before.or(hint) {
                node.set_label(name);
            }
        }
    }
}

/// Where the keyboard was before a dialog opened.
#[derive(Default)]
pub struct Focus {
    open: bool,
    before: Option<Id>,
    /// Where it was at the start of the last frame.
    last: Option<Id>,
    /// The last thing pressed was a key, not the mouse.
    keys: bool,
    /// Frames until the dialog has had its chance to take the keyboard.
    settle: u8,
    /// Said by a screen reader, shown nowhere: what appears in a window it
    /// cannot read.
    say: String,
    /// A screen reader (or another tool that reads the window) is running.
    pub reader: bool,
}

impl App {
    /// Has a screen reader say this.
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.a11y.say = text.into();
    }

    pub fn said(&self) -> &str {
        &self.a11y.say
    }

    fn over(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.font_list.is_some() {
            return true;
        }
        !matches!(self.dialog, Dialog::None)
            || self.detail.is_some()
            || self.preview_open.is_some()
            || self.share_ui.open.is_some()
            || self.setup_shown()
    }

    /// Before the frame is drawn: notes where the keyboard is when a dialog
    /// opens, puts it into the dialog, and back when the last one closes.
    pub(crate) fn focus_before(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            for event in &i.events {
                match event {
                    Event::Key { pressed: true, .. } | Event::Text(_) => self.a11y.keys = true,
                    Event::PointerButton { pressed: true, .. } | Event::Touch { .. } => {
                        self.a11y.keys = false
                    }
                    _ => {}
                }
            }
        });
        let open = self.over();
        let now = ctx.memory(|m| m.focused());
        if open && !self.a11y.open {
            // By now a field of the dialog may have it.
            self.a11y.before = self.a11y.last;
            self.a11y.settle = 3;
        } else if !open && self.a11y.open {
            self.a11y.settle = 0;
            if let Some(id) = self.a11y.before.take() {
                ctx.memory_mut(|m| m.request_focus(id));
            } else if let Some(id) = now {
                // Whatever had it in the dialog is gone.
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
        }
        self.a11y.open = open;
        self.a11y.last = now;
        if self.a11y.settle == 0 {
            return;
        }
        self.a11y.settle -= 1;
        ctx.request_repaint();
        if now.is_some() && now != self.a11y.before {
            // The dialog has a field of its own for it.
            self.a11y.settle = 0;
        } else if self.a11y.settle == 0 {
            if let Some(id) = now {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
            // Opened with the mouse, Tab still begins at the first control.
            if self.a11y.reader || self.a11y.keys {
                if let Some(id) = first_control(ctx) {
                    ctx.memory_mut(|m| m.request_focus(id));
                }
            }
        }
    }

    /// After the frame: what a screen reader is to say.
    pub(crate) fn announce(&mut self, ctx: &egui::Context) {
        let say = self.a11y.say.clone();
        self.a11y.reader = ctx
            .accesskit_node_builder(Id::unique("announcer"), |node| {
                node.set_role(Role::Label);
                node.set_live(Live::Polite);
                node.set_value(say);
            })
            .is_some();
    }
}

impl Focus {
    /// A dialog that has just opened may give the keyboard to the control
    /// of its choice (the safe button of a question).
    pub(crate) fn choosing(&self) -> bool {
        self.settle > 0 && (self.reader || self.keys)
    }
}
