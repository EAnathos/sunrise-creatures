//! Hunting vanilla animals (SPECS §3.7): a wild, grown creature, hungry, takes the nearest of its prey near it as its
//! target (the library's `anger`, which its mod's behaviour goes for: the crocodile's bite, the snow leopard's
//! stalking and pounce); a catch keeps it fed a while, and it hunts again once hungry. Users: the Crocodile, the Snow
//! Leopard. (Our creatures as prey of vanilla's hunters are `crate::prey`.)
//!
//! Single player: the hooks and the behaviours share the mob's id (as the rest of the series).
use mod_api::ServerHost;

use crate::state::EntityMap;

/// How a creature hunts, as its mod gives it: its prey (entity types), how far around it sees them (blocks across, and
/// up and down), how long a catch keeps it fed (ticks: the first to the second), and how often it looks (ticks).
#[derive(Clone, Copy, Debug)]
pub struct Hunting {
    pub prey: &'static [&'static str],
    pub range: f64,
    pub height: f64,
    pub fed_for: (i32, i32),
    pub every: i32,
}

impl Hunting {
    /// Its neutral values, for a mod's literal to end with (`..Hunting::DEFAULT`).
    pub const DEFAULT: Hunting = Hunting {
        prey: &[],
        range: 10.0,
        height: 3.0,
        fed_for: (4_800, 9_600),
        every: 20,
    };
}

/// How long each hunter stays fed (ticks); hungry at 0.
static FED: EntityMap<i32> = EntityMap::new();

/// From the mod's tick, every tick: creature `id` (wild, grown, with no target), hungry, looks every `how.every` ticks
/// for the nearest of its prey within reach, and takes it as its target (`anger::provoke`). Fed, it grows hungry.
pub fn tick(host: &mut dyn ServerHost, id: u32, how: &Hunting) {
    let age = host.entity(id).and_then(|e| e.tick_count(&*host)).unwrap_or(0);
    if (age + id as i32) % how.every != 0 {
        return;
    }
    if crate::friend::of(id).is_some() || crate::growth::is_young(id) || crate::anger::target(id).is_some() {
        return;
    }
    let fed = FED.get_or_default(id);
    if fed > 0 {
        FED.set(id, fed - how.every);
        return;
    }
    let Some(e) = host.entity(id) else {
        return;
    };
    let (Some(at), Some(level)) = (e.position(&*host), e.level(&*host)) else {
        return;
    };
    let (r, h) = (how.range, how.height);
    let prey = level
        .entities_in(
            &*host,
            [at[0] - r, at[1] - h, at[2] - r],
            [at[0] + r, at[1] + h, at[2] + r],
        )
        .unwrap_or_default()
        .into_iter()
        .filter(|p| {
            p.kind(&*host)
                .is_some_and(|k| how.prey.contains(&k.id(&*host).as_str()))
        })
        .filter_map(|p| Some((p.id(), crate::body::distance(p.position(&*host)?, at))))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((target, _)) = prey {
        crate::anger::provoke(id, target);
    }
}

/// From the mod, as hunter `id` strikes `target`: when it is one of its prey (not a player, nor what hit it), it is
/// fed a while, rolled from its age. Whether it was its prey (the mod teaches its "hunts" fact).
pub fn caught(host: &dyn ServerHost, id: u32, target: u32, how: &Hunting) -> bool {
    let prey = host
        .entity(target)
        .and_then(|t| t.kind(host))
        .is_some_and(|k| how.prey.contains(&k.id(host).as_str()));
    if !prey {
        return false;
    }
    let age = host.entity(id).and_then(|e| e.tick_count(host)).unwrap_or(0) as u32;
    FED.set(id, fed_roll(how.fed_for, age));
    true
}

/// A while fed, between `fed_for`'s two, from `seed`.
fn fed_roll(fed_for: (i32, i32), seed: u32) -> i32 {
    let span = (fed_for.1 - fed_for.0).max(1) as u32;
    fed_for.0 + (seed.wrapping_mul(0x9E37_79B9) % span) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catch_feeds_it_a_while_within_its_range() {
        for seed in [0, 1, 77, 12_345, u32::MAX] {
            let fed = fed_roll((4_800, 9_600), seed);
            assert!((4_800..9_600).contains(&fed));
        }
    }
}
