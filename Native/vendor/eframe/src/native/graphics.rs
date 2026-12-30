//! Added for Dolisty (see `DOLISTY.md`): notice when the graphics driver was
//! reset, say when the driver is at work, and hand over the window as soon as
//! it exists.

pub use winit;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static LOST: AtomicBool = AtomicBool::new(false);
static AT_WORK: AtomicBool = AtomicBool::new(false);

type WindowHook = Box<dyn FnOnce(&winit::window::Window) + Send>;
static WINDOW_HOOK: Mutex<Option<WindowHook>> = Mutex::new(None);

/// The graphics driver was reset or replaced: nothing can be drawn any more
/// in this process. `run_native` returns [`crate::Error::GraphicsLost`].
pub fn lost() -> bool {
    LOST.load(Ordering::Relaxed)
}

/// Mark the graphics as lost. The next frame ends `run_native`.
pub fn set_lost() {
    if !LOST.swap(true, Ordering::Relaxed) {
        log::warn!("The graphics driver was reset");
    }
}

/// The graphics driver is starting, drawing or showing a frame right now.
/// An atomic, so a crash handler can ask.
pub fn at_work() -> bool {
    AT_WORK.load(Ordering::Relaxed)
}

/// Marks the driver as at work until dropped.
pub(crate) struct AtWork(bool);

impl AtWork {
    pub(crate) fn begin() -> Self {
        Self(AT_WORK.swap(true, Ordering::Relaxed))
    }
}

impl Drop for AtWork {
    fn drop(&mut self) {
        AT_WORK.store(self.0, Ordering::Relaxed);
    }
}

/// Call `hook` once with the next main window, after it was made (hidden)
/// and before the graphics driver is loaded for it, which can take a while.
/// The hook may show the window: AccessKit, which has to come before that,
/// is already connected to it.
/// Where the driver has to be loaded first (OpenGL on Linux and macOS), the
/// hook is called later or not at all.
pub fn on_window_created(hook: impl FnOnce(&winit::window::Window) + Send + 'static) {
    if let Ok(mut slot) = WINDOW_HOOK.lock() {
        *slot = Some(Box::new(hook));
    }
}

pub(crate) fn window_created(window: &winit::window::Window) {
    let hook = WINDOW_HOOK.lock().ok().and_then(|mut slot| slot.take());
    if let Some(hook) = hook {
        hook(window);
    }
}

/// Connects a window to screen readers. AccessKit panics unless this happens
/// before the window is shown for the first time, so it is done as soon as
/// the window exists, and handed to its `egui_winit::State` later.
#[cfg(feature = "accesskit")]
pub(crate) fn connect_accesskit(
    event_loop: &winit::event_loop::ActiveEventLoop,
    window: &winit::window::Window,
    proxy: winit::event_loop::EventLoopProxy<super::winit_integration::UserEvent>,
) -> egui_winit::accesskit_winit::Adapter {
    egui_winit::accesskit_winit::Adapter::with_event_loop_proxy(event_loop, window, proxy)
}

/// OpenGL's `glGetGraphicsResetStatus`, where the driver has it.
#[cfg(feature = "glow")]
#[derive(Clone, Copy)]
pub(crate) struct ResetStatus(extern "system" fn() -> u32);

#[cfg(feature = "glow")]
impl ResetStatus {
    /// Needs a current context.
    #[expect(unsafe_code)]
    pub(crate) fn load(
        gl: &glow::Context,
        get_proc_address: impl Fn(&core::ffi::CStr) -> *const core::ffi::c_void,
    ) -> Option<Self> {
        use glow::HasContext as _;
        // The extension decides the name: some drivers answer any name with
        // an address, also one that leads nowhere.
        let has = |name: &str| gl.supported_extensions().contains(name);
        let name = if has("GL_KHR_robustness") {
            if gl.version().is_embedded {
                c"glGetGraphicsResetStatusKHR"
            } else {
                c"glGetGraphicsResetStatus"
            }
        } else if has("GL_ARB_robustness") {
            c"glGetGraphicsResetStatusARB"
        } else if has("GL_EXT_robustness") {
            c"glGetGraphicsResetStatusEXT"
        } else {
            return None;
        };
        let address = get_proc_address(name);
        if address.is_null() {
            return None;
        }
        // SAFETY: the driver lists the extension that defines this function
        // with this signature.
        Some(Self(unsafe {
            core::mem::transmute::<*const core::ffi::c_void, extern "system" fn() -> u32>(address)
        }))
    }

    /// Whether the context was lost. Needs a current context.
    pub(crate) fn is_lost(self) -> bool {
        (self.0)() != 0
    }
}
