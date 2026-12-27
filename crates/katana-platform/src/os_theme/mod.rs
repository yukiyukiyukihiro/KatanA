//! OS の配色指定を取得し、指定なし・取得不能の場合はアプリの既定値に委ねる。

pub use types::OsThemeOps;

mod types;
pub use types::OsThemeManager;
impl OsThemeOps {
    /// ダークは true、ライトは false。指定がない場合や取得できない場合は None を返す。
    pub fn is_dark_mode() -> Option<bool> {
        detect_dark_mode_impl()
    }
}

/* WHY: ── Platform implementations ────────────────────────────────────────── */

#[cfg(target_os = "macos")]
fn detect_dark_mode_impl() -> Option<bool> {
    /* WHY: Query NSApplication.effectiveAppearance via the Objective-C runtime.
    The appearance name contains "Dark" for dark mode variants. */
    use std::ffi::CStr;
    let name = unsafe { katana_macos_appearance_name() };
    if name.is_null() {
        return None;
    }
    /* SAFETY: katana_macos_appearance_name returns a valid C string or NULL. */
    let cstr = unsafe { CStr::from_ptr(name) };
    let appearance = cstr.to_string_lossy();
    Some(appearance.contains("Dark"))
}

#[cfg(target_os = "windows")]
fn detect_dark_mode_impl() -> Option<bool> {
    /* WHY: On Windows, use direct registry access to avoid spawning PowerShell or other
    processes that might cause a visible console window. */
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

    let key = hkcu.open_subkey_with_flags(path, KEY_READ).ok()?;
    let val: u32 = key.get_value("AppsUseLightTheme").ok()?;

    /* 0 means dark mode, 1 means light mode */
    Some(val == 0)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn detect_dark_mode_impl() -> Option<bool> {
    /* WHY: Linux/BSD の標準ポータルを使い、外部プロセスを起動せずに検出する。 */
    portal_theme().ok().flatten()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn portal_theme() -> zbus::Result<Option<bool>> {
    pollster::block_on(async {
        let connection = zbus::Connection::session().await?;
        let proxy = zbus::Proxy::new(
            &connection,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        )
        .await?;
        let value: zbus::OwnedVariant = proxy
            .call("ReadOne", &("org.freedesktop.appearance", "color-scheme"))
            .await?;
        Ok(color_scheme_to_dark_mode(u32::try_from(value)?))
    })
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn color_scheme_to_dark_mode(value: u32) -> Option<bool> {
    match value {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/* WHY: ── macOS FFI ───────────────────────────────────────────────────────── */

#[cfg(target_os = "macos")]
unsafe extern "C" {
    /* WHY: Returns the name of the NSApplication effective appearance as a C string.

    # Safety
    Returns a valid, null-terminated UTF-8 C string, or NULL if the runtime call fails.
    The returned pointer is valid only for the lifetime of the current autorelease pool. */
    fn katana_macos_appearance_name() -> *const std::ffi::c_char;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_some_bool_or_none_on_macos() {
        let result = OsThemeOps::is_dark_mode();
        /* WHY: Any value is acceptable (Some(true), Some(false), or None depending on CI environment and platform support). */
        let _ = result;
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn maps_portal_color_scheme_values() {
        assert_eq!(color_scheme_to_dark_mode(1), Some(true));
        assert_eq!(color_scheme_to_dark_mode(2), Some(false));
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn ignores_unknown_portal_color_scheme_values() {
        assert_eq!(color_scheme_to_dark_mode(0), None);
        assert_eq!(color_scheme_to_dark_mode(3), None);
    }
}
