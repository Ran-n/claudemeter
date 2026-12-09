/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.067979
+ Revised: 	2026/12/09 17:10:24.067979
*/

use serde_json::Value;
use tray::TrayEvent;

/// One test driver command.
#[derive(Debug, PartialEq)]
pub enum Command {
    /// Merge `settings` into the current settings and resize the window.
    Show {
        settings: Option<Value>,
        size: Option<(f32, f32)>,
    },
    State,
    Check,
    Tray(TrayEvent),
    /// Ask for usage now.
    Refresh,
    Quit,
}

impl Command {
    pub fn parse(line: &str) -> Result<Command, String> {
        let value: Value = serde_json::from_str(line).map_err(|error| format!("not JSON: {error}"))?;
        match value.get("cmd").and_then(Value::as_str) {
            Some("show") => Ok(Command::Show { settings: value.get("settings").cloned(), size: size(&value)? }),
            Some("state") => Ok(Command::State),
            Some("check") => Ok(Command::Check),
            Some("tray") => tray_event(&value).map(Command::Tray),
            Some("refresh") => Ok(Command::Refresh),
            Some("quit") => Ok(Command::Quit),
            Some(other) => Err(format!("unknown command {other:?}")),
            None => Err("no \"cmd\"".to_owned()),
        }
    }
}

fn tray_event(value: &Value) -> Result<TrayEvent, String> {
    match value.get("event").and_then(Value::as_str) {
        Some("open") => Ok(TrayEvent::Open),
        Some("action") => Ok(TrayEvent::Action),
        Some("quit") => Ok(TrayEvent::Quit),
        other => Err(format!("unknown tray event {other:?}")),
    }
}

fn size(value: &Value) -> Result<Option<(f32, f32)>, String> {
    let Some(size) = value.get("size") else { return Ok(None) };
    let pair = size.as_array().filter(|pair| pair.len() == 2).ok_or("\"size\" must be [width, height]")?;
    let number = |at: usize| pair[at].as_f64().map(|n| n as f32).ok_or("\"size\" must hold numbers");
    Ok(Some((number(0)?, number(1)?)))
}

/// `patch` laid over `base`: objects merge key by key, anything else replaces.
pub fn merge(base: Value, patch: Value) -> Value {
    match (base, patch) {
        (Value::Object(mut base), Value::Object(patch)) => {
            for (key, value) in patch {
                let merged = match base.remove(&key) {
                    Some(old) => merge(old, value),
                    None => value,
                };
                base.insert(key, merged);
            }
            Value::Object(base)
        }
        (_, patch) => patch,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn parses_every_command() {
        assert_eq!(Command::parse(r#"{"cmd":"state"}"#), Ok(Command::State));
        assert_eq!(
            Command::parse(r#"{"cmd":"show","settings":{"page":"settings"},"size":[380,600]}"#),
            Ok(Command::Show { settings: Some(json!({"page":"settings"})), size: Some((380., 600.)) })
        );
        assert_eq!(Command::parse(r#"{"cmd":"tray","event":"open"}"#), Ok(Command::Tray(TrayEvent::Open)));
        assert_eq!(Command::parse(r#"{"cmd":"refresh"}"#), Ok(Command::Refresh));
        assert!(Command::parse(r#"{"cmd":"tray"}"#).is_err());
        assert!(Command::parse(r#"{"cmd":"fly"}"#).unwrap_err().contains("unknown"));
        assert!(Command::parse("nope").unwrap_err().contains("not JSON"));
        assert!(Command::parse(r#"{"cmd":"show","size":[1]}"#).is_err());
    }

    #[test]
    fn merges_nested_objects() {
        let merged = merge(json!({"a":1,"b":{"c":2,"d":3}}), json!({"b":{"c":9},"e":4}));
        assert_eq!(merged, json!({"a":1,"b":{"c":9,"d":3},"e":4}));
    }
}
