//! Settings ▸ Accessibility (the owner, 2026-12-04; 2026-12-05): the UI kit's
//! four choices cross the bridge whole, in a group of their own, are cleaned
//! to the kit's ids on the way in, and an older page that sends no group
//! keeps the defaults.

use freally_settings::Settings;
use freally_ui_lib::ipc::SettingsDto;

#[test]
fn accessibility_crosses_the_bridge_whole_and_cleaned() {
    let mut saved = Settings::default();
    saved.accessibility.color_vision = "blue-yellow".into();
    saved.accessibility.reduce_motion = "on".into();
    saved.accessibility.text_size = 150;

    let mut dto = SettingsDto::from(&saved);
    assert_eq!(dto.accessibility.color_vision, "blue-yellow");
    assert_eq!(
        dto.clone().into_settings().accessibility,
        saved.accessibility
    );

    dto.accessibility.contrast = "max".into();
    dto.accessibility.text_size = 300;
    let cleaned = dto.into_settings().accessibility;
    assert_eq!(cleaned.contrast, "system");
    assert_eq!(cleaned.text_size, 200);

    let mut older = serde_json::to_value(SettingsDto::from(&Settings::default())).unwrap();
    older.as_object_mut().unwrap().remove("accessibility");
    let older: SettingsDto = serde_json::from_value(older).unwrap();
    assert_eq!(older.accessibility.color_vision, "none");
    assert_eq!(older.accessibility.text_size, 100);
}
