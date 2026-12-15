# PRD acceptance record

`PRD.md` is the product specification, including the user-approved GNOME/Wayland scope in section 4.6. This record distinguishes implemented functionality from verified acceptance.

| PRD requirement | Implementation / verification |
| --- | --- |
| 4.1 Multi-monitor geometry | Spatially ordered monitor numbers now match the canvas, dropdown and temporary physical-screen labels. Four GNOME label positions, timed cleanup and cancellation verified. XRandR discovery includes offsets; full scaling/rotation acceptance remains open. |
| 4.2 Visual zone editor | Default snapping to borders, halves/thirds/quarters and neighbouring edges, collision prevention, guides, existing-overlap warnings and Align edges added. Headless real-pointer tests cover drawing, moving and resizing. App picker/terminal configuration remains available. |
| 4.3 Profiles and persistence | Named views, JSON serialization, validation, private atomic saves and malformed-config rejection. Existing command layouts load; selected app ID/name persists. New roundtrip and real GUI save checks passed. |
| 4.4 Dashboard and global shortcuts | Hotkeys now live in the `--tray` process (see "Tray process — 2026-11-09"). Earlier: GUI launch button and global shortcut activation passed on GNOME 50.1; shortcut sent through Mutter's virtual keyboard with a separate GTK Wayland test window open. Physical keypress and shortcut conflict acceptance remain open. |
| 4.5 Launch and move engine | Reuses identifiable existing application/terminal windows, starts missing ones and reserves each window once per view. Real Zen/herdr reuse and a fresh terminal program with an actual TTY passed, including repeated launches. Four-monitor Wayland/XWayland launch/resize tests also pass. Separate X11-session acceptance remains open. |
| 4.6 GNOME / Wayland | Extension active and bridge connected on GNOME 50.1. Live engine, GUI launch and compositor shortcut tests pass. Native absolute origin, fractional scaling, real hotplug, unrelated-window geometry and extension recovery remain open. |
| 5 Structure | Separate core, UI and Linux OS modules. Editable SVG icon and exported 256-pixel PNG provided; PNG is embedded in the native window. Desktop icon presentation remains unverified. |
| 6 Binary <15 MB | 4,900,320 bytes (4.90 MB), optimized and stripped x86_64 Linux build after the 2026-11-07 review fixes; meets size target. |
| 6 Warm startup <100 ms | Latest five warm visibility samples: median 86.20 ms, range 75.95–96.78 ms. Visibility is not first rendered frame; first-frame acceptance remains open. |
| 6 Active RSS <30 MB | Fails: median main-process RSS 80,356 KiB (~78.5 MiB) over nine starts one second after the window appears (2026-11-07 investigation, unchanged build). About 41 MB of it is Mesa's `libLLVM` mapping and ~10 MB is `libgallium`; no kept code change reduced it. Identification additionally uses one temporary helper process; its sampled RSS was 81,220 KiB (~83.2 MB) for four labels. See "RSS investigation — 2026-11-07". |
| 6 Reliability | UI does not perform helper-process polling. Five-second polling budget after launch delay; helper-process timeouts can extend elapsed completion time. |

## Desktop acceptance procedure

On Ubuntu X11 with `wmctrl`, `xrandr`, and two connected displays:

1. Draw, drag and resize zones on both displays, including one with a negative virtual offset; save, restart and check preservation.
2. Launch `xterm` into each zone and inspect geometry with `wmctrl -lG`. Check resizing after a resolution change.
3. Assign a free global hotkey, save, focus another app, then trigger the view. Confirm conflicting shortcuts are reported.
4. Launch a command that creates no window and verify a timeout message while the editor remains responsive.
5. Disconnect a target display and confirm an error without moving an unrelated window.
6. Check malformed JSON, interrupted saves, and unsaved-close behavior.
7. Measure warm startup to first visible frame and active RSS; record desktop, GPU, monitor scales, executable size and measurements before claiming PRD performance acceptance.

## Local verification — 2026-10-31

- `cargo fmt --check`: passed.
- `cargo clippy --all-targets --locked -- -D warnings`: passed.
- `cargo test --locked`: 7 passed, 0 failed.
- `cargo build --release --locked`: passed with Rust 1.99.1.
- GUI startup smoke: remained running for eight seconds on XWayland, no stderr output; terminated by test timeout. Temporary copies of `libxkbcommon-x11-0` and `libxcb-xkb1` were needed on this host. This checks process startup, not visual or interaction acceptance.
- Host session is Wayland. Full X11 window herding and hotkey integration remain unverified.
- Rust toolchain used for local verification is in `/tmp/herdctrl-cargo` and `/tmp/herdctrl-rustup`; it was not installed system-wide.

## Repeatable X11 acceptance tooling — 2026-10-31

- Three opt-in engine integration tests cover PRD 4.1 / 4.5: placement on every active monitor, preservation of an unrelated window, asynchronous no-window timeout reporting, and refusing to execute a command for a disconnected target. Geometry tolerance is 32 pixels for terminal character increments and window decorations; this is not pixel-perfect acceptance.
- `scripts/check-x11.py` covers the PRD 4.4 global shortcut with another application focused, checks that the GUI remains alive after a no-window launch, and records binary size, warm startup to a visible window, and RSS one second after visibility. One warm-up run is excluded. Visible-window timing does not prove the PRD 6 first-frame target, and the RSS samples do not measure peak memory.
- CI is configured to run the engine and GUI checks under Xvfb/Openbox and upload measurements. This workflow has not been executed or verified in this workspace; virtual displays do not replace the physical Ubuntu/X11 acceptance procedure above.
- Current sandbox cannot connect to host display `:0`; the host session is Wayland. Xvfb, Openbox, wmctrl, xterm and xdotool are not installed. Downloading temporary test packages failed because the package host could not be resolved. The GUI runner correctly refuses this environment rather than reporting a pass.
- Physical monitor scaling, resolution changes, editor interactions, shortcut conflicts, unsaved-close behavior and actual first-frame/RAM acceptance remain open. No new desktop performance result is claimed.
- Local checks after adding the tooling: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (7 passed, 3 X11 tests explicitly ignored) and `cargo build --release --locked` passed. Python syntax, workflow YAML, embedded CI shell syntax and `git diff --check` passed. The GUI runner's help and non-X11 preflight were checked; its actual desktop path remains unverified.

## Icon and coordinate/editor verification — 2026-10-31

- PRD 5: added `assets/icon.svg` and `assets/icon.png`, visually inspected the exported icon, and embedded it through the native viewport builder without adding runtime dependencies.
- PRD 4.2 / 4.5: reproduced a one-pixel gap between thirds of a 1366-pixel monitor. Coordinate conversion now rounds shared edges instead of rounding position and width independently. Regression coverage checks adjacent columns and rows at 1366×768, 2560×1440 and 3840×2160 with negative offsets and transform factors 1.0, 1.5 and 2.0. A subpixel zone at the far edge is kept within the monitor with a minimum size of one pixel.
- PRD 4.2: headless egui tests send press, motion and release events through the real canvas. They verify drawing independent of pointer sampling, dragging against the monitor limits without resizing, resizing without moving the origin, and finishing a drawing outside the monitor. They supplement native input/rendering checks, which remain open.
- PRD 4.1: no new claim about full monitor scaling or rotation support. XRandR horizontal transform detection remains the existing implementation; matching the actual desktop geometry and toolkit scale still needs Ubuntu/X11 acceptance.
- Local verification: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (13 passed, 3 X11 tests explicitly ignored), `cargo build --release --locked`, PNG decoding and `git diff --check` passed. Release binary size: 4,492,024 bytes. No desktop timing or memory measurement was possible in this sandbox.

## GNOME / Wayland implementation — 2026-10-31

- User explicitly approved extending the X11-only scope to the current Ubuntu GNOME/Wayland desktop. PRD 4.6 records the extension, logical coordinates, global shortcut behavior and compatibility boundary. Host GNOME Shell version is 50.1; the extension metadata targets GNOME 50 only.
- Discovery and launch workers select a GNOME backend on a GNOME Wayland session. All compositor calls use a versioned JSON protocol over session D-Bus, via bounded `gdbus` helper calls outside the UI thread. An unsupported Wayland compositor is rejected instead of silently falling back to X11. The existing egui renderer runs through XWayland; this does not restrict the compositor bridge to X11 client windows.
- The extension reads logical monitor rectangles, connector names and scale from Mutter, enumerates eligible windows and PIDs, and rechecks window PID, connected target monitor and rectangle before movement. It uses `unmaximize()` with the no-argument signature present in GNOME 50.
- Shortcuts use compositor accelerator grabs with autorepeat suppressed. Configuration generations reject stale triggers after view deletion/reconfiguration. A single-owner heartbeat lease expires after 15 seconds without polling (checked every 5 seconds); disable clears grabs and pending triggers. Conflicts are reported, and workers reconnect after the extension becomes available again.
- Local Mutter typelib inspection confirmed the used GNOME 50 monitor, window and accelerator methods and their signatures. This checks API availability, not runtime behavior inside the Shell.
- Seven compositor-independent JavaScript tests cover logical geometry, matching window/PID pairs, disconnected monitors, rectangle validation, shortcut conflicts, single-owner sessions, heartbeat expiry, reconfiguration, disable and malformed requests. Rust tests cover backend selection, GVariant/JSON decoding, saved-shortcut conversion and stale trigger rejection. These are simulated protocol tests, not live GNOME acceptance.
- The extension ZIP was successfully installed with `gnome-extensions install` into isolated temporary data/cache directories. The running user's extension directory and session were not changed. Script `scripts/install-gnome-extension.sh` handles installation/enablement when run from the user's normal terminal; `scripts/check-gnome.py` provides a read-only connectivity diagnostic.
- Live Shell D-Bus access is denied in this sandbox. Even an isolated `dbus-run-session` cannot bind its socket. Actual extension activation, native Wayland launch/placement, shortcut activation, fractional scaling, monitor hotplug and timing/RSS acceptance therefore remain open.
- CI additionally includes a Rust → `gdbus` → GJS controller roundtrip on an isolated D-Bus with a simulated compositor. This verifies protocol plumbing when CI runs it; the test is explicitly ignored in normal local runs and was not executable in this sandbox. A direct controller import/state call and GVariant formatting were verified with the installed GJS interpreter without a session bus.
- Final local checks: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (18 passed, 4 explicitly ignored integration tests), `cargo build --release --locked`, seven JavaScript controller tests, extension/script syntax, workflow YAML/embedded shell syntax, ZIP integrity and `git diff --check` passed. Binary size is 4,587,360 bytes. These checks do not establish live GNOME or performance acceptance.

### Live GNOME acceptance procedure

1. Run `bash scripts/install-gnome-extension.sh` outside the sandbox. If needed, log out/in and run `gnome-extensions enable herdctrl@herdctrl.local`. Confirm `python3 scripts/check-gnome.py` reports `connected` and correct logical monitor geometry/scales.
2. Start HerdCtrl, refresh displays, and draw/save/reload zones on each monitor. Check fractional scaling and resolution changes without applying scale a second time.
3. Launch a native Wayland application that creates a new process/window (avoid single-instance delegation), then an XWayland terminal. Confirm placement, resize, and that existing/unrelated windows stay untouched. Applications may still impose minimum sizes or compositor constraints.
4. Assign an unused global shortcut, save, focus a different application and press it. Confirm one launch per press and a visible error for a conflicting shortcut. Delete/reorder views and ensure old shortcuts cannot launch a different view.
5. Test a command with no window, a disconnected monitor, extension disable/re-enable, and app termination. Check GUI responsiveness, error messages, automatic shortcut reconnection, and release of grabs within about 20 seconds after termination.
6. Measure first rendered frame and active RSS on the real desktop before accepting PRD 6. Existing Xvfb visibility measurements do not establish these GNOME targets.

## Live GNOME desktop verification — 2026-11-06

- Environment: Ubuntu, GNOME Shell 50.1 on Wayland, HerdCtrl rendered through XWayland. Four physical monitors at scale 1: DP-6 (1920×1080 at 0,1200), DP-5 (1920×1080 at 1920,1200), DP-2 (1920×1200 at 1920,0), DP-7 (1920×1200 at 0,0).
- Two actual startup blockers were found and corrected on the host: the installed extension was disabled, and the GUI's `libxkbcommon-x11-0` / `libxcb-xkb1` runtime dependencies were absent. The extension is now ACTIVE and both Ubuntu packages are installed system-wide. No application source change was needed to remove these blockers.
- PRD 4.1 / 4.5 / 4.6: the opt-in Rust test `gnome_live_launch_and_resize_on_each_monitor` passed through the real launch engine and compositor bridge. Eight GTK windows (native Wayland and XWayland on each monitor) reported the expected size and connector. XWayland absolute X/Y coordinates matched exactly. Native Wayland absolute origins are deliberately not claimed. The helper uses undecorated windows; decorated apps and minimum-size constraints need separate acceptance. The test also passed the asynchronous no-window timeout and rejected a nonexistent monitor before running its command. Report: `target/gnome-live-acceptance.json`.
- PRD 4.4 / 4.6: a temporary profile loaded in the release GUI displayed all four monitors. An automated XTest click on **Launch selected view** launched and resized the GTK Wayland helper on DP-6 (768×540). A `Control+Alt+Shift+F10` keystroke sent through a short-lived Mutter RemoteDesktop virtual-keyboard session triggered a second launch while the GTK helper was open. This tests real compositor input and extension event delivery, but does not replace a physical keyboard test. The virtual input session was stopped and the test GUI/helpers closed. Report: `target/gnome-gui-acceptance.json`; these GUI checks used a temporary Python/GJS harness, not a committed GUI regression runner. Saved user profiles were not modified by the tests.
- PRD 6: optimized binary remains 4,587,360 bytes. A separate measurement used one warmup followed by five release-GUI starts, a populated temporary profile, a visible-window probe via X11 properties and RSS from `/proc` one second later. Visible-window times: 80.10, 75.15, 87.57, 87.86 and 79.99 ms (median 80.10 ms). RSS: 78,720, 78,728, 79,012, 78,832 and 78,864 KiB. The RAM target is **not met**; no PRD change was made. Visibility does not establish the first-rendered-frame target. GPU/driver contribution and memory optimization have not been investigated. Report: `target/gnome-startup-measurements.json`.
- Validation: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (18 passed, five opt-in integration tests ignored), `cargo build --release --locked`, seven JavaScript controller tests and the separately invoked live GNOME test passed. Rust 1.99.1 plus rustfmt/clippy were restored under `/tmp/herdctrl-cargo` and `/tmp/herdctrl-rustup`; this temporary development toolchain is not a system installation.
- Remaining acceptance: native Wayland exact origin, preserving unrelated-window geometry in a live GNOME test, fractional scaling, resolution changes, real monitor hotplug, interactive zone creation/edit/save/reload, unsaved-close behavior, physical shortcut presses/conflicts, extension disable/re-enable and expiry/reconnection. X11-session acceptance and the CI mock-bus integration were not run in this session. This is partial live GNOME acceptance, not full PRD completion.

## Application selection and usability — 2026-11-06

- User requested assigning applications without typing commands. This implements PRD 1 / 4.2's application assignment and preserves optional commands; `PRD.md` was not changed. Drawing a zone opens a searchable application picker. Existing populated views select their first zone, assigned app names appear on the canvas, and commands, delay and numerical bounds are collapsed under Advanced. Views with unassigned empty zones cannot be launched and explain the missing step.
- Discovery uses the XDG desktop entries on a background worker, respects user overrides (including Hidden masking), NoDisplay, desktop visibility and TryExec, and supports localized names. Argument parsing/field-code expansion yields direct process arguments; it does not interpolate them through a shell. Terminal=true entries use the existing `xdg-terminal-exec` helper when available. Default gettext support is disabled on the parser dependency, with no new native build dependency or web runtime.
- PRD 4.3 / 4.5: a zone optionally persists the selected app's ID/name and resolves its current executable at launch. Older command-only layouts still load. GNOME Ptyxis and Text Editor use their supported standalone option. Other single-instance applications can still delegate to an existing process; an actionable message is shown if a separate window cannot be matched. Assigning an already-open window is not implemented, and no broad title-based matching or movement of existing windows was added.
- Regression tests cover localized names, quoted arguments kept as data, field-code expansion, hidden user entries masking system entries, desktop visibility, missing TryExec, command-layout compatibility, app-selection roundtrips and real headless-egui search/Enter events. The Enter test reproduced and fixed a focus-loss bug in the picker.
- Real GNOME GUI acceptance: with an empty zone and temporary profile, used Mutter's virtual keyboard to navigate to Choose application, type `ptyxis`, select Terminal with Enter, save through the GUI, then activate Launch selected view. The saved JSON contained `application.id=org.gnome.Ptyxis` and an empty command; a new native Ptyxis window appeared and Activity reported `Zone 1: positioned`. The test app and its terminal were closed. Mouse automation was inconclusive; this is keyboard-driven desktop acceptance. A separate direct selected-app/global-shortcut launch also passed. Reports: `target/application-picker-acceptance.json` and `target/selected-application-acceptance.json`.
- Re-ran the live launch-engine test after the launcher changes: native Wayland and XWayland helpers passed on all three monitors connected at that time (DP-6 at 0,0; DP-7 at 1920,0; DP-5 at 3840,0; all scale 1), including exact XWayland coordinates, no-window timeout and nonexistent-target rejection. This does not establish hotplug acceptance. The latest report replaces `target/gnome-live-acceptance.json`.
- The user's existing GUI had two unsaved views and one zone. These were saved using the GUI's own Save layouts action before a normal window-manager close and restart. The new version loaded the same saved JSON without modifying it.
- Final checks: fmt, Clippy with warnings denied, 22 Rust tests (five opt-in integration tests ignored), release build, separately invoked live GNOME launch test and `git diff --check` passed. Release size: 4,711,896 bytes. Five warm visible-window measurements after one excluded warmup: 82.07, 70.73, 82.45, 80.71, 69.68 ms (median 80.71 ms); RSS after one second: 79,240, 79,164, 79,232, 79,224, 79,172 KiB. RSS still fails PRD 6, and first-rendered-frame time remains unverified. Other open desktop acceptance items above remain open.

## Existing windows and terminal programs — 2026-11-07

- User explicitly requested arranging already open applications and running `herdr` inside a terminal. This instruction takes precedence over PRD 4.5's unconditional spawn-first sequence. `PRD.md` was not rewritten. Affected requirements: 4.2 terminal configuration, 4.3 persisted modes, 4.5 reuse/launch pipeline, 4.6 compositor placement and unrelated-window protection.
- Launch workers now reserve an existing eligible window before spawning. Identification uses the dedicated native executable, or a desktop-entry origin for shared launchers/wrappers. A different native executable cannot match merely because it inherited the same desktop marker. Shared interpreters alone and window titles are never sufficient. If several app windows match, the lowest stable available window ID is selected. Reservations prevent one window serving two zones, and complete view runs are serialized outside the UI thread so rapid repeat activation does not race into duplicate launches.
- New windows may also be matched to an identifiable existing application process when a single-instance app delegates window creation. Existing and new placements use PID checks in the GNOME backend; X11 placement now rechecks the current window ID/PID before wmctrl movement. Wrapper/sandbox identity and multi-zone single-instance shortages still have limits documented in README; there is no unconditional matching claim for every desktop app.
- Terminal applications expose Program in terminal as a normal zone property. Selecting a terminal for a legacy custom command preserves that command as the terminal program. Advanced custom commands can use Run in terminal and the configured default terminal. Terminal programs get a real PTY via the terminal executable, rather than the launcher's null stdin/stdout. The command and mode persist with backward-compatible defaults. Dedicated sessions carry their program identity for reuse. An existing external simple command can be matched through descendants only if the terminal PID owns one eligible window; ambiguous shared multi-window terminals are not guessed.
- Added regression checks for executable identity, inherited desktop markers, interpreter ambiguity, distinct window reservations, terminal-program identity, ambiguous terminal windows and terminal-command persistence. The existing new-window exclusion test now exercises the production predicate. The opt-in `gnome_live_terminal_program_has_tty_and_reuses_its_window` test checks that stdin/stdout are TTYs, that the program executes once, and that two rapid repeats reuse the same dedicated window. Its own terminal is closed after the test.
- Real user-layout acceptance on GNOME 50.1: two pre-existing Zen window IDs remained unchanged after two view activations; the selected older window was arranged without launching another Zen window. The existing Ptyxis window (PID 10445) with `herdr` (PID 12779) was reused, preserving both IDs and the running program. Activity reported existing window arranged for both zones on the second activation. Report: `target/existing-window-herdr-acceptance.json`. The current session's unrelated browser/terminal windows were not closed. The user's bare `herdr` zone was converted to Terminal plus terminal_command=herdr; both views and all bounds were preserved. A private copy of the original JSON was saved as `~/.config/herdctrl/layouts.before-terminal-fix-20261107-084600.json` before migration, while HerdCtrl was closed.
- Validation passed: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, 24 Rust tests (six opt-in integration tests ignored), `cargo build --release --locked`, and both separately invoked GNOME live tests. Four-monitor native Wayland and XWayland placement, no-window timeout and disconnected-target rejection passed again. Exact native Wayland origins, physical shortcut input, shared-terminal disambiguation, live unrelated-window geometry assertions and X11-session acceptance remain open as previously noted.
- PRD 6 measured again after the final change: binary 4,764,808 bytes; warm visibility samples after one excluded warmup 83.12, 77.47, 68.85, 81.81 and 72.15 ms (median 77.47 ms); RSS after one second 79,272, 79,412, 79,460, 79,244 and 79,364 KiB. Report: `target/gnome-startup-measurements.json`, including current four-monitor geometry. Binary size passes, active RAM remains above 30 MB, and visible-window timing does not prove the first-rendered-frame target.

## Docking and monitor identification — 2026-11-07

- User requested automatic docking while drawing zones and an Identify action for real monitors. Affected requirements: PRD 4.1 monitor/canvas correspondence, 4.2 zone editing and percentage geometry, 4.3 preserving connector assignments, and 4.6 compositor-based placement. `PRD.md` was not changed.
- Snap zones defaults on. Drawing, dragging and bottom-right resizing align to display borders, halves, thirds, quarters and neighbouring zone edges. New gestures avoid overlap; an occupied drawing origin produces a message instead of a new zone. Moving preserves dimensions and resizing preserves the origin. Absolute drag displacement avoids getting permanently stuck on a guide during slow motion. Guides appear only during interaction, and clipped zone captions no longer spill into neighbouring zones.
- Existing overlaps are highlighted with a visible explanation. Align edges repairs imprecise stored bounds without changing app/program assignments. Saved overlaps are not rejected or rewritten on load, numeric Advanced edits remain exact, and free placement is available by turning snapping off. Very crowded layouts can still need manual resizing. GUI acceptance used Align edges and Save layouts on the user's two zones: bounds are now exact left/right halves; Zen, Terminal/herdr, both views and monitor connector DP-7 remain preserved. A private pre-change backup is at `~/.config/herdctrl/layouts.before-docking-20261107-092116.json`. Report: `target/docking-editor-acceptance.json`.
- Monitors are numbered top to bottom, then left to right. The same number is shown on each canvas screen and in the zone's Monitor dropdown. Connector names remain the persisted identity, so a display-order change does not silently remap layouts. Identification displays a large number, connector and geometry for five seconds, with Hide numbers for early dismissal. On this host: 1=DP-7, 2=DP-2, 3=DP-6, 4=DP-5.
- Identification uses one short-lived copy of the Rust executable with several native viewports, no configuration/hotkey initialization, and staged creation. The background worker associates only that helper PID's new windows, then positions them through the existing GNOME bridge or X11 backend. No GNOME extension change, compositor API bypass, web runtime or new dependency was introduced. IPC cancellation, a helper failsafe and worker cleanup remove the entire set on close/failure. The editor regains focus once labels are ready.
- Geometry tests cover approximate adjacent painting, collision-free movement/resizing, reverse drawing, rejecting occupied starts, slow drag escape, exact half alignment, unchanged assignments and adjacent rounded pixel edges at several resolutions. A separate numbering test covers negative display offsets and mixed reported scales. All earlier canvas pointer tests still pass. An older process-identity test was made deterministic by waiting for its child process environment to be initialized; production matching was not changed for that test fix.
- Real GNOME 50.1 acceptance passed: four viewport positions were checked at their actual monitor centers via X11 client geometry; early cancellation and natural expiry both removed all helper windows. The real GUI Identify button also showed all four numbered cards, with editor focus restored, and the rendered card was visually inspected. One helper PID supplied all four viewports; its RSS sample was 81,220 KiB. Report: `target/monitor-identification-acceptance.json`. The corrected layout was launched through the dashboard. No saved hotkey or app assignment was changed by identification.
- Final checks passed: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (31 passed, seven opt-in tests ignored), `cargo build --release --locked`, the separately invoked live GNOME identification test and `git diff --check`. X11 tools Xvfb/Openbox/wmctrl/xterm/xdotool are absent on this host, so a separate X11-session integration run remains open. Real fractional scaling, rotated/mirrored monitor identification and hotplug during a label session remain unverified; earlier full desktop acceptance limits still apply.
- PRD 6: final binary 4,852,872 bytes. Five warm visibility samples after one excluded warmup: 90.57, 96.78, 86.20, 81.23, 75.95 ms (median 86.20 ms). Main-process RSS after one second: 76,868, 76,844, 76,764, 76,728, 76,724 KiB. Report: `target/gnome-startup-measurements.json`. These are visibility/RSS samples, not first-frame or peak-memory acceptance. RAM remains above the PRD target, including additional temporary identification memory; no memory-target compliance is claimed.

## Zone list drag-and-drop — 2026-11-07

- User explicitly requested moving/reordering zone entries below the monitors within a view. This extends the editor interaction in PRD 4.2 and uses PRD 4.3's existing persisted zone array; `PRD.md` and the JSON schema were not changed.
- The zone list now has numbered draggable buttons with painted grip dots and an insertion marker. Targets include gaps and wrapped rows. A click still selects the zone for editing; Escape or dropping outside cancels. Drops from another view are rejected. Reordering marks the layout dirty and Save layouts persists the array order. Geometry, monitor connector, application, terminal program, delay and the selected zone's identity are preserved.
- Five regression tests cover actual headless-egui pointer press/move/release events in both directions and across wrapped rows, click selection, outside-drop and Escape cancellation, cross-view rejection, selected-neighbour adjustment, no-op/invalid moves, and JSON order/assignment roundtrip. The wrapped-row test caught a scoped-widget layout issue; entries now wrap as complete buttons without compressing their captions. Grip dots are painted directly to avoid missing font glyphs.
- Required checks passed: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (36 passed, seven opt-in integrations ignored), `cargo build --release --locked`, and `git diff --check`. Native GNOME window rendering was visually inspected; pointer drag acceptance is through real egui input events in headless tests, not a new physical-mouse desktop test. Launch/compositor behavior was unchanged; previously documented X11-session, fractional-scaling and desktop acceptance limits remain open.
- Existing unsaved edits were saved through the running GUI before its normal close. Private pre-save copies are under `~/.config/herdctrl/layouts.before-zone-order-20261107-*.json`. Both views, Zen and Terminal/herdr assignments and monitor bounds were preserved; the user's zone order was not rearranged for demonstration. The final release was opened on the user's saved profile.
- PRD 6 measured for the final build: 4,858,528-byte binary; warm visible-window samples 80.15, 84.93, 73.99, 81.96 and 78.95 ms after one excluded warmup (median 80.15 ms). RSS after one second: 77,528, 77,600, 77,512, 77,524 and 77,584 KiB. Report: `target/gnome-startup-measurements.json`. Binary size meets the target; RAM remains above 30 MB, and visible-window timing does not establish first-frame timing.

## Drag zones between monitor previews — 2026-11-07

- User clarified that a zone must be dragged directly from one monitor preview onto another within the same view. The previous zone-list ordering change did not address that request. Affected requirements: PRD objective 3 and sections 4.1/4.2 (multi-monitor visual editor), 4.3 (saved connector/bounds), and 4.6 (unchanged use of logical compositor coordinates). `PRD.md` was not changed.
- Movement is now processed once per frame against all monitor rectangles, independently of monitor rendering order. Entering another preview changes the zone's connector and maps the original grab offset into that screen's percentage coordinates. Relative width/height, selection, application/program, name and delay are preserved. The destination is highlighted and the existing docking/collision rules apply there. With snapping enabled a full destination is rejected with feedback, preserving the last valid placement. Between/outside screens, movement clamps to the last valid monitor; Escape restores the original connector and bounds. Free placement with snapping disabled remains available. Resizing stays on its current monitor.
- Four new headless-egui pointer tests cover transfers in both monitor-list directions, negative offsets, different resolutions and reported scales, a lower screen separated by a gap, snapping disabled, occupied-target rejection, Escape restoration, docking beside a target neighbour, preserved metadata and JSON roundtrip. All earlier drawing, dragging and resizing tests still pass.
- Required checks passed: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (40 passed, seven opt-in integrations ignored), `cargo build --release --locked`, and `git diff --check`. Pointer interaction acceptance uses the actual egui event path in headless tests. Native GNOME rendering/restart was checked separately; physical-mouse multi-monitor dragging and a separate X11 desktop session remain unverified. No launch-engine or compositor bridge change was required; prior integration limits remain open.
- The user's unsaved edits (including the resized Zen zone) were saved using the existing GUI before normal close; a private prior-file backup is `~/.config/herdctrl/layouts.before-monitor-transfer-20261107-095526.json`. No zone was reassigned in the user profile as a demonstration. The final release was reopened with the saved profile.
- PRD 6 measured on the final build: binary 4,861,944 bytes. Warm visible-window samples after one excluded warmup: 85.12, 86.83, 87.15, 84.46 and 91.64 ms (median 86.83 ms); RSS after one second: 77,684, 77,568, 77,680, 77,444 and 77,536 KiB. Report: `target/gnome-startup-measurements.json`. Binary size passes; memory still exceeds the 30 MB target, and visibility does not establish first-rendered-frame timing.

## Monitor caption spacing — 2026-11-07

- User requested smaller monitor headings that do not overlap zones. Affected requirements: PRD 4.1's readable monitor preview and 4.2's unobstructed zone editing. `PRD.md` was not changed.
- Replaced the opaque 25-point overlay bars and 14-point text with muted, regular 11-point captions above the editable screens. Number/connector identity remains available; a hover tooltip supplies monitor name and resolution. Preview rows have a 22-point presentation gutter, preserving each screen's aspect ratio and its complete percentage-based editing area. Saved geometry and compositor coordinates are unchanged. Zone titles no longer reserve space for an overlay header.
- Added one layout regression check with a portrait screen beside two stacked landscape screens, negative offsets and differing scales: caption rectangles stay inside the canvas, outside every editable screen, and screen aspect ratios/full-zone coverage remain intact. Adjusted the existing multi-monitor pointer fixture to account for the new presentation gutters; cross-monitor movement, drawing, resizing and docking checks still run through actual egui input events.
- Checks passed: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (41 passed, seven opt-in integrations ignored), `cargo build --release --locked`, and `git diff --check`. Visually inspected the final native GNOME window with four monitors: captions occupy the row gutters; Terminal and Zen zone titles remain unobscured. Existing unsaved edits were saved through the GUI before normal close, with a private pre-save backup at `~/.config/herdctrl/layouts.before-monitor-captions-20261107-102113.json`. The final release is running on the user's current layout, including Zen on DP-6. Prior X11-session, physical-mouse and fractional-scaling acceptance limits remain open.
- PRD 6: final binary 4,866,720 bytes; warm visible-window samples after one excluded warmup 93.01, 81.32, 77.62, 72.01 and 76.01 ms (median 77.62 ms); RSS after one second 77,440, 77,672, 77,564, 77,540 and 77,448 KiB. Report: `target/gnome-startup-measurements.json`. Binary size passes; RAM remains above 30 MB, and visible-window timing does not establish the first-rendered-frame target.

## Duplicate view — 2026-11-07

- User requested duplicating a view. Affected requirements: PRD 4.3 named workspace profiles and persisted zones, plus 4.4 global shortcut uniqueness. `PRD.md` and the configuration schema were not changed.
- The sidebar now offers Duplicate view for the selected profile, including empty views. It copies the current in-memory zones/applications/terminal programs, order, monitors, bounds and delays; chooses a unique `(copy)` name with a numeric suffix if needed; and opens the copy for independent editing. The duplicate starts without a hotkey to prevent conflicts. It is appended so existing registered view indices keep their meaning. The layout is marked unsaved; Save layouts persists it through the existing path. Stale canvas gestures/application picker state are cleared when selecting the duplicate; the snap preference remains.
- Two regression tests cover complete zone metadata preservation, independent edits/removals, unique names for repeated copies, missing/empty views, original shortcut preservation and JSON roundtrip/validation. Checks passed: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (43 passed, seven opt-in integrations ignored), and `cargo build --release --locked`. Earlier desktop acceptance limits remain open; no compositor/launcher code changed.
- Visually inspected the final native GNOME window: Duplicate view is visible below New view. The updated release is running on the user's saved profile. Existing edits were saved through the GUI before normal close, with a private prior-file backup at `~/.config/herdctrl/layouts.before-duplicate-view-20261107-104644.json`. No demonstration copy was added to the user's profile. `git diff --check` passed.
- PRD 6 measured for this build: binary 4,868,184 bytes; five warm visible-window samples after one excluded warmup 77.54, 89.67, 78.91, 90.39 and 93.04 ms (median 89.67 ms); RSS after one second 77,768, 77,796, 77,792, 77,804 and 77,860 KiB. Report: `target/gnome-startup-measurements.json`. Size meets the target; RAM still exceeds 30 MB, and visible-window timing does not verify first-rendered-frame timing.

## RSS investigation — 2026-11-07

> Superseded on 2026-11-10: the Vulkan renderer below meets the 30 MB target on this machine. The analysis here is the basis for it.

**Result:** PRD 6 (active RSS < 30 MB) is **not met**. The unchanged build measures a median of 80,356 KiB (about 78.5 MiB) across nine starts. No code reduction was kept, because every candidate was either a no-op or gained less than the 1 MB threshold. PRD.md was not changed.

**Method.** `target/release/herdctrl` was built with `cargo build --release --locked` (4,868,312 bytes). `scripts/measure-rss.sh [runs] [binary]` starts the binary with a throwaway `XDG_CONFIG_HOME`, runs one excluded warm-up, and then samples `VmRSS`, `RssAnon`, `RssFile` and `RssShmem` from `/proc/<pid>/status` one second after an X11 window named `HerdCtrl` appears (`xwininfo -root -tree`, polling up to 5 s). Only the PID it started is signalled. The breakdown came from `/proc/<pid>/smaps` grouped by mapping, with one instance running. Environment: GNOME 50 Wayland session, app via XWayland, Intel Meteor Lake GPU (i915 kernel driver, Mesa 26.0.8 `iris` Gallium driver), 15 GB RAM, no Xvfb.

**Noise.** The same binary drifted between about 77.5 and 80.6 MB across the session. The cause was a 3.6 MB shmem mapping that appeared in some sessions and not others, which also depended on the run location. Each candidate was therefore compared with the baseline interleaved in one session. Differences below roughly 1 MB are not meaningful.

**Baseline (unchanged code).**

| Measurement | VmRSS KiB | RssAnon | RssFile | RssShmem |
| --- | --- | --- | --- | --- |
| 9 runs, median (final) | 80,356 | 15,824 | 64,528 | 4 |
| 5 runs, median (earlier session) | 77,520 | 15,812 | 61,692 | 4 |

**Breakdown** (`smaps`, one instance, RSS in KiB; anon = private anonymous part of that mapping):

| Mapping | RSS | Anon | Notes |
| --- | --- | --- | --- |
| `libLLVM.so.21.1` | 40,828 | 2,192 | Pulled in as `DT_NEEDED` of `libgallium`; verified with `ldd` |
| `libgallium-26.0.8` (Mesa Gallium, incl. iris) | 10,480 | 996 | Loaded by `libGLX_mesa` for the GL context |
| `[heap]` | 9,420 | 9,420 | Mesa driver state plus eframe/egui/app allocations |
| `herdctrl` binary | 3,904 | 92 | Text pages plus embedded fonts actually touched |
| `[anon]` (other mmaps, thread stacks) | 2,356 | 2,356 | |
| `libc.so.6` / `libstdc++` | 1,872 / 1,420 | 24 / 72 | |
| `libX11`, `libGLdispatch`, `libxkbcommon` and about 40 smaller libraries | about 6,500 total | | Each under 1 MB |

LLVM alone accounts for about 53 % of the RSS. A bare process that only `dlopen`s `libLLVM.so.21.1` goes from 11.2 MB to 57.7 MB RSS, and then loading `libgallium` adds about 4 MB more (`python3 -I` with `ctypes`, diagnostic only). The app's own code and data are a small share. Which library code touches those pages was not traced further.

**Experiments** (each measured against the baseline in the same session; no change was kept unless it gained more than 1 MB without functional loss):

| Experiment | Median VmRSS KiB | Versus baseline | Kept |
| --- | --- | --- | --- |
| `multisampling: 0`, `depth_buffer: 0`, `stencil_buffer: 0` | not measured separately | Already the eframe defaults (`epi.rs`), so the binary is unchanged | No (no-op) |
| `hardware_acceleration: Required` | 80,628 / 80,608 | Baseline 80,236 / 80,132 in two series, so no gain | No (would also refuse to start without hardware GL) |
| `vsync: false` | 80,672 | Baseline 80,216 | No |
| `dithering: false` | 80,548 | Baseline 80,332 | No |
| All default fonts removed (upper bound, diagnostic only; UI glyphs would be lost) | 79,412 | Baseline 80,272, about 0.9 MB less | No, below threshold. Dropping only the emoji fonts would save less. The UI uses `·`, `×`, `—` and `…`, which Ubuntu-Light and Hack cover. |
| `MALLOC_ARENA_MAX=2` (environment only) | 80,172 (one run) | No measurable effect | No; no allocator dependency added |
| `LIBGL_ALWAYS_SOFTWARE=1` (diagnostic) | 112,600 (one run, `smaps_rollup`) | Worse, because llvmpipe also loads LLVM | No, not shipped |
| Renderer `wgpu` (eframe `wgpu` feature, default backends) | 88,864 | Worse. The GL backend and every installed Vulkan ICD load, including the LLVM-linked lavapipe. Binary 7,459,328 bytes. | No |
| `wgpu` with `WGPU_BACKEND=vulkan` and `VK_LOADER_DRIVERS_DISABLE=*lvp*` (diagnostic) | 75,092 | Only about 5 MB less, because other LLVM-linked ICDs still load | No |
| `wgpu` with `WGPU_BACKEND=vulkan` and `VK_ICD_FILENAMES` set to the Intel ICD only (diagnostic) | 26,128 | About 54 MB less. Alive and window `1100x740` found. Rendered pixels not verified. | No |

**Floor and reasons.** With eframe's `glow` renderer on this Mesa stack, the process cannot go below about 77 to 80 MB. The main cost is the `libLLVM` load that `libgallium` requires, and nothing in the app's code or in the eframe options removes it. The only configuration that reached 30 MB or less was a diagnostic one, with wgpu on Vulkan and the Intel ICD forced through environment variables. It is not shippable as it stands: the selection is hardcoded to one vendor, other Vulkan ICDs load LLVM too, the wgpu build is larger, and the GPU/GNOME acceptance would have to be repeated. Making it a real option needs a product decision about the renderer (Cargo features, GPU support matrix, fallback behaviour), so it was not implemented on this branch. PRD 6 remains unmet, and PRD.md was not changed.

**Limits.** The metric is RSS one second after the window appears, not peak memory. The `wgpu` figures are diagnostic, and no pixel output was verified for them. Driver mappings depend on the host's Mesa and GPU, so the numbers apply to this machine only. The single-session noise is about 3 MB.

**Checks.** `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (43 passed, seven opt-in integration tests ignored), `cargo build --release --locked` and `bash -n scripts/measure-rss.sh` passed. Binary size is 4,868,312 bytes. The only committed change is the new `scripts/measure-rss.sh` and this section.

## Review fixes — 2026-11-07

Changes after the review of the GNOME/app-picker baseline (`f925206`):

- PRD 4.5: Two zones using the same application can no longer swap windows. A new window is assigned to a zone first from its own process tree; a match by application identity alone is rejected when the window descends from another zone's launch, and terminal sessions with a program must carry their own program marker. Zones of the same application launch sequentially. Per the user's decision, an existing window is moved; each additional zone opens another window, using the desktop entry's new-window action when the app is already running. Unit tests: `pick_*`, `process_ancestry_follows_parent_chain`, `only_plain_same_app_launches_share_a_lock_key`, `new_window_action_skips_private_actions`.
- PRD 4.5: The default terminal for **Run in terminal** falls back through common terminals; terminals without desktop exec-argument keys get known arguments. Tests: `known_terminals_get_program_arguments`, `terminal_without_desktop_keys_gets_known_arguments`, `default_terminal_prefers_xdg_then_known_usable_terminals`.
- PRD 4.3/4.4: View deletion asks for confirmation and immediately re-registers the remaining views' hotkeys with their new indices; open app pickers and canvas drags for deleted items are cancelled. Test: `selects_previous_view_after_removal`.
- PRD 4.4: The hotkey is entered with modifier toggles plus a recorded key instead of free text (egui does not report Super as a modifier on Linux). Every recordable key is tested to parse as a global hotkey and to convert to a GNOME accelerator. Unrepresentable stored strings stay visible with a Clear button.
- Structure: the zone property editor moved to `src/ui/zone_editor.rs` without behaviour change.
- Checks: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (56 passed, seven opt-in integration tests ignored) and `cargo build --release --locked` passed.
- Final independent review (Fable) findings fixed: all launches of the same selected application are serialized, including terminal zones with a program, and windows of shared terminal server processes are matched by launch order (`script_matches_marker_or_shared_process`, `every_selected_app_gets_a_lock_key`); a running app without a new-window action now reports that no second window opened instead of a generic timeout; hotkeys without a modifier are rejected on save, skipped on X11 registration and refused by the GNOME accelerator conversion (`has_modifier_requires_a_parsed_modifier`); the recorder stops when a text field takes focus and flags unsupported keys (`press_outcome_cancels_captures_or_flags_unsupported_keys`). Checks: fmt, clippy with warnings denied, 59 tests passed (seven opt-in integration tests ignored), release build.
- Known limits: An application zone and a custom command for the same program in one view can receive each other's windows. Serializing same-app zones adds up to launch delay + 5 s per zone. `scripts/measure-rss.sh` waits for any window named HerdCtrl, so another open HerdCtrl instance makes it sample too early.
- Not verified on a real desktop: two zones of the same single-instance app (e.g. two Zen or Nautilus windows), two terminals with different programs in one view, the hotkey recorder and the delete dialog, GNOME Console/GNOME Terminal zones with different programs, and an already-running app without a new-window action. These need a live GNOME 50 / X11 check.

## Tray process — 2026-11-09

User-requested scope extension (PRD 4.4 "Tray Process", removed from section 7 Future Scope): a background process that only listens for hotkeys and sits in the tray.

- `herdctrl --tray` runs without eframe/egui. It owns the global hotkeys (GNOME bridge or X11 `global-hotkey`), polls `layouts.json` metadata once per second and reloads on change, and launches views through the existing launch engine. The tray icon is a StatusNotifierItem via `ksni` 0.3.7 (async-io executor, no tokio). Errors are sent as desktop notifications over D-Bus.
- The editor no longer registers hotkeys. It starts the tray on launch and after each save if none is running. Per-layouts-file locks in `$XDG_RUNTIME_DIR` keep one tray and one editor. This removes the earlier limit where deleting a view re-registered unsaved hotkeys.
- GNOME bridge calls now use one in-process `zbus` session connection (1 s method timeout) instead of starting `gdbus` per call. Hotkey polling every 150 ms therefore no longer spawns processes. The worker releases its grabs on shutdown, so a restarted tray can bind at once.
- `scripts/measure-rss.sh` and `scripts/check-x11.py` also stop the tray child that the editor starts for their throwaway configuration.

Measured on GNOME 50 Wayland (this machine), release build 6,573,512 bytes (was 4,900,320; ksni/zbus add about 1.7 MB, still under 15 MB):

| Tray state | VmRSS | RssAnon | Threads | CPU |
| --- | --- | --- | --- | --- |
| No hotkeys configured, 5 s after start | 8,584 KiB | 1,820 KiB | 7 | – |
| One hotkey bound (isolated test config), 60 s after start | 8,624 KiB | 1,832 KiB | 7 | 80 ms over 30 s (≈0.27 % of one core) |

Live checks passed: the tray registered with the StatusNotifierWatcher (Ubuntu AppIndicator extension); the menu showed `Test__View   Super+Shift+F12` (underscore escaped), Edit layouts…, Start at login (unchecked) and Quit; the GNOME shortcut binding was accepted without errors; Quit through the D-Bus menu exited within 1.5 s; a second `--tray` start exited with "already running".

Checks: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (62 passed, seven opt-in integration tests ignored), `cargo build --release --locked`, `bash -n scripts/measure-rss.sh`.

Not verified yet: a physical hotkey press triggering a view through the tray, Edit layouts… / left click opening the editor, Start at login across a real re-login, the notification display, and the X11 session path. Without the AppIndicator extension GNOME shows no icon; hotkeys still work, but the tray can then only be quit by ending the process. The tray's RSS figure does not change the editor's PRD 6 RAM result above.

## Recorder and new-window placement — 2026-11-09

User feedback: clicking modifier toggles was awkward, and two terminal zones did not end up as saved.

- Hotkey recorder: one **Record hotkey…** button records the pressed combination. Ctrl, Alt and Shift come from egui's key event. Super is read from the X server pointer mask (`XQueryPointer`, `Mod4Mask`) through `x11-dl` 2.21, which winit already links, because egui-winit only reports Super on macOS. A press without any modifier keeps recording with a hint. Test: `records_held_modifiers_in_stored_order`. Smoke check on this GNOME 50 XWayland session: the query returns `false` with no key held. A physical Super+key recording is not verified yet. Limit: combinations grabbed by GNOME or by the running tray never reach the editor.
- Terminal placement: the user's Ptyxis has `restore-window-size=true` (saved 118×51 cells). The tray log reported both terminal zones as placed, so the likely cause is the app resizing its window after the first placement. The bridge exposes no window geometry, so this was not confirmed. Newly opened windows are now placed again after 0.25, 0.75 and 1.75 s; reused windows are not. The "positioned" message is sent after the first placement. Same-app launches do not wait for the settle phase. Not yet verified on the real desktop.

Checks: fmt, clippy with warnings denied, 61 tests passed (seven opt-in integration tests ignored), release build.

## Work area — 2026-11-09

User feedback: windows on the main monitor covered the top bar and dock. The GNOME extension now reports each monitor's work area (`Meta.Workspace.get_work_area_for_monitor`) as an optional `work_area`; `Bounds::pixels` lays zones out in it when it lies within the monitor, otherwise in the whole monitor. Older extensions and X11 omit it and keep the previous behaviour. Tests: `zones_fill_the_work_area_and_ignore_an_invalid_one`, `rejects_bridge_errors_and_wrong_schemas`; controller tests (node, 7 passed). The updated extension is installed but needs a re-login before Mutter loads it; real-desktop placement is not verified yet. X11 `_NET_WORKAREA` is not used.

## Self-updated apps — 2026-11-09

User report: the two Zen zones did not open on their monitors. Cause: Zen updated itself while running. The running process's executable became `/opt/zen/zen.moz-backup (deleted)`, so it no longer matched the desktop entry's `/opt/zen/zen`. Both Zen zones then timed out with a terminal hint that does not apply to apps. Fix: if a process's executable was deleted or replaced, it is matched through its `GIO_LAUNCHED_DESKTOP_FILE` launch marker instead. A different live executable is still never matched by that marker. App zones now time out with "No new <App> window appeared within 5 s." Test: `exact_executable_identity_and_reservations_do_not_match_unrelated_apps` (extended). Live check: the view launched from the tray menu with the self-updated Zen reported all five zones placed, Zen zones 1 and 4 as "existing window arranged". Checks: fmt, clippy with warnings denied, 62 tests passed, release build.

## UI overhaul (direction A "Werkbank") — 2026-11-09

User-approved redesign after mockups (three directions; the user chose A). Implemented in egui, no web runtime:

- `src/ui/theme.rs`: dark and light palettes (opaque colours, so blending does not depend on the renderer), Inter Regular/SemiBold and JetBrains Mono embedded from `assets/fonts` (OFL 1.1), shared spacing, and small widgets (primary/ghost buttons, key caps, status pills, hatching, logo). Appearance system/dark/light is stored in `~/.config/herdctrl/ui.json`; "system" reads `org.freedesktop.appearance color-scheme` from the settings portal on a worker at startup. Test `text_colors_keep_readable_contrast` checks text, muted text and button text against WCAG 4.5:1 on every ground in both themes.
- Layout: top bar with session, extension and tray status (click to start a stopped tray); left sidebar with view cards (hotkey, zone/monitor counts), zone list in launch order (vertical, drag to reorder) and Start at login / Snap to edges; centre with view name, inline hotkey recorder, Save (Ctrl+S) and Launch; toolbar; canvas; right properties panel; bottom launch panel with per-zone results, Retry and the log.
- Canvas: monitors show the work area; top bar and dock are hatched, and zones are drawn and edited inside the work area, matching where windows are placed. Zone cards show number, app, `$ program` and a launch badge.
- Launch progress: the launcher now sends structured `Report { zone, name, outcome }` values (the text is unchanged for the tray and log). `ui/launch_run.rs` tracks a state per zone, maps retries of a zone subset back to the view, and ends waiting zones on a view-wide failure. Tests: `tracks_zones_until_every_launched_zone_reported`, `retry_maps_reports_back_to_view_zones`, `view_failure_ends_waiting_zones_only`.
- App picker: apps already used in a view first, terminals tagged, ↑↓/Enter navigation, Custom command… opens the zone's advanced section.
- First start: a checklist (extension, monitors, create view, start at login).
- The editor shows tray status and toggles start at login; the tray now follows an autostart change made in the editor within a second.
- Visual review: opt-in `render_ui_snapshots` (egui_kittest + wgpu, dev-dependency only) rendered 12 PNGs (6 states × 2 themes) on this machine; they were inspected and match the mockup's structure. Snapshot colours come from a wgpu sRGB target and may differ slightly from the glow window.

Checks: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (66 passed, eight opt-in tests ignored), `cargo build --release --locked`. Release binary: 7,796,552 bytes (was 6,573,512; the embedded fonts add about 1.1 MB), still under 15 MB. Editor RSS and startup time were not re-measured after the redesign. Not yet checked in the real window: system theme detection on this desktop, hover states, drag interactions and the picker's keyboard navigation.

## Tray without a tray host — 2026-11-09

Found while restarting the tray with the screen locked: GNOME deactivates extensions on the lock screen, so neither the StatusNotifierWatcher (AppIndicator extension) nor the HerdCtrl bridge was available. The tray then exited at once: the failed icon dropped the menu's channel sender, which the loop treated as Quit. The loop now keeps its own sender, so hotkeys keep running. Hotkey grabs reconnect on their own every 2 s.

A first fix retried the icon every 5 s. It worked: after unlocking, the icon appeared. But after about 210 failed attempts during a lock, the tray's anonymous memory had grown from 1.8 MB to 19 MB. Each failed ksni spawn leaves its connection's executor task behind. The tray now spawns once with ksni's `assume_sni_available(true)`: without a watcher the item waits and registers when one appears. Check on an isolated `dbus-run-session` bus without a watcher: the tray stayed up with no error, at a steady 7,288 KiB VmRSS / 924 KiB RssAnon over 60 s. On the desktop the icon registered at once (1,836 KiB RssAnon). Not yet verified with the new build: the icon reappearing after a real screen lock. Known limit: ending the tray with a signal instead of Quit leaves its GNOME shortcuts owned for up to 15 s; until then a new tray reports "Another HerdCtrl instance owns the global shortcuts" and then reconnects.

## Measurements after the redesign — 2026-11-09

> Editor RAM superseded on 2026-11-10, see *Vulkan renderer*.

`scripts/measure-rss.sh` now waits for a HerdCtrl window owned by the started PID (`_NET_WM_PID`), so an open editor no longer makes it sample early. It also reports the time from start until that window is mapped (polling about every 10 ms plus the `xwininfo` call). Five measured starts after one excluded warm-up, release build 7,796,552 bytes, GNOME 50 Wayland, first-start screen with a throwaway configuration:

| Run | VmRSS KiB | RssAnon KiB | Visible after |
| --- | --- | --- | --- |
| 1 | 75,724 | 16,476 | 75 ms |
| 2 | 75,592 | 16,500 | 69 ms |
| 3 | 75,656 | 16,464 | 66 ms |
| 4 | 75,640 | 16,492 | 73 ms |
| 5 | 75,660 | 16,472 | 67 ms |
| Median | 75,656 | 16,476 | 69 ms |

PRD 6: binary size and warm visible-window time (under 100 ms) are met; the visible window is not the first rendered frame. Editor RAM remains above 30 MB (Mesa/LLVM mappings, see the RSS investigation), slightly below the 77–80 MB measured before the redesign. The tray, which stays resident, uses about 8.7 MB VmRSS / 1.8 MB RssAnon.

## Interaction tests — 2026-11-09

`src/ui/dashboard/interactions.rs` drives the real editor through `egui_kittest` (no GPU) with sample views, monitors and apps: **+** adds a view, selects it and starts drawing; Ctrl+S writes the layouts to a temporary file and clears the unsaved state; **…** → **Delete view…** → **Delete view** removes the view only after confirming; in the app picker ↑ and Enter choose the second app. Saving in tests does not start a tray. Checks: fmt, clippy with warnings denied, 70 tests passed (eight opt-in tests ignored), release build 7,796,680 bytes, `git diff --check`. Hover appearance and real pointer dragging in the window are still checked only by hand.

## X11 CI test — 2026-11-09

The CI X11 step (Xvfb + Openbox) reported an xterm 40 px below its target (`target [192, 162, 768, 540], observed [194, 202, 766, 537]`). It is not a regression: this test and the whole X11 CI step came with commit f925206 and had never run in CI, because nothing was pushed between that commit and this session. (A rerun of the last green workflow passed only because that commit did not have this step.) Two fixes based on a wrong hypothesis (re-applied placements drifting) changed nothing and were taken back; the GNOME-only settle restriction is reverted too.

The observed offset matches `wmctrl -lG` adding Openbox's title bar to y a second time (x is off by only the 2 px border). The test now reads client geometry with `xwininfo` (CI installs `x11-utils`), within the existing 32 px tolerance for frame decoration and character increments. CI run 42678849161 passed: the client sat at `[193, 182, 766, 537]` for target `[192, 162, 768, 540]`, i.e. one 20 px title bar below the frame origin. All three X11 tests passed, as did `scripts/check-x11.py`, including the global hotkey with another window focused, now handled by the tray. Its visible-window times on the CI runner (software rendering) were 124.65, 124.02 and 173.41 ms; these are not desktop measurements.

## Documentation and gallery — 2026-11-10

New: `docs/manual.md` (English) and `docs/handbuch.md` (German) with the same content, `docs/design-system.md`, `docs/images/README.md`, `CHANGELOG.md`/`CHANGELOG.en.md` (unreleased 0.1.0), `CLAUDE.md`, the skills `run-app` and `feature-pipeline`, and the agents `konzept`, `pruefer` and `umsetzer`. The README is now a short English overview with a gallery. The detailed text from the old README moved to the manuals.

The seven gallery images in `docs/images` come from the opt-in test `render_docs_screenshots` (egui_kittest, wgpu, fixed sample data). Each image was reviewed. The sample dashboard now fixes the autostart state, because it previously showed this machine's real autostart entry. UI labels quoted in the manuals were checked against the code; one wrong label ("Extension not connected", really **Displays unavailable**) was corrected before committing. Palette contrast was computed: text 13:1 to 17.6:1, muted 5.7:1 to 7.3:1, `accent_on` on `accent` 7.0:1 dark and 4.9:1 light. All relative links and anchors in the docs resolve. Checks: fmt, clippy with warnings denied, 70 tests passed (nine opt-in tests ignored), release build.

Not covered by images: tray menu, notifications and monitor identification labels, which are drawn outside the editor.

## Signed release workflow — 2026-11-15

Method: dry run of `.github/workflows/release.yml` on PR #4 (run 43707190870, `ubuntu-24.04`, pull_request event).

- Packaged `herdctrl-4-merge-linux-x86_64.tar.gz` and the extension ZIP, wrote `SHA256SUMS`.
- `cosign sign-blob` keyless with the workflow's GitHub OIDC identity: Rekor transparency log entry 3900819173.
- `cosign verify-blob` against the exact workflow identity (`…/release.yml@refs/pull/4/merge`) and issuer `https://token.actions.githubusercontent.com`: `Verified OK`; `sha256sum --check`: both files OK.
- Not exercised yet: the tag path (version check, build attestation, draft release). Attestations need the repository to be public; it runs on the first `v*` tag the maintainer pushes.

## Installation and updates — 2026-11-15

Method and results, branch `feature/install-update`:

- `cargo test --locked`: 98 passed, 9 ignored. `python3 -B scripts/installer.test.py`: 52 tests OK, offline (stubbed `curl`, `sudo`, `apt-get`, `dpkg-query`, `gnome-extensions`, `setsid`). `shellcheck` runs in CI only (not installed locally).
- Release binary: 9,276,392 bytes (before: 9,219,304; +57 KB for the CLI, signals and the release check). Target < 15 MB met.
- Tray, isolated `XDG_CONFIG_HOME`, `HERDCTRL_NO_UPDATE_CHECK=1`, 3 starts, `VmRSS` after 3 s: 8.39 / 8.30 / 8.32 MB (before: 8.7 MB).
- `SIGTERM` to the tray: exit code 0 after 36–119 ms in all 3 runs (shutdown path with hotkey release instead of an immediate kill).
- `herdctrl --version` prints `herdctrl 0.1.0`; an unknown option prints the usage and exits with 2 instead of opening the editor.
- UI snapshots `update-dark.png` and `update-light.png` checked by eye; `edit-dark.png` unchanged.

Not yet verified (manual acceptance): a fresh install in a clean Ubuntu 24.04 VM; the update from 0.1.0 to 0.2.0 on the real desktop (tray restart, hotkeys afterwards, autostart rewrite, extension); the update from 0.2.0 to 0.3.0 without the wait; notification, menu item and **Update now** from the tray and the editor against a real release. The installer only works for releases from 0.2.0 on, so these checks need the next release.

## Windows port — 2026-12-08

Method and results, branch `feature/windows-port`, Windows 11 Enterprise 10.0.26100, Rust stable 1.100.1 MSVC, three monitors (DISPLAY3 2560×1440 at 0,0; DISPLAY2 2560×1440 at 2560,0; DISPLAY1 1920×1080 at 5120,0; scale 100 %, taskbar 48 px). Linux code was only compiled here (`cargo clippy --target x86_64-unknown-linux-gnu`); Linux tests run in CI.

- `cargo test --locked` on Windows: 130 passed, 9 ignored. Opt-in `cargo test --locked windows_ -- --ignored --test-threads=1` with `HERDCTRL_REGISTRY_ROOT` on a test key: 6 passed. They use an own `CreateWindowExW` test window and an own child process: listed with its PID; zones (300,250,640,360) and (120,90,801,455) hit by the DWM frame exactly; changed PID and closed window refused without moving; a maximized window is restored without changing the foreground window; the real Start menu is read (124 applications, read only).
- `scripts/installer.test.ps1`: 168 checks passed (temporary `LOCALAPPDATA`/`APPDATA`, registry under `HKCU\Software\HerdCtrlTest\<id>`; the real user PATH, Run key, Start menu and `%LOCALAPPDATA%\Programs` compared before and after: unchanged).
- Release binary: 7,788,032 bytes. Target < 15 MB met.
- `scripts/check-windows.ps1 -Runs 3` (isolated `XDG_CONFIG_HOME`, test registry key, update check off, own WinForms test window, `Control+Alt+Shift+F10` sent with `keybd_event` while another own window had focus):
  - Global hotkey with another application focused: passed. Test window placed exactly in the zone (0,0,1280,696 on DISPLAY3).
  - Editor visible window: 87.86 / 75.98 / 64.94 ms (median 75.98 ms) with wgpu (DX12); 91.87 / 92.82 / 88.81 ms with `HERDCTRL_RENDERER=glow`. Visibility is not the first rendered frame.
  - Editor working set one second after the window appears: 265,656–265,748 KiB with wgpu (DX12); 103,384–103,452 KiB with Glow. Target < 30 MB **not met** on Windows (Linux also fails, see 2026-11-07). The working set includes the GPU driver DLLs; no reduction was attempted.
  - Tray working set: 15,080 KiB. Stop through the named event: process exit after 72–76 ms.
- Terminal probe (`-TerminalProbe`, R13): Windows Terminal is the default console host on this machine. Windows for `wt.exe -w new …` **and** for `cmd.exe /C …` open in the already running `WindowsTerminal.exe` (not a descendant of the launcher), so they cannot be matched by PID and were not placed; `wt.exe` also split the command at `;`. A `conhost.exe` started without standard handles (ShellExecute) creates a `ConsoleWindowClass` window owned by its descendant `cmd.exe`. Started from Rust with inherited or null standard handles, `conhost.exe` instead runs in pass-through mode or exits immediately (measured with a scratch program); the default-terminal acceptance of the probe therefore failed before the fix wave.
- After the fix wave (terminals through `CreateProcessW` without `STARTF_USESTDHANDLES`, PID ancestry checked against process creation times): `check-windows.ps1 -Runs 3 -TerminalProbe` exits 0. The default terminal (`conhost.exe`) opens a `ConsoleWindowClass` window owned by `cmd.exe`, a descendant of the tray, placed in the zone, for the plain script and the one with `;`. An explicitly chosen `wt.exe` still opens in the running `WindowsTerminal.exe` and is not placed (documented limit). Opt-in `windows_` tests: 7 passed, including the console-host test. `cargo test --locked`: 136 passed, 10 ignored. Release binary: 7,808,512 bytes.
- Startup comparison, same desktop, interleaved, 5 runs each: build before the fix wave (c0b952d) median 105.11 / 112.52 ms, current build 92.78 / 91.59 ms; single samples range 63.77–145.96 ms. No regression from the fix wave; on this machine the < 100 ms target is not met reliably (visibility, not first frame). Working set unchanged at 265–270 MiB (wgpu).
- UI snapshots (`render_ui_snapshots`, DX12) render all 14 images; checked by eye.

Not yet verified: `herdctrl --version` in an interactive `cmd.exe`/PowerShell (AttachConsole); mixed-DPI placement and moving between monitors with different scale; tray icon appearance, menu and balloon on the real taskbar; Explorer restart; autostart from the real Run key at login; elevated windows and hung windows; `irm … | iex` against a real release; WARP adapter on the CI runner.

## Command Center interface (design-v1) — 2026-12-09

Branch `feature/design-v1`, Windows 11 Enterprise 10.0.26100, Rust stable 1.100.1 MSVC, same three-monitor desktop as on 2026-12-08. Linux code was compiled with `cargo clippy --all-targets --target x86_64-unknown-linux-gnu`; Linux tests run in CI.

- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (Windows and Linux target) clean; `cargo test --locked`: 307 passed, 10 ignored. New tests cover the icon set against `assets/icons` (48 SVGs), glyph coverage of the Plex fonts, soft colours and the placing pulse blended like CSS in both themes, text contrast with `status_text`, window regions down to 960 × 600, the palette filter and keyboard, the Esc order, shortcuts blocked under dialogs, abort (no process ended, nothing moved after an abort, late reports of an old run ignored), keyboard nudging and corner resizing on the map, and the scrolled launch sequence.
- Release binary (`cargo build --release --locked`, Windows): 7,840,256 bytes (2026-12-08: 7,808,512). Fonts: IBM Plex 1,009,244 bytes replace Inter and JetBrains Mono (1,105,284 bytes); the icon set adds no crate. `Cargo.lock` unchanged.
- Startup and memory, measured with a scratch PowerShell script: the release editor started with an empty `XDG_CONFIG_HOME`, a test registry root and `HERDCTRL_NO_UPDATE_CHECK=1`; time from `Process.Start` until the main window is visible (not the first rendered frame), working set one second later; the script ended only its own process.
  - wgpu (DX12), 5 runs: first run 9,741 ms (first start of the new executable, Defender scan), then 80.06 / 62.57 / 48.96 / 49.88 ms; working set 266,192–269,572 KiB.
  - Glow, 3 runs: 73.82 / 83.22 / 50.79 ms; working set 99,240–103,492 KiB.
  - Unchanged from 2026-12-08: the < 100 ms start is met on warm starts here; the < 30 MB memory target is not met (GPU driver DLLs in the working set).
- UI snapshots (`render_ui_snapshots`, DX12): 32 images (edit, launching, failed, aborted, picker, recording, first-run, update, empty workspace, palette open, log open, displays, settings, overlay at 960 × 600, icon sheet, focused zone; dark and light) and the gallery (`render_docs_screenshots`, 7 images) checked by eye after the fix wave. The gallery in `docs/images` is not replaced: it is rendered on Linux (run-app rule), so it still shows the old interface until it is re-rendered there. Found and fixed by looking: soft fills drawn about 42 % strong (premultiplied in linear space), inspector fields and map captions running over their panels at 960 px, the map painting over the launch sequence, and the `Ctrl S` chip stretched to the header height.

Not yet verified: the editor on Linux (X11 and GNOME/Wayland) by eye, the light theme on a real desktop, reduced motion read from the GNOME settings portal and from Windows client-area animations on a real desktop, keyboard and screen-reader use on a real desktop, and the GNOME extension text "Workspace n" (takes effect after reinstalling the extension and logging in again).

## Store apps on Windows — 2026-12-09

Branch `feature/windows-store-apps`, Windows 11 Enterprise 10.0.26100 (German interface), Rust stable 1.100.1 MSVC. Linux code was compiled with `cargo clippy --all-targets --target x86_64-unknown-linux-gnu`; Linux tests run in CI.

- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (Windows and Linux target) clean; `cargo test --locked`: 321 passed, 11 ignored. No test starts a program or activates an app; `activate` rejects anything that is not an AUMID before any COM call.
- Apps folder enumeration, read only (`cargo test --release --locked windows_real_apps_folder_lists_packaged_apps -- --ignored --nocapture`, three runs in one process): 24 packaged apps in 459 / 532 / 413 ms (debug profile: 1,772 / 1,279 / 1,705 ms). Because this is above 300 ms, the launcher reads the Apps folder only when a zone holds a packaged app (`is_packaged_id`); the editor reads it on the discovery worker.
- Release binary (`cargo build --release --locked`, Windows): 7,853,056 bytes (design-v1: 7,840,256).
- `Cargo.lock` unchanged; two `windows` crate features added (`Win32_UI_Shell_PropertiesSystem`, `Win32_Storage_Packaging_Appx`).

Not yet verified: starting and placing a Store app on a real desktop. `scripts/check-windows.ps1 -StoreProbe -ConfirmRealWindows` (isolated configuration; opens Notepad and Calculator) covers Notepad closed, Notepad already open, and Calculator (window drawn by `ApplicationFrameHost`) as a measurement. It opens real windows and runs only when the user starts it.

## Application icons — 2026-12-11

Branch `feature/app-icons`, Windows 11 Enterprise 10.0.26100 (German interface), Rust stable 1.100.1 MSVC. Linux code was compiled with `cargo clippy --all-targets --target x86_64-unknown-linux-gnu`; Linux tests run in CI.

- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (Windows and Linux target) clean; `cargo test --locked`: 335 passed, 12 ignored. No test starts a program; only the `#[ignore]` tests read real icons.
- Icon count and time (`cargo test --release --locked real_shell_icons_are_readable -- --ignored --nocapture`, two processes with two runs each, read only): 147 of 147 applications with an icon, 2,718 / 1,830 ms and 2,458 / 1,724 ms (first run of a process, then the second). All 147 apps in the list have a shell icon. The earlier probe in the validation (231 icons, 8.8 s cold, 4.0 s warm) read both Start menu roots without the de-duplication of `discover`, so the counts differ; the times are for the real code. The icons arrive on the discovery worker after the list; the window and the list do not wait for them.
- GDI objects: no leak per call (probe in the validation: 0 → 41 after the first run, then constant over 231 calls); the test `shell_icons_release_their_bitmaps` keeps `GR_GDIOBJECTS` equal over repeated calls.
- Working set, before and after, measured with a scratch PowerShell script: release editor started with an empty `XDG_CONFIG_HOME`, `HERDCTRL_REGISTRY_ROOT=Software\HerdCtrlTest\measure` and `HERDCTRL_NO_UPDATE_CHECK=1`, no interaction, working set 15 s after the main window was visible (icon run finished), 3 runs after one discarded warm-up run (first start of each new executable); the script ended only its own process. "Before" is the release build of `2f311fd` from a temporary `git worktree`, "after" the branch build (wgpu / DX12).
  - Before: 268,192 / 269,936 / 270,488 KiB (warm-up 273,104). Window visible after 142 / 184 / 88 ms.
  - After: 290,500 / 290,432 / 289,920 KiB (warm-up 291,456). Window visible after 80 / 77 / 64 ms. The warm-up run took 6,370 ms to show the window (first start of the new executable, probably a virus scan).
  - Difference: about +20 MiB (+7.6 %): 147 textures of 48 × 48 px are only about 1.3 MiB, the rest is the shell's icon code and caches loaded into the process. The start times differ by less than the run-to-run spread; no icon work runs before the window. The < 30 MB target was already missed (103–270 MiB on Windows) and still is.
- Release binary (`cargo build --release --locked`, Windows): 7,879,680 bytes (`2f311fd`: 7,853,056). `Cargo.lock` unchanged; no crate or feature added.
- Linux icon coverage: not measured (no Linux desktop here). Run on a Linux desktop: `cargo test --locked linux_real_icons_are_readable -- --ignored --nocapture`.
- Risk: `GetImage` loads the shell's icon code into the editor process and can take long for a `.lnk` whose target is on an unreachable network drive. Both affect only the worker; no program is started.

Not yet verified: the icons on a real Linux desktop, and by eye on a real Windows desktop beyond the rendered snapshots.

## Windows Terminal delegation hint — 2026-12-15

Branch `feature/terminal-delegation-hint`, Windows 11 Enterprise build 26100. Cause verified before the change (read only): the user's zone used Windows PowerShell with `herdr`; `HKCU\Console\%%Startup` does not exist, so Windows 11 hands new console windows to Windows Terminal, the window belongs to `WindowsTerminal.exe`, and the zone failed after 5 s.

- Build detection: `RtlGetVersion` (ntdll, `raw-dylib`) returns 26100; `GetVersionExW` returns 6.2.9200 without a compatibility manifest and is not used. No crate or `windows` feature added; `Cargo.lock` unchanged.
- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` on Windows and for `x86_64-unknown-linux-gnu`: clean. `cargo test --locked`: 346 passed, 12 ignored (335 before).
- `render_ui_snapshots`: `edit-*` and `picker-*` byte-identical to the state before the UI change; new `delegation-inspector-*` and `delegation-picker-*` checked by eye in both themes (hint wraps inside the inspector card, picker note with warning icon, name not covered). Gallery unchanged.
- Release binary (`cargo build --release --locked`, Windows): 7,886,336 bytes (7,879,680 before).
- No test starts `conhost.exe`, a shell or Windows Terminal, and none reads the machine's delegation setting.
- Not measured: a Console Host zone without a program in terminal (conhost starts its built-in `cmd.exe`; opening a real window needs the user's approval). The `wt.exe` variant of `check-windows.ps1 -TerminalProbe` is now refused before it starts; it was a measurement, not an acceptance.
