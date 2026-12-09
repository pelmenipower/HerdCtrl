//! Linux application icons: PNG files from the icon theme, `hicolor` and `pixmaps`.
use super::linux::{data_dirs, data_home};
use crate::core::icons::{AppIcon, IconSource, MAX_SIDE};
use std::path::{Path, PathBuf};

/// Files larger than this are skipped before reading.
const MAX_FILE: u64 = 512 * 1024;
/// Theme sizes in order of preference.
const SIZES: [u32; 5] = [48, 64, 32, 128, 256];

/// Theme chain and directories of one icon run; built once per run on the worker.
pub(crate) struct Lookup {
    themes: Vec<String>,
    bases: Vec<PathBuf>,
    pixmaps: PathBuf,
}

impl Lookup {
    /// Current theme from `gsettings get org.gnome.desktop.interface icon-theme`, else
    /// `gtk-icon-theme-name` in `$XDG_CONFIG_HOME/gtk-3.0/settings.ini`, else none; then its
    /// `Inherits` and `hicolor`.
    /// Blocking (process, files): worker threads only.
    pub(crate) fn current() -> Self {
        let mut bases = Vec::new();
        if let Some(home) = data_home() {
            bases.push(home.join("icons"));
        }
        if let Some(home) = std::env::var_os("HOME") {
            bases.push(PathBuf::from(home).join(".icons"));
        }
        bases.extend(data_dirs().into_iter().map(|dir| dir.join("icons")));
        let current = crate::os::linux::output(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "icon-theme"],
        )
        .ok()
        .and_then(|text| parse_gsettings(&text))
        .or_else(gtk_theme);
        let inherits = current
            .as_deref()
            .map(|theme| inherits(theme, &bases))
            .unwrap_or_default();
        Self {
            themes: theme_chain(current, &inherits),
            bases,
            pixmaps: PathBuf::from("/usr/share/pixmaps"),
        }
    }

    /// First candidate that decodes; `File` sources are read directly.
    pub(crate) fn load(&self, source: &IconSource) -> Option<AppIcon> {
        match source {
            IconSource::File(path) => read_png(path),
            IconSource::Theme(name) => candidates(name, &self.themes, &self.bases, &self.pixmaps)
                .iter()
                .find_map(|path| read_png(path)),
        }
    }
}

/// The source for an `Icon=` value: an absolute path ending in `.png` (any case) → `File`;
/// another absolute path → `None` (SVG and XPM keep the letter); a name → `Theme` without a
/// trailing `.png`, `.svg` or `.xpm`; empty names and names with `/`, `\`, `.` or `..` → `None`.
pub(crate) fn source(icon: &str) -> Option<IconSource> {
    let path = Path::new(icon);
    if path.is_absolute() {
        let png = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
        return png.then(|| IconSource::File(path.to_path_buf()));
    }
    let name = [".png", ".svg", ".xpm"]
        .iter()
        .find_map(|ext| icon.strip_suffix(ext))
        .unwrap_or(icon);
    valid_name(name).then(|| IconSource::Theme(name.to_string()))
}

/// A name that cannot lead out of an icon directory.
fn valid_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\'])
}

/// For each theme, each size in `SIZES`, each base: `<base>/<theme>/<n>x<n>/apps/<name>.png`;
/// last `<pixmaps>/<name>.png`.
fn candidates(name: &str, themes: &[String], bases: &[PathBuf], pixmaps: &Path) -> Vec<PathBuf> {
    let file = format!("{name}.png");
    let mut result = Vec::new();
    for theme in themes {
        for size in SIZES {
            for base in bases {
                result.push(
                    base.join(theme)
                        .join(format!("{size}x{size}"))
                        .join("apps")
                        .join(&file),
                );
            }
        }
    }
    result.push(pixmaps.join(&file));
    result
}

/// `[current, its Inherits in order, "hicolor"]` without duplicates; names that `source` would
/// reject are dropped.
fn theme_chain(current: Option<String>, inherits: &[String]) -> Vec<String> {
    let mut chain: Vec<String> = Vec::new();
    let all = current
        .into_iter()
        .chain(inherits.iter().cloned())
        .chain(["hicolor".to_string()]);
    for theme in all {
        if valid_name(&theme) && !chain.contains(&theme) {
            chain.push(theme);
        }
    }
    chain
}

/// `'Yaru'\n` → `Some("Yaru")`; `''` or garbage → `None`.
fn parse_gsettings(output: &str) -> Option<String> {
    let name = output.trim().strip_prefix('\'')?.strip_suffix('\'')?;
    (!name.is_empty()).then(|| name.to_string())
}

/// Value of `key` in `[section]` of an INI text (whitespace around `=` trimmed, `#`/`;`
/// comment lines skipped).
fn ini_value(text: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            inside = header == section;
        } else if inside {
            if let Some((name, value)) = line.split_once('=') {
                if name.trim() == key {
                    let value = value.trim();
                    return (!value.is_empty()).then(|| value.to_string());
                }
            }
        }
    }
    None
}

/// `gtk-icon-theme-name` from the GTK 3 settings file.
fn gtk_theme() -> Option<String> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    let text = std::fs::read_to_string(config.join("gtk-3.0/settings.ini")).ok()?;
    ini_value(&text, "Settings", "gtk-icon-theme-name")
}

/// `Inherits` of `theme`, from the first base that has its `index.theme` (one level only).
fn inherits(theme: &str, bases: &[PathBuf]) -> Vec<String> {
    if !valid_name(theme) {
        return Vec::new();
    }
    let Some(text) = bases
        .iter()
        .find_map(|base| std::fs::read_to_string(base.join(theme).join("index.theme")).ok())
    else {
        return Vec::new();
    };
    ini_value(&text, "Icon Theme", "Inherits")
        .map(|list| {
            list.split(',')
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Width and height from a PNG signature and IHDR header (bytes 16..24, big endian).
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || bytes[..8] != *b"\x89PNG\r\n\x1a\n" || bytes[12..16] != *b"IHDR" {
        return None;
    }
    let side =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    Some((side(16), side(20)))
}

/// Reads `path` if it is a file of at most `MAX_FILE` bytes whose PNG header says both sides
/// are in `1..=MAX_SIDE`, then decodes with `eframe::icon_data::from_png_bytes`.
fn read_png(path: &Path) -> Option<AppIcon> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let (width, height) = png_size(&bytes)?;
    let sides = 1..=MAX_SIDE;
    if !sides.contains(&width) || !sides.contains(&height) {
        return None;
    }
    let data = eframe::icon_data::from_png_bytes(&bytes).ok()?;
    AppIcon::new(data.width, data.height, data.rgba)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::IconData;
    use eframe::icon_data::IconDataExt;
    use std::fs;

    fn png(width: u32, height: u32) -> Vec<u8> {
        IconData {
            rgba: vec![255; (width * height * 4) as usize],
            width,
            height,
        }
        .to_png_bytes()
        .unwrap()
    }

    fn write(root: &Path, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn sources_are_theme_names_or_absolute_pngs() {
        let theme = Some(IconSource::Theme("firefox".into()));
        assert_eq!(source("firefox"), theme);
        assert_eq!(source("firefox.png"), theme);
        assert_eq!(source("firefox.svg"), theme);
        assert_eq!(
            source("org.gnome.Ptyxis"),
            Some(IconSource::Theme("org.gnome.Ptyxis".into()))
        );
        assert_eq!(
            source("/opt/x/app.png"),
            Some(IconSource::File(PathBuf::from("/opt/x/app.png")))
        );
        assert_eq!(
            source("/opt/x/APP.PNG"),
            Some(IconSource::File(PathBuf::from("/opt/x/APP.PNG")))
        );
        assert_eq!(source("/opt/x/app.svg"), None);
        for bad in ["", "../x", "a/b", "..", ".", ".png"] {
            assert_eq!(source(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn candidates_go_theme_then_size_then_base_and_end_in_pixmaps() {
        let (b1, b2, p) = (
            PathBuf::from("/b1"),
            PathBuf::from("/b2"),
            PathBuf::from("/p"),
        );
        let list = candidates("app", &strings(&["T", "hicolor"]), &[b1, b2], &p);
        assert_eq!(list.len(), 2 * 5 * 2 + 1);
        assert_eq!(list[0], Path::new("/b1/T/48x48/apps/app.png"));
        assert_eq!(list[1], Path::new("/b2/T/48x48/apps/app.png"));
        assert_eq!(list[2], Path::new("/b1/T/64x64/apps/app.png"));
        assert_eq!(list[list.len() - 1], Path::new("/p/app.png"));
    }

    #[test]
    fn the_theme_chain_is_current_inherits_and_hicolor_once() {
        assert_eq!(
            theme_chain(Some("Yaru".into()), &strings(&["Humanity", "hicolor"])),
            strings(&["Yaru", "Humanity", "hicolor"])
        );
        assert_eq!(theme_chain(None, &[]), strings(&["hicolor"]));
        assert_eq!(theme_chain(Some("../x".into()), &[]), strings(&["hicolor"]));
    }

    #[test]
    fn gsettings_and_ini_values_are_parsed() {
        assert_eq!(parse_gsettings("'Yaru'\n"), Some("Yaru".to_string()));
        assert_eq!(parse_gsettings("''\n"), None);
        assert_eq!(parse_gsettings("Yaru"), None);
        let settings = "[Settings]\ngtk-icon-theme-name = Papirus\n";
        assert_eq!(
            ini_value(settings, "Settings", "gtk-icon-theme-name"),
            Some("Papirus".to_string())
        );
        let theme = "# note\n[Icon Theme]\nInherits=Humanity,hicolor\n";
        assert_eq!(
            ini_value(theme, "Icon Theme", "Inherits"),
            Some("Humanity,hicolor".to_string())
        );
        assert_eq!(ini_value(theme, "Settings", "Inherits"), None);
        assert_eq!(
            ini_value(settings, "Icon Theme", "gtk-icon-theme-name"),
            None
        );
    }

    #[test]
    fn png_size_reads_the_header() {
        assert_eq!(png_size(&png(3, 2)), Some((3, 2)));
        assert_eq!(png_size(b"not a png"), None);
    }

    #[test]
    fn lookup_prefers_48_px_and_skips_svg_large_and_oversized_files() {
        let root = std::env::temp_dir().join(format!("herdctrl-icons-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write(&root, "icons/T/32x32/apps/a.png", &png(32, 32));
        write(&root, "icons/T/48x48/apps/a.png", &png(48, 48));
        write(&root, "icons/T/scalable/apps/b.svg", b"<svg/>");
        write(&root, "icons/T/48x48/apps/wide.png", &png(300, 1));
        let mut big = png(48, 48);
        big.resize(600 * 1024, 0);
        write(&root, "icons/T/48x48/apps/big.png", &big);
        let direct = write(&root, "pixmaps/c.png", &png(16, 16));
        write(
            &root,
            "icons/T/index.theme",
            b"[Icon Theme]\nInherits=Humanity, hicolor\n",
        );
        let lookup = Lookup {
            themes: strings(&["T", "hicolor"]),
            bases: vec![root.join("icons")],
            pixmaps: root.join("pixmaps"),
        };
        let theme = |name: &str| lookup.load(&IconSource::Theme(name.into()));
        let a = theme("a").unwrap();
        assert_eq!((a.width(), a.height()), (48, 48));
        assert!(theme("b").is_none());
        assert!(theme("wide").is_none());
        assert!(theme("big").is_none());
        assert!(theme("missing").is_none());
        let c = theme("c").unwrap();
        assert_eq!((c.width(), c.height()), (16, 16));
        let file = lookup.load(&IconSource::File(direct)).unwrap();
        assert_eq!(file.width(), 16);
        assert_eq!(
            inherits("T", &[root.join("icons")]),
            strings(&["Humanity", "hicolor"])
        );
        assert!(inherits("Nope", &[root.join("icons")]).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore = "reads the real icon theme"]
    fn linux_real_icons_are_readable() {
        let apps = crate::core::applications::discover();
        for run in 1..=2 {
            let started = std::time::Instant::now();
            let mut found = 0;
            crate::core::icons::load_all(&apps, |batch| {
                found += batch.len();
                true
            });
            println!(
                "run {run}: {found} of {} applications with an icon in {} ms",
                apps.len(),
                started.elapsed().as_millis()
            );
        }
    }
}
