pub mod accessibility;
pub mod child_env;
pub mod clock;
#[cfg(target_os = "linux")]
pub mod gnome;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod process;
#[cfg(windows)]
pub mod windows;

use crate::core::monitor::Monitor;

/// A top-level window and the process that owns it. Never matched by title.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Window {
    pub id: String,
    pub pid: u32,
}

/// How the Super key is written for the user; the stored hotkey format stays `Super+…`.
#[cfg(target_os = "linux")]
pub const SUPER_LABEL: &str = "Super";
#[cfg(windows)]
pub const SUPER_LABEL: &str = "Win";

#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    X11,
    Gnome,
    UnsupportedWayland,
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Windows,
}

#[cfg(target_os = "linux")]
impl Backend {
    pub fn detect() -> Self {
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| {
            if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                "wayland".into()
            } else {
                String::new()
            }
        });
        Self::for_session(
            &session,
            &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        )
    }

    fn for_session(session: &str, desktop: &str) -> Self {
        if session.eq_ignore_ascii_case("wayland") {
            if desktop
                .split(':')
                .any(|part| part.eq_ignore_ascii_case("gnome"))
            {
                Self::Gnome
            } else {
                Self::UnsupportedWayland
            }
        } else {
            Self::X11
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::X11 => "X11",
            Self::Gnome => "GNOME 50 · Wayland",
            Self::UnsupportedWayland => "Wayland · unsupported",
        }
    }

    /// False only for a desktop HerdCtrl cannot control (unsupported Wayland compositor).
    pub fn supported(self) -> bool {
        self != Self::UnsupportedWayland
    }

    /// First-run step: (title, detail). `connected` = displays loaded and `supported()`.
    pub fn setup_step(self, connected: bool) -> (&'static str, &'static str) {
        match self {
            Self::Gnome => (
                if connected {
                    "GNOME extension connected"
                } else {
                    "GNOME extension not reachable"
                },
                if connected {
                    "Lets HerdCtrl see displays and move windows on Wayland."
                } else {
                    "Run scripts/install-gnome-extension.sh, log out and back in, then Refresh displays."
                },
            ),
            Self::X11 => ("X11 session", "Windows are moved through wmctrl."),
            Self::UnsupportedWayland => (
                "Unsupported Wayland desktop",
                "HerdCtrl supports GNOME 50 with its extension, or an X11 session.",
            ),
        }
    }

    /// Header pill shown while displays load fine, e.g. the GNOME extension state.
    pub fn bridge_pill(self) -> Option<&'static str> {
        (self == Self::Gnome).then_some("Extension connected")
    }

    /// Legend under the canvas while a display has a reserved (hatched) area.
    pub fn reserved_area_hint(self) -> &'static str {
        "Hatched areas: top bar and dock stay free"
    }

    pub fn monitors(self) -> Result<Vec<Monitor>, String> {
        match self {
            Self::X11 => linux::monitors(),
            Self::Gnome => Ok(gnome::state()?.monitors),
            Self::UnsupportedWayland => Err("This Wayland desktop is not supported. HerdCtrl supports GNOME 50 with its Shell extension, or an X11 session.".into()),
        }
    }

    pub fn windows(self) -> Result<Vec<Window>, String> {
        match self {
            Self::X11 => linux::windows(),
            Self::Gnome => Ok(gnome::state()?.windows),
            Self::UnsupportedWayland => Err("Unsupported Wayland compositor".into()),
        }
    }

    /// Verifies the window's PID immediately before moving it.
    pub fn position(
        self,
        window: &Window,
        monitor: &Monitor,
        bounds: (i32, i32, u32, u32),
    ) -> Result<(), String> {
        match self {
            Self::X11 => {
                if !linux::windows()?
                    .iter()
                    .any(|current| current.id == window.id && current.pid == window.pid)
                {
                    return Err("Window disappeared or its process changed".into());
                }
                linux::position(&window.id, bounds)
            }
            Self::Gnome => gnome::position(window, monitor, bounds),
            Self::UnsupportedWayland => Err("Unsupported Wayland compositor".into()),
        }
    }
}

#[cfg(windows)]
impl Backend {
    pub fn detect() -> Self {
        Self::Windows
    }

    pub fn label(self) -> &'static str {
        "Windows"
    }

    /// False only for a desktop HerdCtrl cannot control (unsupported Wayland compositor).
    pub fn supported(self) -> bool {
        true
    }

    /// First-run step: (title, detail). `connected` = displays loaded and `supported()`.
    pub fn setup_step(self, _connected: bool) -> (&'static str, &'static str) {
        (
            "Windows desktop",
            "Windows are moved through the Win32 API.",
        )
    }

    /// Header pill shown while displays load fine, e.g. the GNOME extension state.
    pub fn bridge_pill(self) -> Option<&'static str> {
        None
    }

    /// Legend under the canvas while a display has a reserved (hatched) area.
    pub fn reserved_area_hint(self) -> &'static str {
        "Hatched areas: the taskbar stays free"
    }

    pub fn monitors(self) -> Result<Vec<Monitor>, String> {
        self::windows::monitors::monitors()
    }

    pub fn windows(self) -> Result<Vec<Window>, String> {
        self::windows::desktop::windows()
    }

    /// Verifies the window's PID immediately before moving it.
    pub fn position(
        self,
        window: &Window,
        _monitor: &Monitor,
        bounds: (i32, i32, u32, u32),
    ) -> Result<(), String> {
        self::windows::desktop::position(window, bounds)
    }
}

/// Whether the Super/Win key is held right now. Non-blocking; the only OS call the
/// hotkey recorder makes on the UI thread.
pub fn super_held() -> bool {
    #[cfg(target_os = "linux")]
    return linux::super_held();
    #[cfg(windows)]
    return self::windows::super_held();
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn selects_compositor_without_wayland_to_x11_fallback() {
        assert_eq!(
            Backend::for_session("wayland", "ubuntu:GNOME"),
            Backend::Gnome
        );
        assert_eq!(
            Backend::for_session("wayland", "KDE"),
            Backend::UnsupportedWayland
        );
        assert_eq!(Backend::for_session("x11", "GNOME"), Backend::X11);
    }

    #[test]
    fn backend_texts_are_decided_by_the_backend() {
        assert!(Backend::X11.supported() && Backend::Gnome.supported());
        assert!(!Backend::UnsupportedWayland.supported());
        assert_eq!(Backend::Gnome.bridge_pill(), Some("Extension connected"));
        assert_eq!(Backend::X11.bridge_pill(), None);
        assert_eq!(
            Backend::X11.setup_step(true),
            ("X11 session", "Windows are moved through wmctrl.")
        );
        assert_eq!(
            Backend::Gnome.setup_step(false).0,
            "GNOME extension not reachable"
        );
        assert_eq!(Backend::UnsupportedWayland.label(), "Wayland · unsupported");
        for backend in [Backend::X11, Backend::Gnome, Backend::UnsupportedWayland] {
            assert_eq!(
                backend.reserved_area_hint(),
                "Hatched areas: top bar and dock stay free"
            );
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn windows_backend_texts() {
        let backend = Backend::detect();
        assert_eq!(backend, Backend::Windows);
        assert_eq!(backend.label(), "Windows");
        assert!(backend.supported());
        assert_eq!(backend.bridge_pill(), None);
        for connected in [true, false] {
            assert_eq!(
                backend.setup_step(connected),
                (
                    "Windows desktop",
                    "Windows are moved through the Win32 API."
                )
            );
        }
        assert_eq!(SUPER_LABEL, "Win");
        assert_eq!(
            backend.reserved_area_hint(),
            "Hatched areas: the taskbar stays free"
        );
    }
}
