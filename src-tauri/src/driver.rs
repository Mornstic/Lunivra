//! Back up and hand off only OpenRGB's conflicting automatic profile triggers.
use crate::{openrgb::OpenRgbClient, sync};
use serde_json::{json, Map, Value};
use std::path::Path;
const KEYS: [&str; 3] = [
    "service_startup_profile",
    "resume_profile",
    "suspend_profile",
];
fn original(current: &Value, previous: &Value) -> Value {
    let mut result = Map::new();
    for key in KEYS {
        if current[key]["enabled"].is_boolean() && current[key]["name"].is_string() {
            let value = if current[key]["enabled"] == false
                && current[key]["name"] == previous[key]["name"]
                && previous[key]["enabled"].is_boolean()
            {
                &previous[key]
            } else {
                &current[key]
            };
            result.insert(key.into(), value.clone());
        }
    }
    Value::Object(result)
}
fn restore_patch(current: &Value, saved: &Value) -> Value {
    let mut patch = Map::new();
    for key in KEYS {
        if saved[key]["enabled"].is_boolean()
            && current[key]["enabled"] == false
            && current[key]["name"] == saved[key]["name"]
        {
            patch.insert(key.into(), json!({"enabled":saved[key]["enabled"]}));
        }
    }
    Value::Object(patch)
}
pub fn take(directory: &Path) -> Result<(), String> {
    let mut client = OpenRgbClient::connect_with_retry(20, 500)?;
    let current = client.profile_automation()?;
    if !current.is_object() {
        return Err("无法读取 OpenRGB 自动灯光设置，原设置保留".into());
    }
    let file = directory.join("openrgb-automation.json");
    let previous = match std::fs::read(&file) {
        Ok(bytes) => {
            let saved: Value =
                serde_json::from_slice(&bytes).map_err(|_| "OpenRGB 自动灯光备份无法读取")?;
            if !saved.is_object() {
                return Err("OpenRGB 自动灯光备份无效，已保留原件".into());
            }
            saved
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Value::Null,
        Err(e) => return Err(e.to_string()),
    };
    let saved = original(&current, &previous);
    sync::atomic_write(
        &file,
        &serde_json::to_vec(&saved).map_err(|e| e.to_string())?,
    )?;
    let patch: Map<String, Value> = saved
        .as_object()
        .unwrap()
        .keys()
        .map(|key| (key.clone(), json!({"enabled":false})))
        .collect();
    if !patch.is_empty() {
        client.modify_profile_automation(&Value::Object(patch))?;
    }
    Ok(())
}
pub fn restore(directory: &Path) -> Result<(), String> {
    let bytes = match std::fs::read(directory.join("openrgb-automation.json")) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    let saved: Value =
        serde_json::from_slice(&bytes).map_err(|_| "OpenRGB 自动灯光备份无法读取")?;
    if !saved.is_object() {
        return Err("OpenRGB 自动灯光备份无效，已保留原件".into());
    }
    let mut client = OpenRgbClient::connect_with_retry(20, 500)?;
    let patch = restore_patch(&client.profile_automation()?, &saved);
    if patch.as_object().is_some_and(|p| !p.is_empty()) {
        client.modify_profile_automation(&patch)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_enable_keeps_the_original_and_excludes_other_settings() {
        let current = json!({"service_startup_profile":{"name":"ON","enabled":true},"resume_profile":{"name":"wake","enabled":false},"unrelated":{"enabled":true}});
        let saved = original(&current, &Value::Null);
        assert!(saved.get("unrelated").is_none());
        let mut disabled = current.clone();
        disabled["service_startup_profile"]["enabled"] = json!(false);
        assert_eq!(original(&disabled, &saved), saved);
        disabled["service_startup_profile"] = json!({"name":"another","enabled":true});
        assert_eq!(
            original(&disabled, &saved)["service_startup_profile"],
            disabled["service_startup_profile"]
        );
    }
    #[test]
    fn disable_restores_owned_flags_and_preserves_external_profile_changes() {
        let saved = json!({"service_startup_profile":{"name":"ON","enabled":true},"resume_profile":{"name":"ON","enabled":true}});
        let current = json!({"service_startup_profile":{"name":"ON","enabled":false},"resume_profile":{"name":"user-edited","enabled":false},"other":42});
        assert_eq!(
            restore_patch(&current, &saved),
            json!({"service_startup_profile":{"enabled":true}})
        );
        assert!(restore_patch(&current, &Value::Null)
            .as_object()
            .unwrap()
            .is_empty());
    }
}
