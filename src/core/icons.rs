//! Application icons as plain RGBA. Loading runs on workers; the UI turns them into textures.
use super::applications::InstalledApp;

/// Largest side accepted from any source, in pixels.
pub const MAX_SIDE: u32 = 256;
/// Icons per message from the worker.
pub const BATCH: usize = 16;
/// Requested side of shell icons, in physical pixels.
#[cfg(windows)]
pub const SIZE: u32 = 48;

/// An icon in straight (not premultiplied) sRGB RGBA, rows top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppIcon {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl AppIcon {
    /// `None` unless both sides are in `1..=MAX_SIDE` and `rgba` holds exactly
    /// `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        let sides = 1..=MAX_SIDE;
        if !sides.contains(&width) || !sides.contains(&height) {
            return None;
        }
        if rgba.len() != width as usize * height as usize * 4 {
            return None;
        }
        Some(Self {
            width,
            height,
            rgba,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }
}

/// Where an application's icon comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconSource {
    /// Shell parsing name: a `.lnk` path or `shell:AppsFolder\<AUMID>`.
    #[cfg(windows)]
    Shell(String),
    /// Icon theme name from `Icon=`, without a file extension.
    #[cfg(target_os = "linux")]
    Theme(String),
    /// Absolute `.png` path from `Icon=`.
    #[cfg(target_os = "linux")]
    File(std::path::PathBuf),
}

/// Loads the icon of every app with a source, in list order, and hands them to `deliver` in
/// batches of `BATCH` (the last one may be shorter; nothing when nothing loaded). Stops as soon
/// as `deliver` returns `false`. Before each icon, `deliver` also gets an empty batch as a probe:
/// `false` means nobody listens any more. Blocking (files, processes, COM): worker threads only.
pub fn load_all(apps: &[InstalledApp], deliver: impl FnMut(Vec<(String, AppIcon)>) -> bool) {
    #[cfg(windows)]
    {
        let _com = crate::os::windows::ComGuard::new();
        deliver_batches(
            apps,
            |source| {
                let IconSource::Shell(name) = source;
                crate::os::windows::icons::shell_icon(name, SIZE)
            },
            deliver,
        );
    }
    #[cfg(target_os = "linux")]
    {
        let lookup = super::applications::linux_icons::Lookup::current();
        deliver_batches(apps, |source| lookup.load(source), deliver);
    }
}

/// `load_all` without the platform: `load` turns one source into an icon.
fn deliver_batches(
    apps: &[InstalledApp],
    mut load: impl FnMut(&IconSource) -> Option<AppIcon>,
    mut deliver: impl FnMut(Vec<(String, AppIcon)>) -> bool,
) {
    let mut batch = Vec::with_capacity(BATCH);
    for app in apps {
        let Some(source) = &app.icon else { continue };
        if !deliver(Vec::new()) {
            return;
        }
        let Some(icon) = load(source) else { continue };
        batch.push((app.application.id.clone(), icon));
        if batch.len() == BATCH && !deliver(std::mem::take(&mut batch)) {
            return;
        }
    }
    if !batch.is_empty() {
        deliver(batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{applications::Start, config::Application};
    use std::path::PathBuf;

    fn source(name: &str) -> IconSource {
        #[cfg(windows)]
        return IconSource::Shell(name.into());
        #[cfg(target_os = "linux")]
        return IconSource::Theme(name.into());
    }

    fn app(id: &str, icon: Option<IconSource>) -> InstalledApp {
        InstalledApp {
            application: Application {
                id: id.into(),
                name: id.into(),
            },
            description: String::new(),
            argv: vec![],
            directory: None,
            desktop_file: PathBuf::new(),
            is_terminal: false,
            terminal_exec: None,
            new_window_argv: None,
            start: Start::Spawn,
            icon,
            opens_in_windows_terminal: false,
        }
    }

    fn pixel() -> AppIcon {
        AppIcon::new(1, 1, vec![1, 2, 3, 4]).unwrap()
    }

    #[test]
    fn an_icon_needs_matching_pixels_and_a_side_up_to_256() {
        assert!(AppIcon::new(2, 2, vec![0; 16]).is_some());
        assert!(AppIcon::new(0, 1, vec![]).is_none());
        assert!(AppIcon::new(2, 2, vec![0; 15]).is_none());
        assert!(AppIcon::new(257, 1, vec![0; 1028]).is_none());
        assert!(AppIcon::new(256, 1, vec![0; 1024]).is_some());
    }

    #[test]
    fn icons_are_delivered_in_batches_of_sixteen_in_list_order() {
        let apps: Vec<_> = (0..40)
            .map(|i| match i {
                _ if i % 5 == 0 => app(&format!("a{i}"), None),
                7 => app("a7", Some(source("missing"))),
                _ => app(&format!("a{i}"), Some(source("ok"))),
            })
            .collect();
        let mut batches: Vec<Vec<String>> = Vec::new();
        deliver_batches(
            &apps,
            |s| (*s != source("missing")).then(pixel),
            |batch| {
                if !batch.is_empty() {
                    batches.push(batch.into_iter().map(|(id, _)| id).collect());
                }
                true
            },
        );
        let sizes: Vec<_> = batches.iter().map(Vec::len).collect();
        assert_eq!(sizes, [16, 15]);
        let expected: Vec<String> = (0..40)
            .filter(|i| i % 5 != 0 && *i != 7)
            .map(|i| format!("a{i}"))
            .collect();
        let got: Vec<String> = batches.concat();
        assert_eq!(got, expected);
    }

    #[test]
    fn loading_stops_when_delivery_fails() {
        let apps: Vec<_> = (0..40)
            .map(|i| app(&format!("a{i}"), Some(source("ok"))))
            .collect();
        let (mut loads, mut deliveries) = (0, 0);
        deliver_batches(
            &apps,
            |_| {
                loads += 1;
                Some(pixel())
            },
            |batch| {
                if batch.is_empty() {
                    return true;
                }
                deliveries += 1;
                false
            },
        );
        assert_eq!((loads, deliveries), (16, 1));
    }

    #[test]
    fn loading_stops_before_the_next_icon_when_nobody_listens() {
        let apps: Vec<_> = (0..40)
            .map(|i| app(&format!("a{i}"), Some(source("ok"))))
            .collect();
        let mut loads = 0;
        let mut probes = 0;
        deliver_batches(
            &apps,
            |_| {
                loads += 1;
                Some(pixel())
            },
            |batch| {
                assert!(batch.is_empty());
                probes += 1;
                probes <= 3
            },
        );
        assert_eq!((loads, probes), (3, 4));
    }

    #[test]
    fn nothing_is_delivered_without_icons() {
        let apps: Vec<_> = (0..5).map(|i| app(&format!("a{i}"), None)).collect();
        let mut deliveries = 0;
        deliver_batches(
            &apps,
            |_| Some(pixel()),
            |_| {
                deliveries += 1;
                true
            },
        );
        assert_eq!(deliveries, 0);
    }
}
