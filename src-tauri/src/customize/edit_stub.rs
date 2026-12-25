//! Editing a look is part of CatTyping+ (K112); without the `plus` feature every edit is refused.
use super::*;

fn locked<T>() -> Result<T, String> {
    Err("locked".into())
}

pub(super) fn patched(_customs: &[CatSkinConfig], _s: &AppSettings, _patch: &CustomizePatch) -> Result<CatSkinConfig, String> {
    locked()
}

pub(super) fn save_patch(_customs: &mut Vec<CatSkinConfig>, _s: &mut AppSettings, _patch: &CustomizePatch) -> Result<(), String> {
    locked()
}

pub(super) fn add_look(_customs: &mut Vec<CatSkinConfig>, _s: &mut AppSettings, _code: &str) -> Result<bool, String> {
    locked()
}

pub(super) fn drop_added(_customs: &mut Vec<CatSkinConfig>, _s: &mut AppSettings, _added: &str, _skin_id: Option<&str>, _coat: Option<&str>) -> Result<(), String> {
    locked()
}

pub(super) fn code_of(_cat: &CatSkinConfig) -> Option<String> {
    None
}
