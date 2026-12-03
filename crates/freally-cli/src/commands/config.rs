//! `freally config get|set|reset <key>`. Manipulates the persistent
//! `settings.toml` via `freally_settings::Settings`.
//!
//! Keys are dotted paths into the settings tree (e.g.
//! `transfer.buffer-size-bytes`). Backing storage is TOML, so reading the
//! value is just `toml::from_str` → walk the table tree → emit JSON;
//! writing is the reverse. The CLI deliberately does not enforce a
//! schema beyond "must round-trip through Settings"; a malformed TOML
//! after the round-trip is rejected.

use std::path::PathBuf;
use std::sync::Arc;

use freally_settings::Settings;

use crate::ExitCode;
use crate::cli::{ConfigArgs, ConfigOp, GlobalArgs};
use crate::output::{JsonEventKind, OutputWriter};

pub(crate) async fn run(
    global: &GlobalArgs,
    args: ConfigArgs,
    writer: Arc<OutputWriter>,
) -> ExitCode {
    let path = match resolve_config_path(global) {
        Ok(p) => p,
        Err(code) => return code,
    };

    let mut settings = match Settings::load_from(&path) {
        Ok(s) => s,
        Err(e) => {
            let _ = writer.emit(JsonEventKind::Error {
                message: format!("load settings: {e}"),
                code: ExitCode::ConfigInvalid.as_u8(),
            });
            return ExitCode::ConfigInvalid;
        }
    };

    match args.op {
        ConfigOp::Get { key } => match get_key(&settings, &key) {
            Some(value) => {
                let _ = writer.emit(JsonEventKind::ConfigValue {
                    key: key.clone(),
                    value: value.clone(),
                });
                let _ = writer.human(&format!("{key} = {value}"));
                ExitCode::Success
            }
            None => {
                let _ = writer.emit(JsonEventKind::Error {
                    message: format!("unknown config key `{key}`"),
                    code: ExitCode::ConfigInvalid.as_u8(),
                });
                ExitCode::ConfigInvalid
            }
        },
        ConfigOp::Set { key, value } => match set_key(&mut settings, &key, &value) {
            Ok(()) => {
                if let Err(e) = settings.save_to(&path) {
                    let _ = writer.emit(JsonEventKind::Error {
                        message: format!("save settings: {e}"),
                        code: ExitCode::GenericError.as_u8(),
                    });
                    return ExitCode::GenericError;
                }
                let _ = writer.human(&format!("set {key} = {value}"));
                ExitCode::Success
            }
            Err(msg) => {
                let _ = writer.emit(JsonEventKind::Error {
                    message: msg,
                    code: ExitCode::ConfigInvalid.as_u8(),
                });
                ExitCode::ConfigInvalid
            }
        },
        ConfigOp::Reset { all, key } => {
            if all {
                if let Err(e) = reset_all(&settings).save_to(&path) {
                    let _ = writer.emit(JsonEventKind::Error {
                        message: format!("reset settings: {e}"),
                        code: ExitCode::GenericError.as_u8(),
                    });
                    return ExitCode::GenericError;
                }
                let _ = writer.human("settings reset to defaults");
                ExitCode::Success
            } else if let Some(key) = key {
                let defaults = Settings::default();
                let Some(default_value) = get_key(&defaults, &key) else {
                    let _ = writer.emit(JsonEventKind::Error {
                        message: format!("unknown config key `{key}`"),
                        code: ExitCode::ConfigInvalid.as_u8(),
                    });
                    return ExitCode::ConfigInvalid;
                };
                let value_str = match &default_value {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                if let Err(msg) = set_key(&mut settings, &key, &value_str) {
                    let _ = writer.emit(JsonEventKind::Error {
                        message: msg,
                        code: ExitCode::ConfigInvalid.as_u8(),
                    });
                    return ExitCode::ConfigInvalid;
                }
                if let Err(e) = settings.save_to(&path) {
                    let _ = writer.emit(JsonEventKind::Error {
                        message: format!("save settings: {e}"),
                        code: ExitCode::GenericError.as_u8(),
                    });
                    return ExitCode::GenericError;
                }
                let _ = writer.human(&format!("reset {key} to default"));
                ExitCode::Success
            } else {
                let _ = writer.emit(JsonEventKind::Error {
                    message: "reset requires --all or a key".into(),
                    code: ExitCode::ConfigInvalid.as_u8(),
                });
                ExitCode::ConfigInvalid
            }
        }
    }
}

fn resolve_config_path(global: &GlobalArgs) -> Result<PathBuf, ExitCode> {
    if let Some(p) = &global.config {
        return Ok(p.clone());
    }
    Settings::default_path().map_err(|_| ExitCode::ConfigInvalid)
}

/// Walk the settings TOML tree and return the leaf as a JSON value.
fn get_key(settings: &Settings, key: &str) -> Option<serde_json::Value> {
    let toml_str = toml::to_string_pretty(settings).ok()?;
    let value: toml::Value = toml::from_str(&toml_str).ok()?;
    let mut cursor: &toml::Value = &value;
    for segment in key.split('.') {
        cursor = match cursor {
            toml::Value::Table(t) => t.get(segment)?,
            _ => return None,
        };
    }
    Some(toml_value_to_json(cursor))
}

fn set_key(settings: &mut Settings, key: &str, value: &str) -> Result<(), String> {
    let toml_str =
        toml::to_string_pretty(settings).map_err(|e| format!("serialize settings: {e}"))?;
    let mut value_root: toml::Value =
        toml::from_str(&toml_str).map_err(|e| format!("parse settings: {e}"))?;

    // Only a key that is there, and a value of its type: a key that
    // isn't there (a typo, a snake_case spelling) was written and then
    // dropped by the round trip, and "set" was said while nothing
    // changed; a value was guessed from its look, so digits meant for a
    // text setting became a number (Gemini's review, B-101).
    let Some(current) = get_key(settings, key) else {
        return Err(format!("unknown config key `{key}`"));
    };
    let parsed_value = value_like(&current, value)?;
    let segments: Vec<&str> = key.split('.').collect();
    if segments.is_empty() {
        return Err("empty config key".into());
    }
    insert_into(&mut value_root, &segments, parsed_value)?;

    let updated =
        toml::to_string_pretty(&value_root).map_err(|e| format!("re-serialize settings: {e}"))?;
    let parsed: Settings = toml::from_str(&updated)
        .map_err(|e| format!("config key `{key}` produced an invalid Settings tree: {e}"))?;
    *settings = parsed;
    Ok(())
}

fn insert_into(
    cursor: &mut toml::Value,
    segments: &[&str],
    value: toml::Value,
) -> Result<(), String> {
    let toml::Value::Table(table) = cursor else {
        return Err(format!(
            "config segment `{}` is not a table",
            segments.first().copied().unwrap_or_default()
        ));
    };
    let head = segments[0];
    if segments.len() == 1 {
        table.insert(head.to_string(), value);
        return Ok(());
    }
    let entry = table
        .entry(head.to_string())
        .or_insert_with(|| toml::Value::Table(toml::value::Table::new()));
    insert_into(entry, &segments[1..], value)
}

/// `raw` as a value of the same type as `current`, the setting's value now.
fn value_like(current: &serde_json::Value, raw: &str) -> Result<toml::Value, String> {
    let wrong = |kind: &str| format!("`{raw}` is not {kind}");
    match current {
        serde_json::Value::String(_) => Ok(toml::Value::String(raw.to_string())),
        serde_json::Value::Bool(_) => raw
            .parse::<bool>()
            .map(toml::Value::Boolean)
            .map_err(|_| wrong("true or false")),
        serde_json::Value::Number(n) if n.is_i64() || n.is_u64() => raw
            .parse::<i64>()
            .map(toml::Value::Integer)
            .map_err(|_| wrong("a whole number")),
        serde_json::Value::Number(_) => raw
            .parse::<f64>()
            .map(toml::Value::Float)
            .map_err(|_| wrong("a number")),
        _ => parse_value(raw),
    }
}

/// Defaults, keeping the records of this machine (paired folders,
/// schedules, repositories, the EULA's acceptance): `reset --all` wrote
/// bare defaults and lost them, where the window's reset keeps them
/// (B-101).
fn reset_all(prev: &Settings) -> Settings {
    let mut fresh = Settings::default();
    fresh.carry_install_records_from(prev);
    fresh
}

fn parse_value(raw: &str) -> Result<toml::Value, String> {
    if let Ok(b) = raw.parse::<bool>() {
        return Ok(toml::Value::Boolean(b));
    }
    if let Ok(i) = raw.parse::<i64>() {
        return Ok(toml::Value::Integer(i));
    }
    if let Ok(f) = raw.parse::<f64>() {
        return Ok(toml::Value::Float(f));
    }
    Ok(toml::Value::String(raw.to_string()))
}

fn toml_value_to_json(v: &toml::Value) -> serde_json::Value {
    match v {
        toml::Value::String(s) => serde_json::Value::String(s.clone()),
        toml::Value::Integer(i) => serde_json::Value::Number((*i).into()),
        toml::Value::Float(f) => serde_json::Number::from_f64(*f)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        toml::Value::Boolean(b) => serde_json::Value::Bool(*b),
        toml::Value::Datetime(d) => serde_json::Value::String(d.to_string()),
        toml::Value::Array(a) => {
            serde_json::Value::Array(a.iter().map(toml_value_to_json).collect())
        }
        toml::Value::Table(t) => serde_json::Value::Object(
            t.iter()
                .map(|(k, v)| (k.clone(), toml_value_to_json(v)))
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-101 (Gemini, 2026-12-01): `config set` took a key that isn't
    /// there (a typo, the snake_case of `--help`'s own old example) and
    /// said "set" while nothing changed.
    #[test]
    fn a_key_that_isnt_there_is_refused() {
        let mut s = Settings::default();
        assert!(set_key(&mut s, "transfer.buffer_size", "1").is_err());
        assert!(set_key(&mut s, "transfer.no-such-key", "1").is_err());
        assert!(set_key(&mut s, "transfer.buffer-size-bytes", "1048576").is_ok());
        assert_eq!(s.transfer.buffer_size_bytes, 1_048_576);
    }

    /// B-101: a value was guessed from its look, so digits meant for a
    /// text setting became a number and the save was refused. A value
    /// takes the type of the setting it goes to.
    #[test]
    fn a_value_takes_its_settings_type() {
        let mut s = Settings::default();
        set_key(&mut s, "sync.host-label-override", "2024").expect("text stays text");
        assert_eq!(s.sync.host_label_override, "2024");
        assert!(set_key(&mut s, "transfer.buffer-size-bytes", "lots").is_err());
    }

    /// B-101: `reset --all` wrote bare defaults, losing what records this
    /// machine (paired sync folders, schedules, repositories, the EULA's
    /// acceptance); a reset keeps them, as the window's does.
    #[test]
    fn reset_all_keeps_the_install_records() {
        let mut s = Settings::default();
        s.eula.accepted_version = Some("v".into());
        s.general.interface_sounds_volume = 10;
        let reset = reset_all(&s);
        assert_eq!(reset.eula.accepted_version.as_deref(), Some("v"));
        assert_eq!(
            reset.general.interface_sounds_volume,
            Settings::default().general.interface_sounds_volume
        );
    }
}
