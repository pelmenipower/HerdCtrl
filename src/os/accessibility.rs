//! System accessibility settings (reduced motion).

/// Windows: SPI_GETCLIENTAREAANIMATION says whether animations are on; unknown = not reduced.
#[cfg(any(windows, test))]
pub(crate) fn reduced_from_client_area_animation(on: Option<bool>) -> bool {
    on == Some(false)
}

/// GNOME `enable-animations`; unknown = not reduced.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn reduced_from_enable_animations(on: Option<bool>) -> bool {
    on == Some(false)
}

/// Whether the system asks for reduced motion. Blocking on Linux (session D-Bus): call on a
/// worker only. Any error means false.
#[cfg(windows)]
pub fn reduced_motion() -> bool {
    use windows::Win32::Foundation::BOOL;
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut on = BOOL(1);
    // SAFETY: pvParam points to a BOOL as SPI_GETCLIENTAREAANIMATION requires.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut on as *mut BOOL as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok();
    reduced_from_client_area_animation(ok.then(|| on.as_bool()))
}

#[cfg(target_os = "linux")]
pub fn reduced_motion() -> bool {
    reduced_from_enable_animations(read_enable_animations())
}

#[cfg(target_os = "linux")]
fn read_enable_animations() -> Option<bool> {
    let connection = zbus::blocking::Connection::session().ok()?;
    let reply = connection
        .call_method(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.portal.Settings"),
            "ReadOne",
            &("org.gnome.desktop.interface", "enable-animations"),
        )
        .ok()?;
    let value: zbus::zvariant::OwnedValue = reply.body().deserialize().ok()?;
    bool::try_from(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_from_enable_animations_maps_off_to_reduced() {
        assert!(reduced_from_enable_animations(Some(false)));
        assert!(!reduced_from_enable_animations(Some(true)));
        assert!(!reduced_from_enable_animations(None));
    }

    #[test]
    fn reduced_from_client_area_animation_maps_off_to_reduced() {
        assert!(reduced_from_client_area_animation(Some(false)));
        assert!(!reduced_from_client_area_animation(Some(true)));
        assert!(!reduced_from_client_area_animation(None));
    }
}
