//! The custom skins in `cats.json`: reading and saving them, and their names and ids.

use super::validate::sanitize_and_validate_cat;
use super::{builtin_cats, CatSkinConfig};
use crate::config::{AppSettings, COAT_SKIN};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn cats_path() -> PathBuf {
    crate::config::app_data_dir().join("cats.json")
}

pub fn sanitize_cat_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "custom-cat".to_string()
    } else {
        trimmed.chars().take(36).collect()
    }
}

pub fn load_custom_cats() -> Vec<CatSkinConfig> {
    read_cats(&cats_path()).unwrap_or_default()
}

/// The skins in `path`; none when there is no such file yet.
pub(super) fn read_cats(path: &Path) -> Result<Vec<CatSkinConfig>, String> {
    let content = match fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        read => read.map_err(|e| format!("cats.json can't be read: {e}"))?,
    };
    let mut cats: Vec<CatSkinConfig> = serde_json::from_str(&content).map_err(|e| format!("cats.json can't be read: {e}"))?;
    for c in &mut cats {
        c.id = sanitize_cat_id(&c.id);
        c.builtin = false;
    }
    Ok(cats)
}

pub fn save_custom_cats(cats: &[CatSkinConfig]) -> Result<(), String> {
    save_cats_to(&cats_path(), cats)
}

/// Fails when the file there can't be read: it was loaded as no skins, and saving would lose them all.
pub(super) fn save_cats_to(path: &Path, cats: &[CatSkinConfig]) -> Result<(), String> {
    static NEXT_WRITE: AtomicUsize = AtomicUsize::new(0);
    read_cats(path)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cats).map_err(|e| e.to_string())?;
    let write_id = NEXT_WRITE.fetch_add(1, Ordering::Relaxed);
    let tmp_path = path.with_extension(format!("json.{}.{write_id}.tmp", std::process::id()));
    let res = fs::write(&tmp_path, json).and_then(|()| fs::rename(&tmp_path, path));
    if res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    res.map_err(|e| e.to_string())
}

/// Built-in skins, then the custom skins. Custom skins never use a built-in's id (see `migrate`).
pub fn all_cats() -> Vec<CatSkinConfig> {
    let mut list = builtin_cats();
    list.extend(load_custom_cats());
    list
}

/// A custom skin (an entry of `cats.json`) has this id.
pub fn is_custom(id: &str) -> bool {
    let clean = sanitize_cat_id(id);
    load_custom_cats().iter().any(|c| c.id == clean)
}

/// `base` (trimmed) if no custom skin but `except_id` has that name (case-insensitive), else
/// the first free `"base (1)"`, `"base (2)"`, ...
pub fn unique_name(base: &str, customs: &[CatSkinConfig], except_id: Option<&str>) -> String {
    let base = base.trim();
    let taken = |name: &str| {
        let name = name.to_lowercase();
        customs
            .iter()
            .any(|c| Some(c.id.as_str()) != except_id && c.name.trim().to_lowercase() == name)
    };
    if !taken(base) {
        return base.to_string();
    }
    (1..).map(|n| format!("{base} ({n})")).find(|n| !taken(n)).unwrap()
}

/// An id for a new custom skin: `sanitize_cat_id(name)`, then `-2`, `-3`... while it clashes with a
/// built-in skin, a model coat, `"skin"` or another custom skin.
pub fn unique_id(name: &str, customs: &[CatSkinConfig]) -> String {
    // "Custom (1)" gives "custom-1"; room for the suffix within sanitize_cat_id's 36 characters, so a reload keeps the id.
    let clean = sanitize_cat_id(name);
    let joined = clean.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let base = sanitize_cat_id(&joined.chars().take(32).collect::<String>());
    let builtins = builtin_cats();
    let taken = |id: &str| {
        id == COAT_SKIN
            || crate::config::MODEL_COAT_IDS.contains(&id)
            || builtins.iter().any(|c| c.id == id)
            || customs.iter().any(|c| c.id == id)
    };
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|id| !taken(id)).unwrap()
}

/// Validates `cat` and saves it into `customs`. With `existing_id` naming a custom skin it replaces
/// that entry in place: the id stays, and the name too when `cat.name` is empty. Otherwise it is
/// appended as a new skin: named `cat.name` or "Custom", made unique; its id comes from `cat.id`
/// when that is set and not a built-in's, else from the name, made unique.
pub fn save_custom(
    customs: &mut Vec<CatSkinConfig>,
    mut cat: CatSkinConfig,
    existing_id: Option<&str>,
) -> Result<CatSkinConfig, String> {
    let wanted_id = cat.id.trim().to_string();
    let named = !cat.name.trim().is_empty();
    sanitize_and_validate_cat(&mut cat)?;
    let existing = existing_id.and_then(|id| customs.iter().position(|c| c.id == id));
    if let Some(i) = existing {
        cat.id = customs[i].id.clone();
        cat.name = if named {
            unique_name(&cat.name, customs, Some(&cat.id))
        } else {
            customs[i].name.clone()
        };
        customs[i] = cat.clone();
    } else {
        cat.name = unique_name(if named { &cat.name } else { "Custom" }, customs, None);
        let builtin_id = builtin_cats().iter().any(|b| b.id == sanitize_cat_id(&wanted_id));
        let id_base = if wanted_id.is_empty() || builtin_id { cat.name.clone() } else { wanted_id };
        cat.id = unique_id(&id_base, customs);
        customs.push(cat.clone());
    }
    Ok(cat)
}

/// Renames the custom skin `id`: the name is trimmed, 1 to 24 characters, and gets a `" (n)"`
/// suffix when another custom skin has it. The id stays.
pub fn rename_custom(
    customs: &mut [CatSkinConfig],
    id: &str,
    name: &str,
) -> Result<CatSkinConfig, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 24 {
        return Err("A skin name has 1 to 24 characters.".to_string());
    }
    let id = sanitize_cat_id(id);
    let name = unique_name(name, customs, Some(&id));
    let cat = customs
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("No custom skin '{id}'."))?;
    cat.name = name;
    Ok(cat.clone())
}

/// Deletes the custom skin `id`. If `settings` named it, the cat goes back to the tuxedo coat.
pub fn delete_custom(
    customs: &mut Vec<CatSkinConfig>,
    settings: &mut AppSettings,
    id: &str,
) -> Result<(), String> {
    let id = sanitize_cat_id(id);
    let before = customs.len();
    customs.retain(|c| c.id != id);
    if customs.len() == before {
        return Err(format!("No custom skin '{id}'. Built-in skins and coats cannot be deleted."));
    }
    if settings.cat_breed == id {
        settings.cat_breed = "black".to_string();
        if settings.coat_3d == COAT_SKIN {
            settings.coat_3d = crate::config::default_coat_3d();
        }
    }
    Ok(())
}

pub fn cat_exists(id: &str) -> bool {
    let clean = sanitize_cat_id(id);
    all_cats().iter().any(|c| c.id == clean)
}
