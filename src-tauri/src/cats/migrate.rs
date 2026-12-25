//! Turns what older builds saved into custom skins.

use super::store::{unique_id, unique_name};
use super::{builtin_cats, load_custom_cats, save_custom_cats, CatSkinConfig};
use crate::config::{AppSettings, COAT_SKIN};

/// The built-in cats' names until 2026-12-11, when they were in Chinese, and their English names.
const OLD_BUILTIN_NAMES: [(&str, &str); 7] = [
    ("小黑猫", "Black Cat"),
    ("布偶猫", "Ragdoll"),
    ("大橘猫", "Orange Tabby"),
    ("三花猫", "Calico"),
    ("奶牛猫", "Tuxedo"),
    ("暹罗猫", "Siamese"),
    ("白手套黑猫", "Black Mittens"),
];

/// Turns what older builds saved into custom skins; true when anything changed. Built-in overrides
/// (a `cats.json` entry with a built-in's id) get the id `<id>-custom`, and every coat in
/// `settings.coat_3d_colors` becomes a skin "<coat name> (custom)" based on that coat. A skin still
/// named with a built-in's old Chinese name becomes "<English name> (custom)". What showed keeps
/// showing. Running it again changes nothing.
pub fn migrate(customs: &mut Vec<CatSkinConfig>, settings: &mut AppSettings) -> bool {
    let mut renamed = false;
    for i in 0..customs.len() {
        if let Some((_, en)) = OLD_BUILTIN_NAMES.iter().find(|(zh, _)| customs[i].name.trim() == *zh) {
            let name = unique_name(&format!("{en} (custom)"), customs, Some(&customs[i].id));
            customs[i].name = name;
            renamed = true;
        }
    }
    let builtin_ids: Vec<String> = builtin_cats().into_iter().map(|c| c.id).collect();
    let overrides: Vec<usize> =
        (0..customs.len()).filter(|&i| builtin_ids.contains(&customs[i].id)).collect();
    if overrides.is_empty() && settings.coat_3d_colors.is_empty() {
        return renamed;
    }
    // The name tag moves to NAME_TAG_KEY on the TS side by looking up catBreed, which may change below.
    let tags = &mut settings.cat_name_tags;
    if !tags.contains_key(crate::config::NAME_TAG_KEY) {
        if let Some(tag) = tags.get(&settings.cat_breed).cloned() {
            tags.insert(crate::config::NAME_TAG_KEY.to_string(), tag);
        }
    }
    for i in overrides {
        let old = customs[i].id.clone();
        let new_id = unique_id(&format!("{old}-custom"), customs);
        customs[i].id = new_id.clone();
        if settings.cat_breed == old {
            settings.cat_breed = new_id;
        }
    }
    for (coat, colors) in std::mem::take(&mut settings.coat_3d_colors) {
        let name = format!("{} (custom)", crate::config::coat_3d_english_name(&coat));
        let mut cat = builtin_cats().remove(0);
        cat.name = unique_name(&name, customs, None);
        cat.id = unique_id(&cat.name, customs);
        cat.emoji = None;
        cat.builtin = false;
        cat.coat3d = Some(coat.clone());
        cat.coat3d_colors = Some(colors);
        if settings.coat_3d == coat {
            settings.coat_3d = COAT_SKIN.to_string();
            settings.cat_breed = cat.id.clone();
        }
        customs.push(cat);
    }
    true
}

/// `migrate` on `cats.json`, run once at startup; true when `settings` changed (the caller saves them).
pub fn migrate_custom_skins(settings: &mut AppSettings) -> bool {
    let mut customs = load_custom_cats();
    let mut migrated = settings.clone();
    if !migrate(&mut customs, &mut migrated) {
        return false;
    }
    if let Err(e) = save_custom_cats(&customs) {
        eprintln!("[cats] custom skin migration not saved: {e}");
        return false;
    }
    *settings = migrated;
    true
}
