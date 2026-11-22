//! Settings → Shell → Notify on job completion: the system's own notice,
//! asked for by the window (`src/lib/completion-notice.ts`) when a job it
//! is not in front of ends. The window decides and words it; this shows it.

use tauri_plugin_notification::NotificationExt;

/// Longest title and body a notice carries: the system cuts longer ones
/// anyway, and the window's words never come near.
const TITLE_CHARS: usize = 120;
const BODY_CHARS: usize = 400;

fn clipped(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

#[tauri::command]
pub fn show_desktop_notice(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    app.notification()
        .builder()
        .title(clipped(&title, TITLE_CHARS))
        .body(clipped(&body, BODY_CHARS))
        .show()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_title_or_body_is_cut_by_characters_never_mid_letter() {
        let long = "é".repeat(500);
        assert_eq!(clipped(&long, TITLE_CHARS).chars().count(), TITLE_CHARS);
        assert_eq!(clipped(&long, BODY_CHARS).chars().count(), BODY_CHARS);
        assert_eq!(clipped("short", BODY_CHARS), "short");
    }
}
