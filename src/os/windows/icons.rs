//! Shell icons of Start menu shortcuts and packaged apps.
use super::wide;
use crate::core::icons::{AppIcon, MAX_SIDE};
use std::mem::size_of;
use windows::{
    core::{Interface, Owned, PCWSTR},
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::{
            CreateCompatibleDC, DeleteDC, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
            BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        },
        UI::Shell::{
            IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
            SIIGBF_ICONONLY,
        },
    },
};

/// The icon Windows shows for `parsing_name` (a `.lnk` path or `shell:AppsFolder\<AUMID>`),
/// asked for at `size` × `size` px, as straight RGBA. `None` when the shell has none.
/// Blocking; needs COM on this thread (`ComGuard`): worker threads only.
pub fn shell_icon(parsing_name: &str, size: u32) -> Option<AppIcon> {
    let name = wide(parsing_name);
    let side = i32::try_from(size).ok()?;
    // SAFETY: COM is initialised by the caller's `ComGuard`; `name` is NUL-terminated and
    // outlives the call.
    let item: IShellItem =
        unsafe { SHCreateItemFromParsingName(PCWSTR(name.as_ptr()), None).ok()? };
    let factory: IShellItemImageFactory = item.cast().ok()?;
    // SAFETY: plain call on a live interface.
    let handle = unsafe {
        factory
            .GetImage(
                SIZE { cx: side, cy: side },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .ok()?
    };
    // SAFETY: `GetImage` hands us ownership of the bitmap; `Owned` deletes it on every return.
    let bitmap = unsafe { Owned::new(handle) };

    let mut info = BITMAP::default();
    // SAFETY: `info` is a BITMAP and the size passed matches it.
    let got = unsafe {
        GetObjectW(
            *bitmap,
            size_of::<BITMAP>() as i32,
            Some(&mut info as *mut BITMAP as *mut _),
        )
    };
    if got == 0 {
        return None;
    }
    let (w, h) = (info.bmWidth.unsigned_abs(), info.bmHeight.unsigned_abs());
    let sides = 1..=MAX_SIDE;
    if !sides.contains(&w) || !sides.contains(&h) {
        return None;
    }
    let (w, h) = (w as i32, h as i32);

    let mut header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buffer = vec![0u8; w as usize * h as usize * 4];
    // SAFETY: the DC is private and freed right after; the bitmap is selected into no DC; the
    // buffer holds `w * h` 32-bit pixels, as the header says.
    let lines = unsafe {
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(
            dc,
            *bitmap,
            0,
            h as u32,
            Some(buffer.as_mut_ptr().cast()),
            &mut header,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        lines
    };
    if lines != h {
        return None;
    }
    AppIcon::new(w as u32, h as u32, bgra_to_rgba(&buffer))
}

/// BGRA rows from `GetDIBits` → RGBA. A bitmap whose alpha is 0 everywhere has no alpha
/// channel and becomes opaque.
fn bgra_to_rgba(bgra: &[u8]) -> Vec<u8> {
    let (pixels, _) = bgra.as_chunks::<4>();
    let opaque = pixels.iter().all(|p| p[3] == 0);
    pixels
        .iter()
        .flat_map(|p| [p[2], p[1], p[0], if opaque { 255 } else { p[3] }])
        .collect()
}

/// Serialises the tests that call `shell_icon`: the GDI count test must not race them.
#[cfg(test)]
pub(crate) static SHELL_TEST: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use crate::os::windows::ComGuard;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};

    #[test]
    fn bgra_becomes_rgba() {
        assert_eq!(
            bgra_to_rgba(&[1, 2, 3, 4, 5, 6, 7, 8]),
            [3, 2, 1, 4, 7, 6, 5, 8]
        );
    }

    #[test]
    fn bitmaps_without_alpha_become_opaque() {
        assert_eq!(
            bgra_to_rgba(&[1, 2, 3, 0, 5, 6, 7, 0]),
            [3, 2, 1, 255, 7, 6, 5, 255]
        );
        assert_eq!(
            bgra_to_rgba(&[1, 2, 3, 0, 5, 6, 7, 9]),
            [3, 2, 1, 0, 7, 6, 5, 9]
        );
    }

    #[test]
    fn missing_items_have_no_icon() {
        let _lock = SHELL_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let _com = ComGuard::new();
        assert!(shell_icon(r"C:\herdctrl-nonexistent\x.lnk", 48).is_none());
        assert!(shell_icon(r"shell:AppsFolder\Herdctrl.Missing_0000000000000!App", 48).is_none());
    }

    #[test]
    fn shell_icons_release_their_bitmaps() {
        let _lock = SHELL_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let _com = ComGuard::new();
        let exe = std::env::current_exe().unwrap();
        let exe = exe.to_string_lossy();
        assert!(shell_icon(&exe, 48).is_some());
        // SAFETY: a pseudo handle of the current process is always valid.
        let count = || unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) };
        let before = count();
        for _ in 0..5 {
            assert!(shell_icon(&exe, 48).is_some());
        }
        assert_eq!(count(), before);
    }

    #[test]
    #[ignore = "reads the real Start menu and Apps folder icons"]
    fn real_windows_icons_are_readable() {
        let apps = crate::core::applications::discover();
        for run in 1..=2 {
            let begin = std::time::Instant::now();
            let mut loaded = 0;
            crate::core::icons::load_all(&apps, |batch| {
                loaded += batch.len();
                true
            });
            println!(
                "run {run}: {loaded} of {} applications with an icon in {} ms",
                apps.len(),
                begin.elapsed().as_millis()
            );
        }
    }
}
