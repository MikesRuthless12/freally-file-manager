//! Roadmap 17.5f — the title bar: dark in dark mode, and the app's name in it.
//!
//! The main window keeps its native frame and follows the active theme:
//! the window's theme is set from it (`set_theme`, so the caption's
//! glyphs and buttons are dark or light), and on Windows 11 the caption
//! itself is painted the theme's ground, dark or light (`DWMWA_CAPTION_COLOR`; Windows 10
//! ignores the colour and keeps the plain dark caption, the documented
//! fallback). ⛔⛔ The caption draws the window's title, plain text, as any
//! desktop app's does (the owner, 2026-12-04: *"keep the titlebar that
//! changes color with the app and keep the name inside the titlebar"*,
//! *"Plain text"*): the family's wordmark, which stood in for the title while
//! the caption drew none (`WTNCA_NODRAWCAPTION`), is retired, and `paint`
//! clears that flag explicitly, so no window keeps it.
//!
//! macOS shows the title too (`hiddenTitle: false`); Linux gets what GTK
//! honours (the dark preference through `set_theme`).

/// `#rrggbb` (or `rgb(r, g, b)`) as a Windows `COLORREF`, `0x00BBGGRR`.
pub fn colorref(css: &str) -> Option<u32> {
    let s = css.trim();
    let (r, g, b) = if let Some(hex) = s.strip_prefix('#') {
        if hex.len() != 6 {
            return None;
        }
        let v = u32::from_str_radix(hex, 16).ok()?;
        ((v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff)
    } else {
        let inner = s
            .strip_prefix("rgb(")
            .or_else(|| s.strip_prefix("rgba("))?
            .strip_suffix(')')?;
        let mut parts = inner.split(',').map(|p| p.trim().parse::<f32>().ok());
        let r = parts.next()??;
        let g = parts.next()??;
        let b = parts.next()??;
        (r.round() as u32, g.round() as u32, b.round() as u32)
    };
    if r > 255 || g > 255 || b > 255 {
        return None;
    }
    Some((b << 16) | (g << 8) | r)
}

/// The colour the caption is painted: the theme's own ground, in dark and
/// in light (the system's own, `None`, only when the ground does not read).
/// Left to Windows in light until 2026-11-18, the bar took the person's
/// accent colour when "Show accent colour on title bars" was on.
pub fn caption_colour(_dark: bool, ground: &str) -> Option<u32> {
    colorref(ground)
}

/// Set the window's caption to the active theme. `ground` is the theme's
/// own ground colour, as the page computed it (`--color-bg`).
#[tauri::command]
pub fn caption_set(window: tauri::WebviewWindow, dark: bool, ground: String) -> Result<(), String> {
    let theme = if dark {
        tauri::Theme::Dark
    } else {
        tauri::Theme::Light
    };
    window.set_theme(Some(theme)).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        let hwnd = window.hwnd().map_err(|e| e.to_string())?;
        win::paint(hwnd.0.cast(), caption_colour(dark, &ground));
    }
    #[cfg(not(windows))]
    let _ = ground;
    Ok(())
}

// The two Win32 calls below are this module's only unsafe code.
#[cfg(windows)]
#[allow(unsafe_code)]
mod win {
    use std::ffi::c_void;

    // Two calls, declared like the shared adapter declares them rather than
    // through more of the `windows` crate's features.
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }
    #[link(name = "uxtheme")]
    unsafe extern "system" {
        fn SetWindowThemeAttribute(
            hwnd: *mut c_void,
            kind: i32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }

    #[repr(C)]
    struct WtaOptions {
        flags: u32,
        mask: u32,
    }

    const DWMWA_CAPTION_COLOR: u32 = 35;
    /// The system's own caption colour (the light theme's).
    const DWMWA_COLOR_DEFAULT: u32 = 0xFFFF_FFFF;
    const WTA_NONCLIENT: i32 = 1;
    const WTNCA_NODRAWCAPTION: u32 = 0x1;

    /// Paint the caption `colour` (the system's own when `None`), with the
    /// title drawn: the no-draw-caption flag is masked and cleared. Failures
    /// are ignored: Windows 10 refuses the colour, which is the documented
    /// fallback rather than an error.
    pub fn paint(hwnd: *mut c_void, colour: Option<u32>) {
        let colour = colour.unwrap_or(DWMWA_COLOR_DEFAULT);
        let options = WtaOptions {
            flags: 0,
            mask: WTNCA_NODRAWCAPTION,
        };
        // SAFETY: documented dwmapi / uxtheme entry points on the top-level
        // window this process owns; each value is a live local of exactly the
        // size passed with it, read before the call returns.
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_CAPTION_COLOR,
                std::ptr::addr_of!(colour).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            SetWindowThemeAttribute(
                hwnd,
                WTA_NONCLIENT,
                std::ptr::addr_of!(options).cast(),
                std::mem::size_of::<WtaOptions>() as u32,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{caption_colour, colorref};

    /// The bar wears the app's own ground in both themes (the fleet rule,
    /// 2026-11-17: "the titlebar color needs to change with the light and
    /// dark"): left to Windows in light, it took the person's accent colour
    /// when "Show accent colour on title bars" is on, and no picture of it
    /// could be held to the theme.
    #[test]
    fn the_bar_wears_the_ground_of_either_theme() {
        assert_eq!(caption_colour(true, "#0b0d0a"), Some(0x000a_0d0b));
        assert_eq!(caption_colour(false, "#f6f7f4"), Some(0x00f4_f7f6));
        assert_eq!(
            caption_colour(false, "not a colour"),
            None,
            "the system's own when the ground does not read"
        );
    }

    #[test]
    fn a_css_colour_is_a_colorref_in_blue_green_red_order() {
        assert_eq!(colorref("#0b0d0a"), Some(0x000a_0d0b));
        assert_eq!(colorref("#79d920"), Some(0x0020_d979));
        assert_eq!(colorref("rgb(11, 13, 10)"), Some(0x000a_0d0b));
        assert_eq!(colorref("rgba(11, 13, 10, 1)"), Some(0x000a_0d0b));
        assert_eq!(colorref("green"), None);
        assert_eq!(colorref("#fff"), None);
    }
}
