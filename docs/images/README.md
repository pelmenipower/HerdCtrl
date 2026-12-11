# Screenshot gallery

The images in this folder are rendered from the real editor code (`Dashboard::ui`) with `egui_kittest` and a wgpu adapter. The test sets fixed sample data: four displays (one with a reserved taskbar area), two workspaces, six applications and a fixed autostart state. No live desktop is captured, so the images contain no personal windows, paths or layouts.

Each image shows the 1280 × 800 editor at 2× scale, so the files are 2560 × 1600 pixels and stay sharp on high-density screens.

Last generated on 2026-12-11 on Windows 11 (DX12) from branch `feature/readme-gallery`. The Displays page and the first-start card show the session of the system that renders them, so these images say *Windows desktop*.

| File | State | Theme |
|---|---|---|
| `screenshot-editor.png` | Editing a workspace in the Command Center, Ptyxis zone with `herdr` selected | Dark |
| `screenshot-editor-light.png` | Same | Light |
| `screenshot-launching.png` | Launch in progress: zones placed, placing and waiting, **ABORT · n / m** in the header | Dark |
| `screenshot-launch-failed.png` | Launch finished with one failed zone and **Retry 1 failed** in the footer | Light |
| `screenshot-app-picker.png` | Application picker over the map | Dark |
| `screenshot-command-palette.png` | Command palette (Ctrl K) with every action and its shortcut | Dark |
| `screenshot-displays.png` | Displays page with resolution, scale, work area and position | Dark |
| `screenshot-hotkey.png` | Recording a hotkey with unsaved changes | Dark |
| `screenshot-first-run.png` | First start without workspaces | Light |

## Reproduce

Requires a working GPU adapter: Vulkan or OpenGL on Linux (Mesa is enough), DX12 on Windows (WARP is enough). No display server is needed.

```sh
cargo test --locked render_docs_screenshots -- --ignored
```

The test overwrites the files listed above. Open every image before committing it: the test only renders and does not compare against stored images. The states are defined in `src/ui/dashboard/snapshots.rs`. To add an image, add a line to `render_docs_screenshots` there and reference the file from the README and both manuals.

`cargo test --locked render_ui_snapshots -- --ignored` renders every state in both themes at 1× to `target/ui-snapshots/` for reviews. Those files are not committed.

## Not covered

The tray menu, desktop notifications and display identification labels are drawn by the desktop or by separate windows, not by the editor, so this test cannot render them.
