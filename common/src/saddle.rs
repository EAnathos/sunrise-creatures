//! A saddle (SPECS §6.1): what makes a befriended creature rideable, fitted by its friend's right-click with a vanilla
//! saddle (`fit`), dropped when it dies (`died`). Users: the Aether-Maw. The Vulture and the Elephant keep their own
//! gear for now (the vulture's state, the elephant's blanket and chests), to move here with the Zebra.
//!
//! It is saved on the creature (`creature:saddle`), read the first time its tick sees it (`tick`), and kept here by its
//! id for the drawing (single player: the renderer reads it).
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, Hand, Holder, PlayerRef, Registrar, ServerHost, Tag,
};

use crate::state::EntityMap;

/// The item fitted.
pub const SADDLE: &str = "minecraft:saddle";

static SADDLED: AttachmentType<bool> = AttachmentType {
    namespace: "creature",
    name: "saddle",
    default: || false,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

/// Each creature's saddle, once read.
static KNOWN: EntityMap<bool> = EntityMap::new();

/// From the library's `register`: the saddle's attachment is declared.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let _ = r.register_attachment_type("creature:saddle", false);
}

fn encode(saddled: &bool) -> Result<Compound, AttachmentError> {
    Ok([("Saddle".into(), Tag::Byte(i8::from(*saddled)))].into())
}

fn decode(c: &Compound) -> Result<bool, AttachmentError> {
    Ok(matches!(c.get(&"Saddle".into()), Some(Tag::Byte(1))))
}

/// Whether creature `id` wears a saddle (none until read).
pub fn on(id: u32) -> bool {
    KNOWN.get_or_default(id)
}

/// From the mod's tick: its saddle read the first time.
pub fn tick(host: &mut dyn ServerHost, id: u32) {
    if KNOWN.locked().contains_key(&id) {
        return;
    }
    // Not readable yet (its first tick after loading): next tick.
    if let Ok(saved) = SADDLED.get_existing(host, Holder::Entity(id)) {
        KNOWN.set(id, saved.unwrap_or(false));
    }
}

fn set(host: &mut dyn ServerHost, id: u32, saddled: bool) {
    KNOWN.set(id, saddled);
    let _ = SADDLED.set(host, Holder::Entity(id), saddled);
}

/// From the mod's `entity_interact`, on the server: `player` holding a saddle in `hand` fits it on creature `id` when
/// it has none (one used up, but in creative), with vanilla's sound. Whether it was fitted. Who may fit one (its
/// friend, a grown one) is the mod's to check.
pub fn fit(host: &mut dyn ServerHost, id: u32, player: PlayerRef, hand: Hand) -> bool {
    if on(id) || !crate::hand::held(&*host, player, hand).is_some_and(|s| crate::hand::is(&*host, &s, SADDLE)) {
        return false;
    }
    crate::hand::use_one(host, player, hand);
    set(host, id, true);
    crate::sounds::queue(id, "minecraft:entity.horse.saddle", 1.0, 0.8);
    true
}

/// From the mod's `living_death`: its saddle drops.
pub fn died(host: &mut dyn ServerHost, id: u32) {
    if !on(id) {
        return;
    }
    let Some(e) = host.entity(id) else {
        return;
    };
    let (Some(at), Some(level)) = (e.position(&*host), e.level(&*host)) else {
        return;
    };
    if let Some(stack) = crate::hand::stack(&*host, SADDLE, 1) {
        crate::hand::drop_stack(host, level, [at[0], at[1] + 1.0, at[2]], stack);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saddle_is_saved_and_read_back() {
        assert!(decode(&encode(&true).unwrap()).unwrap());
        assert!(!decode(&encode(&false).unwrap()).unwrap());
    }
}
