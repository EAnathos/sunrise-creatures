//! The series' keys, all registered by the library: Controls lists a mod's keys under its own title, so the series'
//! show under the library's alone, with no category of their own. A mod's key is registered only when the mod is
//! loaded, and the mod reads it as the library's (`consume_click(keys::MOD_ID, ...)`).
use mod_api::{KeyRegistration, Registrar, RegistrationContext};

/// The mod the keys belong to, for `ClientHost::consume_click`, `is_down` and `mod_key`.
pub const MOD_ID: &str = "creature";

/// The whistle (`crate::whistle`).
pub const WHISTLE: &str = "key.creature.whistle";
/// The Vulture's talons, with the Vulture loaded.
pub const TALONS: &str = "key.vulture.talons";

/// Each key: its id (its label's translation key too), its default, and the mod that needs it (none: always).
const KEYS: [(&str, &str, Option<&str>); 2] = [
    (WHISTLE, "key.keyboard.g", None),
    (TALONS, "key.keyboard.r", Some("vulture")),
];

/// From the library's `register`.
pub fn declare(r: &mut dyn Registrar, cx: &RegistrationContext) {
    for (id, key, needs) in KEYS {
        if needs.is_none_or(|m| cx.mods().get(m).is_some()) {
            r.register_key_mapping(KeyRegistration::new(id, key).label(id));
        }
    }
}
