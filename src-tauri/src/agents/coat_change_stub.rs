//! Changing a coat's colours and layers is part of CatTyping+ (K112).
use super::*;

pub(super) fn change_coat(_customs: &mut Vec<CatSkinConfig>, _s: &mut AppSettings, _coat: Option<String>, _coat_id: String, _colors: Option<Fields>, _style: Option<Fields>) -> Result<bool, String> {
    Err("This needs CatTyping+, which is not in this build.".into())
}
