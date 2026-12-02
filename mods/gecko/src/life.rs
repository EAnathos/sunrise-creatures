//! What a gecko does (SPECS §2, §3), by hand (the library's `body`), from the server tick. Its climbing is the
//! library's wall climber (`creature::creep`), its following and breeding the library's (`friend::Follow`,
//! `growth::Mate`); what a behaviour can't do itself (eat an item, befriend, teach a fact) it queues as an `Action`,
//! which the mod's tick applies (`crate::act`).
//!
//! In priority order: `Upkeep` (no fall damage, its chirps at night), `Stay` (sat where its friend told it, holding on
//! to a wall or a ceiling), breeding (the library's `Mate`), following its friend (the library's `Follow`), `Eat` (a
//! spider eye on the ground), `Hunt` (an insect or a worm, the library's prey), and its crawl, over tops, up walls and
//! across ceilings (the library's wall climber), at night. The behaviours that walk it take it down off a wall first
//! (`Down`).
use std::sync::Mutex;

use creature::body::{Behaviour, Body, World};
use creature::creep::Creeping;
use creature::friend::Following;
use creature::state::EntityMap;
use creature::sync::Locked;

use crate::{BREEDING, CHIRP, GAP};

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// Eats the item (entity id) on the ground, thrown by `thrower` (an entity id), who may befriend it.
    Eat {
        gecko: u32,
        item: u32,
        thrower: Option<u32>,
    },
    /// It caught its prey: the players near learn that it hunts.
    Caught { gecko: u32 },
}

static ACTIONS: Mutex<Vec<Action>> = Mutex::new(Vec::new());

fn queue(action: Action) {
    ACTIONS.locked().push(action);
}

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    std::mem::take(&mut *ACTIONS.locked())
}

/// What the mod's tick finds around each gecko (every 10 ticks): the nearest spider eye on the ground.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    pub food: Option<creature::food::Found>,
}

static AROUND: EntityMap<Around> = EntityMap::new();

pub(crate) fn set_around(id: u32, around: Around) {
    AROUND.locked().insert(id, around);
}

fn around(id: u32) -> Around {
    AROUND.locked().get(&id).cloned().unwrap_or_default()
}

/// The food it takes from the ground, which befriends it (SPECS §3).
pub(crate) const FOOD: &str = "minecraft:spider_eye";

/// Its crawl (SPECS §2, the library's wall climber): slow, short crawls between pauses, about where it is, day and
/// night.
pub(crate) static CREEPING: Creeping = Creeping {
    speed: 0.035,
    climb: 0.03,
    crawl: (60, 200),
    pause: (40, 160),
    wander: 6.0,
    area: |_, _| Vec::new(),
    may: |_, _| true,
    rustle: None,
    ..Creeping::DEFAULT
};

/// Following its friend on foot (SPECS §3, the library's `Follow`): past 5 blocks it goes to them, stops within 2, comes
/// to them past 24.
pub(crate) static FOLLOWING: Following = Following {
    follow: 5.0,
    near: 2.0,
    teleport: 24.0,
    speed: 1.3,
    ..Following::DEFAULT
};

/// The behaviours, in priority order.
pub(crate) fn behaviours() -> Vec<Box<dyn Behaviour>> {
    vec![
        Box::new(Upkeep),
        Box::new(Stay),
        Box::new(Down(Box::new(creature::growth::Mate::new(&BREEDING)))),
        Box::new(Down(Box::new(creature::friend::Follow::new(&FOLLOWING)))),
        Box::new(Eat::default()),
        Box::new(Hunt::default()),
        Box::new(creature::creep::Creep::wall_climber(&CREEPING, GAP)),
    ]
}

fn chance(m: &mut Body, one_in: i32) -> bool {
    m.random.next_int_bound(one_in) == Some(0)
}

/// A behaviour that walks it, taking it down off a wall or a ceiling first.
struct Down(Box<dyn Behaviour>);

impl std::fmt::Debug for Down {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Down")
    }
}

impl Behaviour for Down {
    fn claims(&self) -> bool {
        self.0.claims()
    }
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        self.0.can_use(m, cx)
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        creature::creep::let_go_body(m);
        self.0.tick(m, cx);
    }
    fn stop(&mut self, m: &mut Body, cx: &World<'_>) {
        self.0.stop(m, cx);
    }
}

/// Every tick: no fall damage (it climbs), a chirp now and then at night.
#[derive(Debug)]
struct Upkeep;

impl Behaviour for Upkeep {
    fn claims(&self) -> bool {
        false
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        m.fall_distance = 0.0;
        if !cx.daylight && chance(m, 1200) {
            let pitch = 0.9 + m.random.next_float() * 0.2;
            creature::sounds::queue(m.id, CHIRP, 0.6, pitch);
        }
    }
}

/// Told to sit: it keeps still where it is, holding on to a wall or a ceiling it is on.
#[derive(Debug)]
struct Stay;

impl Behaviour for Stay {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        creature::friend::of(m.id).is_some_and(|f| f.sitting())
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        m.stop_walking = true;
        if !creature::creep::hold_on_wall(m, cx, GAP) {
            m.velocity.x = 0.0;
            m.velocity.z = 0.0;
        }
    }
}

/// How near it takes a spider eye (blocks), and how long it tries for one (ticks).
const BITE: f64 = 0.8;
const EAT_FOR: i32 = 300;

/// A spider eye on the ground (SPECS §3): it goes down to it and eats it; one thrown by a player may befriend a wild
/// one (`crate::act`).
#[derive(Debug, Default)]
struct Eat {
    ticks: i32,
}

impl Behaviour for Eat {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        let on = around(m.id).food.is_some() && self.ticks < EAT_FOR;
        if !on {
            self.ticks = 0;
        }
        on
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let _ = cx;
        self.ticks += 1;
        creature::creep::let_go_body(m);
        let Some(food) = around(m.id).food else {
            return;
        };
        if creature::body::distance(m.position.array(), food.at) < BITE {
            queue(Action::Eat {
                gecko: m.id,
                item: food.item,
                thrower: food.thrower,
            });
            AROUND.locked().entry(m.id).or_default().food = None;
            self.ticks = 0;
            m.stop_walking = true;
            return;
        }
        if self.ticks % 10 == 1 {
            m.walk_to = Some((food.at, 1.2));
        }
    }
}

/// How near its prey it is when the prey is gone for it to have caught it (blocks).
const CAUGHT: f64 = 2.0;

/// Hunting (SPECS §2), its prey from the library (`creature::prey::quarry`, when an insect's or the worms' mod is
/// installed): it goes for it while it is down (not a flier in the air); the library's prey eats it once it reaches
/// it, and the players near learn that it hunts.
#[derive(Debug, Default)]
struct Hunt {
    /// The prey it goes for and where it was last.
    prey: Option<(u32, [f64; 3])>,
    ticks: i32,
}

impl Behaviour for Hunt {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let host = cx.host();
        let quarry = creature::prey::quarry(m.id)
            .filter(|q| !creature::flutter::flying(*q))
            .and_then(|q| Some((q, host.entity(q)?.position(host)?)));
        if quarry.is_none()
            && let Some((prey, at)) = self.prey.take()
            && host.entity(prey).is_none()
            && creature::body::distance(at, m.position.array()) < CAUGHT
        {
            queue(Action::Caught { gecko: m.id });
        }
        if let Some(q) = quarry {
            self.prey = Some(q);
        }
        quarry.is_some()
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        creature::creep::let_go_body(m);
        let Some((_, at)) = self.prey else {
            return;
        };
        self.ticks -= 1;
        if self.ticks <= 0 {
            self.ticks = 10;
            m.walk_to = Some((at, 1.4));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_taken_once() {
        queue(Action::Caught { gecko: 3 });
        assert_eq!(actions(), vec![Action::Caught { gecko: 3 }]);
        assert!(actions().is_empty());
    }
}
