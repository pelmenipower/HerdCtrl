#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
mod core;
mod os;
mod tray;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mode = cli::parse(
        std::env::args_os()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned()),
    );
    // Every mode: the tray, the identify helper and the editor all read monitor geometry.
    #[cfg(windows)]
    os::windows::enable_dpi_awareness();
    match mode {
        cli::Mode::Version => {
            // The GUI subsystem has no console; borrow the parent's so the line is readable.
            #[cfg(windows)]
            os::windows::attach_parent_console();
            println!("{}", cli::version_line());
            return Ok(());
        }
        cli::Mode::Help => {
            #[cfg(windows)]
            os::windows::attach_parent_console();
            print!("{}", cli::USAGE);
            return Ok(());
        }
        cli::Mode::Unknown(message) => {
            #[cfg(windows)]
            os::windows::attach_parent_console();
            eprintln!("herdctrl: {message}");
            eprint!("{}", cli::USAGE);
            std::process::exit(2);
        }
        cli::Mode::Identify(raw) => return ui::identify::run_helper(&raw),
        cli::Mode::Tray => return tray::run().map_err(Into::into),
        cli::Mode::Editor => {}
    }
    // Editor only, and before any thread exists: it sets variables the Vulkan loader reads.
    ui::renderer::prepare();
    let Some(_editor) = tray::lock(tray::EDITOR_LOCK)? else {
        eprintln!("The HerdCtrl editor is already open");
        return Ok(());
    };
    // The tray owns the global hotkeys, so they keep working after the editor closes.
    let tray = tray::ensure_running().err();
    let path = core::config::Config::path().map_err(std::io::Error::other)?;
    let config = core::config::Config::load(&path).map_err(std::io::Error::other)?;
    let mut options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!(
                "../assets/icon.png"
            ))?)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0]),
        ..Default::default()
    };
    ui::renderer::configure(&mut options);
    eframe::run_native(
        "HerdCtrl",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ui::dashboard::Dashboard::new(
                cc, config, path, tray,
            )))
        }),
    )
    .map_err(ui::renderer::fall_back_to_glow)
}
