//! Ctrl+C in the terminal Dolisty was started from, the terminal being
//! closed, and the system asking programs to end: the window closes as if
//! asked to, so the last changes are saved. Linux and Mac; a Windows build
//! has no terminal.

use eframe::egui;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// How long a window that does not answer keeps the program alive.
const PATIENCE: Duration = Duration::from_secs(5);

pub struct Interrupt {
    asked: Arc<AtomicBool>,
    heard: Arc<AtomicBool>,
}

impl Interrupt {
    /// Listen from now on, waking the window when it is asked to close.
    pub fn listen(ctx: egui::Context) -> Interrupt {
        let asked = Arc::new(AtomicBool::new(false));
        let heard = Arc::new(AtomicBool::new(false));
        let (ask, answer) = (asked.clone(), heard.clone());
        if let Ok(mut signals) = Signals::new([SIGINT, SIGTERM, SIGHUP]) {
            let _ = std::thread::Builder::new()
                .name("dolisty-signals".into())
                .spawn(move || {
                    for signal in signals.forever() {
                        // A second time means now.
                        if ask.swap(true, Ordering::Relaxed) {
                            std::process::exit(128 + signal);
                        }
                        ctx.request_repaint();
                        let answer = answer.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(PATIENCE);
                            if !answer.load(Ordering::Relaxed) {
                                std::process::exit(128 + signal);
                            }
                        });
                    }
                });
        }
        Interrupt { asked, heard }
    }

    /// Whether the window should close now.
    pub fn asked(&self) -> bool {
        let asked = self.asked.load(Ordering::Relaxed);
        if asked {
            self.heard.store(true, Ordering::Relaxed);
        }
        asked
    }
}
