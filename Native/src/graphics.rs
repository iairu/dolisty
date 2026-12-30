//! How the window is drawn: normally OpenGL, and Direct3D on a Windows PC
//! without it. `dolisty --graphics=opengl|directx|software` picks one, for
//! a computer whose driver starts but draws badly.
//!
//! No choice of graphics card is made here: that is left to the system, and
//! the powerful card of a laptop is never asked for.

use eframe::egui;

/// The argument, given as `--graphics=software` or `--graphics software`.
pub const ARG: &str = "--graphics";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Drawing {
    /// OpenGL, then whatever else works.
    #[default]
    Auto,
    OpenGl,
    DirectX,
    /// Without the graphics card, slower but independent of its driver.
    Software,
}

/// One attempt at opening the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    OpenGl,
    /// Direct3D on whatever the system offers, in software if need be.
    Direct3d,
    /// Direct3D's own software drawing (WARP).
    Warp,
}

impl Drawing {
    pub fn from_id(id: &str) -> Option<Drawing> {
        Some(match id.trim().to_ascii_lowercase().as_str() {
            "auto" => Drawing::Auto,
            "opengl" => Drawing::OpenGl,
            "directx" => Drawing::DirectX,
            "software" => Drawing::Software,
            _ => return None,
        })
    }

    pub fn id(self) -> &'static str {
        match self {
            Drawing::Auto => "auto",
            Drawing::OpenGl => "opengl",
            Drawing::DirectX => "directx",
            Drawing::Software => "software",
        }
    }

    /// What to say when this system does not have the choice.
    pub fn missing(self) -> Option<&'static str> {
        match self {
            Drawing::DirectX if !cfg!(windows) => {
                Some("DirectX is only on Windows; Dolisty draws as usual.")
            }
            Drawing::Software if cfg!(target_os = "macos") => {
                Some("Drawing in software is not offered on a Mac; Dolisty draws as usual.")
            }
            _ => None,
        }
    }

    /// The ways to try, in order. A choice that fails to open a window is
    /// given up for the usual ones, so it can never keep Dolisty shut.
    pub fn ways(self) -> &'static [Way] {
        if !cfg!(windows) {
            return &[Way::OpenGl];
        }
        match self {
            Drawing::Auto | Drawing::OpenGl => &[Way::OpenGl, Way::Direct3d],
            Drawing::DirectX => &[Way::Direct3d, Way::OpenGl],
            Drawing::Software => &[Way::Warp, Way::Direct3d],
        }
    }
}

/// Mesa's switches for drawing without the graphics card.
#[cfg(target_os = "linux")]
const MESA: [(&str, &str); 2] = [
    ("LIBGL_ALWAYS_SOFTWARE", "1"),
    ("__GLX_VENDOR_LIBRARY_NAME", "mesa"),
];

/// Set up what has to be in place before the driver is loaded. Call it
/// before anything else runs.
pub fn prepare(drawing: Drawing) {
    #[cfg(target_os = "linux")]
    if drawing == Drawing::Software {
        for (name, value) in MESA {
            std::env::set_var(name, value);
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = drawing;
}

/// The driver is loaded: programs started from Dolisty (a browser for a
/// link) draw as they always do.
pub fn loaded(drawing: Drawing) {
    #[cfg(target_os = "linux")]
    if drawing == Drawing::Software {
        for (name, _) in MESA {
            std::env::remove_var(name);
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = drawing;
}

/// Fill in eframe's options for one way of drawing.
pub fn options(way: Way, options: &mut eframe::NativeOptions) {
    #[cfg(windows)]
    {
        use eframe::egui_wgpu::WgpuSetup;
        use eframe::wgpu;
        options.renderer = match way {
            Way::OpenGl => eframe::Renderer::Glow,
            Way::Direct3d | Way::Warp => eframe::Renderer::Wgpu,
        };
        if let WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
            // egui asks for the powerful card by default.
            setup.power_preference = wgpu::PowerPreference::None;
            setup.instance_descriptor.backends = wgpu::Backends::DX12;
            if way == Way::Warp {
                setup.native_adapter_selector = Some(std::sync::Arc::new(|adapters, _surface| {
                    adapters
                        .iter()
                        .find(|a| a.get_info().device_type == wgpu::DeviceType::Cpu)
                        .cloned()
                        .ok_or_else(|| "Windows' software drawing was not found".to_string())
                }));
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = way;
        options.renderer = eframe::Renderer::Glow;
    }
}

/// On Windows, show the window in the theme's colour before the graphics
/// driver is loaded for it, which takes some drivers most of a second.
/// Elsewhere the driver comes first, and the window waits hidden for its
/// first frame, so nothing flashes there either.
pub fn show_early(background: impl FnOnce(bool) -> egui::Color32 + Send + 'static) {
    #[cfg(windows)]
    eframe::graphics::on_window_created(move |window| {
        let dark = window.theme() == Some(eframe::graphics::winit::window::Theme::Dark);
        crate::win::decorate(window);
        crate::win::show_filled(window, background(dark));
    });
    #[cfg(not(windows))]
    let _ = background;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_go_both_ways() {
        for d in [
            Drawing::Auto,
            Drawing::OpenGl,
            Drawing::DirectX,
            Drawing::Software,
        ] {
            assert_eq!(Drawing::from_id(d.id()), Some(d));
            assert!(!d.ways().is_empty());
        }
        assert_eq!(Drawing::from_id("OpenGL"), Some(Drawing::OpenGl));
        assert_eq!(Drawing::from_id("vulkan"), None);
    }
}
