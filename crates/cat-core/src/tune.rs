//! Knobs for a new animation, behaviour or accessory while Tien tunes it by eye: `tune("cover.reach", 0.27)` is the
//! number under that key in the app's `tune.json` (loaded by src-tauri's `tune_file.rs`, live), else the default.
//! Debug builds only: release builds always return the default. The calls go once the look is settled.
//! The values sit in a process-wide static, the one exception to this crate's "no hidden state", for debug only.

#[cfg(debug_assertions)]
static VALUES: std::sync::RwLock<Option<std::collections::HashMap<String, f64>>> = std::sync::RwLock::new(None);

#[cfg(debug_assertions)]
pub fn tune(key: &str, default: f64) -> f64 {
    VALUES.read().ok().and_then(|m| m.as_ref()?.get(key).copied()).unwrap_or(default)
}

#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn tune(_key: &str, default: f64) -> f64 {
    default
}

/// Replaces every value with the numbers of a JSON object (other values are skipped); None clears them.
/// Returns how many numbers were taken. On a parse error the old values stay.
#[cfg(debug_assertions)]
pub fn load(json: Option<&str>) -> Result<usize, String> {
    let map = match json {
        None => None,
        Some(text) => {
            let obj: serde_json::Map<String, serde_json::Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
            Some(obj.into_iter().filter_map(|(k, v)| Some((k, v.as_f64()?))).collect())
        }
    };
    let n = map.as_ref().map_or(0, |m: &std::collections::HashMap<String, f64>| m.len());
    *VALUES.write().map_err(|e| e.to_string())? = map;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_from_the_json_and_fall_back_to_the_default() {
        assert_eq!(load(Some(r#"{"a.x": 2.5, "a.on": 1, "a.note": "skip"}"#)), Ok(2));
        assert_eq!(tune("a.x", 0.0), 2.5);
        assert_eq!(tune("a.on", 0.0), 1.0);
        assert_eq!(tune("a.note", 7.0), 7.0);
        assert_eq!(tune("missing", 3.0), 3.0);
        assert!(load(Some("{broken")).is_err());
        assert_eq!(tune("a.x", 0.0), 2.5, "a bad file keeps the old values");
        assert_eq!(load(None), Ok(0));
        assert_eq!(tune("a.x", 0.0), 0.0);
    }
}
