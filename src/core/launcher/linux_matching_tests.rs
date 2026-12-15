//! Linux-only matching tests: they start `/bin/sleep` and inspect `/proc`.
use super::matching::AppMatcher;
use crate::{
    core::{
        applications::{InstalledApp, Start},
        config::Application,
    },
    os::{
        process::{self, Identity},
        Window,
    },
};

#[test]
fn exact_executable_identity_does_not_match_unrelated_apps() {
    let app = InstalledApp {
        application: Application {
            id: "example".into(),
            name: "Example".into(),
        },
        description: String::new(),
        argv: vec!["/bin/sleep".into()],
        directory: None,
        desktop_file: "/does/not/exist.desktop".into(),
        is_terminal: false,
        terminal_exec: None,
        new_window_argv: None,
        start: Start::Spawn,
        icon: None,
        opens_in_windows_terminal: false,
    };
    let mut matcher = AppMatcher::new(&app, "");
    assert!(matcher.owns(&Identity {
        executable: process::executable_path("/bin/sleep"),
        ..Default::default()
    }));
    assert!(!matcher.owns(&Identity {
        executable: process::executable_path("/bin/true"),
        ..Default::default()
    }));
    matcher.desktop_file = Some("/tmp/example.desktop".into());
    assert!(
        !matcher.owns(&Identity {
            executable: process::executable_path("/bin/true"),
            desktop_file: matcher.desktop_file.clone(),
            ..Default::default()
        }),
        "An inherited desktop marker must not match a different native executable"
    );
    assert!(
        matcher.owns(&Identity {
            executable: Some("/opt/zen/zen.moz-backup (deleted)".into()),
            executable_replaced: true,
            desktop_file: matcher.desktop_file.clone(),
            ..Default::default()
        }),
        "A self-updated app is still recognised by its desktop launch"
    );
    assert!(!matcher.owns(&Identity {
        executable: Some("/opt/other (deleted)".into()),
        executable_replaced: true,
        ..Default::default()
    }));
    let mut shared = app.clone();
    shared.argv = vec!["/bin/sh".into()];
    assert!(!AppMatcher::new(&shared, "").owns(&Identity {
        executable: process::executable_path("/bin/sh"),
        ..Default::default()
    }));
}

#[test]
fn terminal_programs_do_not_reuse_other_programs_or_ambiguous_windows() {
    let mut child = std::process::Command::new("/bin/sleep")
        .arg("3")
        .env("HERDCTRL_TERMINAL_COMMAND", "herdr")
        .spawn()
        .unwrap();
    let app = InstalledApp {
        application: Application {
            id: "terminal".into(),
            name: "Terminal".into(),
        },
        description: String::new(),
        argv: vec!["/bin/sleep".into()],
        directory: None,
        desktop_file: "/does/not/exist.desktop".into(),
        is_terminal: true,
        terminal_exec: Some(vec!["--".into()]),
        new_window_argv: None,
        start: Start::Spawn,
        icon: None,
        opens_in_windows_terminal: false,
    };
    let window = Window {
        id: "1".into(),
        pid: child.id(),
    };
    // /proc can briefly expose the pre-exec environment after spawn.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
    while process::identity(child.id()).terminal_command.as_deref() != Some("herdr") {
        assert!(
            std::time::Instant::now() < deadline,
            "Child environment was not initialized"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let windows = vec![window.clone()];
    assert!(AppMatcher::new(&app, "herdr").reusable(&window, &windows));
    assert!(!AppMatcher::new(&app, "htop").reusable(&window, &windows));
    assert!(!AppMatcher::new(&app, "").reusable(&window, &windows));
    let ambiguous = vec![
        window.clone(),
        Window {
            id: "2".into(),
            pid: child.id(),
        },
    ];
    assert!(!AppMatcher::new(&app, "herdr").reusable(&window, &ambiguous));
    let _ = child.kill();
    let _ = child.wait();
}
