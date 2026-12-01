//! What a toucan does (SPECS §2, §3), by hand (the library's `body`), from the server tick. Its perching, flits, hops
//! and flights are the library's (`creature::perch`, `creature::flight`); what a behaviour can't do itself (eat an
//! item, befriend) it queues as an `Action`, which the mod's tick applies (`crate::act`).
//!
//! In priority order: `Upkeep` (no fall damage, its rest, its calls), `Stay` (sat, still, until told to follow), the
//! library's `Flee` from a monster, following its friend (the library's `Follow`, as `FOLLOWING` says), the library's
//! `Eat` (a melon slice on the ground), its `Flee` from a player, its `Flit` (a short flight to the leaves of a nearby
//! tree, or down when it finds itself in the air), its `Hop` (about the branches).
use std::sync::Mutex;

use creature::body::{Behaviour, Body, World};
use creature::flight::Following;
use creature::perch::{Perching, Threat};
use creature::state::EntityMap;
use creature::sync::Locked;

use crate::{CALL, WINGS};

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// Eats the item (entity id) on the ground, thrown by `thrower` (an entity id), who may befriend it.
    Eat {
        toucan: u32,
        item: u32,
        thrower: Option<u32>,
    },
}

static ACTIONS: Mutex<Vec<Action>> = Mutex::new(Vec::new());

fn queue(action: Action) {
    ACTIONS.locked().push(action);
}

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    std::mem::take(&mut *ACTIONS.locked())
}

/// What the mod's tick finds around each toucan (every 10 ticks): the nearest melon slice on the ground, the nearest
/// monster.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    pub food: Option<creature::food::Found>,
    pub monster: Option<[f64; 3]>,
}

static AROUND: EntityMap<Around> = EntityMap::new();

pub(crate) fn set_around(id: u32, around: Around) {
    AROUND.locked().insert(id, around);
}

fn around(id: u32) -> Around {
    AROUND.locked().get(&id).cloned().unwrap_or_default()
}

/// How it perches (SPECS §2, the library's `creature::perch`): rests 5 to 10 seconds after a flight, flits 5 to 14
/// blocks to the leaves of another tree, flees 8 to 16 blocks from a player within 6 (3 sneaking), hops about.
pub(crate) static PERCHING: Perching = Perching {
    wings: &WINGS,
    rest: (100, 200),
    flit_one_in: 40,
    flit_to: (5.0, 14.0),
    flee_to: (8.0, 16.0),
    near: 6.0,
    sneaking_near: 3.0,
    sprinting_near: 6.0,
    hop_every: (30, 100),
    hop_across: 0.18,
    hop_up: 0.36,
    look_one_in: 25,
    look_about: 70.0,
    over: 1.5,
    middle: 0.6,
    likes: |name| name.ends_with("leaves"),
    ..Perching::DEFAULT
};

/// The food it takes from the ground, which tames it (SPECS §3).
pub(crate) const FOOD: &str = "minecraft:melon_slice";

/// The behaviours, in priority order.
pub(crate) fn behaviours() -> Vec<Box<dyn Behaviour>> {
    vec![
        Box::new(Upkeep),
        Box::new(Stay),
        Box::new(creature::perch::Flee::new(
            &PERCHING,
            Threat::Found(|id| around(id).monster),
        )),
        Box::new(creature::flight::Follow::new(&FOLLOWING, &WINGS)),
        Box::new(creature::perch::Eat::new(&PERCHING, |id| around(id).food, bite)),
        Box::new(creature::perch::Flee::new(&PERCHING, Threat::Players)),
        Box::new(creature::perch::Flit::new(&PERCHING)),
        Box::new(creature::perch::Hop::new(&PERCHING)),
    ]
}

fn chance(m: &mut Body, one_in: i32) -> bool {
    m.random.next_int_bound(one_in) == Some(0)
}

/// Every tick: no fall damage (it flies), its rest counting down (the library's), its croaking call now and then by
/// day.
#[derive(Debug)]
struct Upkeep;

impl Behaviour for Upkeep {
    fn claims(&self) -> bool {
        false
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        creature::perch::upkeep(m);
        if cx.daylight && chance(m, 600) {
            let pitch = 0.9 + m.random.next_float() * 0.2;
            creature::sounds::queue(m.id, CALL, 1.0, pitch);
        }
    }
}

/// Following its friend (SPECS §3), the library's `creature::flight::Follow`: past 6 blocks it flies to them, 2 blocks
/// over their head, lands within 3, comes to them past 24; not when told to stay.
pub(crate) static FOLLOWING: Following = Following {
    follow: 6.0,
    land: 3.0,
    teleport: 24.0,
    above: 2.0,
    may: |m, _| creature::friend::of(m.id).is_some_and(|f| f.following()),
    lands_on_water: false,
    ..Following::DEFAULT
};

/// Told to sit: it sits where it is (its drawing, `crate::sitting`) and keeps still, whatever comes near, until told
/// otherwise. Told to wander, it flits and hops about as a wild one does, unafraid of players.
#[derive(Debug)]
struct Stay;

impl Behaviour for Stay {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        creature::friend::of(m.id).is_some_and(|f| f.sitting())
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
        m.no_gravity = false;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
    }
}

/// At a melon slice (SPECS §3, the library's `Eat`): it eats it; one thrown by a player may tame it (`crate::act`).
fn bite(m: &mut Body, food: &creature::food::Found) {
    queue(Action::Eat {
        toucan: m.id,
        item: food.item,
        thrower: food.thrower,
    });
    AROUND.locked().entry(m.id).or_default().food = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_taken_once() {
        let eat = Action::Eat {
            toucan: 3,
            item: 4,
            thrower: None,
        };
        queue(eat.clone());
        assert_eq!(actions(), vec![eat]);
        assert!(actions().is_empty());
    }
}
