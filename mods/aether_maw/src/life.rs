//! What an Aether-Maw does (SPECS §2, §3, §4), by hand (the library's `body`), from the server tick. It never lands
//! on its own: always in the air, on the library's flight (`creature::flight`). What a behaviour can't do itself (bite,
//! eat an item, roar, teach a fact) it queues as an `Action`, which the mod's tick applies (`crate::act`).
//!
//! In priority order: the library's `Ridden` (its rider steers it), `Fight` (whoever hit it, the library's `anger`:
//! it flies at them, hovers before them, its three jaws open, and bites), the library's `Mate` (flying to its partner),
//! `Eat` (a chorus fruit on the ground: it hovers over it and eats it), `Stay` (befriended and told to sit: it hovers
//! where it was told), `Graze` (now and then, hungry, it hovers by a chorus plant and eats its fruit) and `Roam`
//! (always: from one point to the next at random over the End's islands, or by its friend); `Upkeep` watches every tick (no fall damage,
//! never into the void, its calls).
use creature::body::{Behaviour, Body, World};
use creature::flight::{Controls, Flight, heading_of};
use creature::queue::Queue;
use creature::state::EntityMap;

use crate::WINGS;

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// It roars, its three jaws opening (the players near learn of its bloom).
    Roar { maw: u32 },
    /// It bites `target` (an entity id).
    Bite { maw: u32, target: u32 },
    /// It eats one chorus fruit of the item entity `item`, thrown by `thrower` (an entity id) if anyone threw it.
    Eat { maw: u32, item: u32, thrower: Option<u32> },
    /// It eats the fruit of a chorus plant (the plant left as it is).
    Graze { maw: u32 },
    /// A tick of its dragon's breath, ahead of it the way `yaw` faces (degrees): its first (`first`, its sound), one
    /// that hurts what is in it (`hurts`), or only its cloud.
    Breath {
        maw: u32,
        yaw: f32,
        first: bool,
        hurts: bool,
    },
}

static ACTIONS: Queue<Action> = Queue::new();

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    ACTIONS.take()
}

/// The nearest chorus fruit on the ground near each one, found by the mod's tick (`creature::food`).
static FOOD: EntityMap<creature::food::Found> = EntityMap::new();

pub(crate) fn set_food(id: u32, food: Option<creature::food::Found>) {
    match food {
        Some(f) => {
            FOOD.locked().insert(id, f);
        }
        None => {
            FOOD.locked().remove(&id);
        }
    }
}

fn food(id: u32) -> Option<creature::food::Found> {
    FOOD.locked().get(&id).cloned()
}

/// For its drawing (single player: the renderer reads them by id): the ticks left of its three jaws open wide
/// (fighting, roaring ridden), and of a bite at a chorus plant.
static BLOOM: EntityMap<i32> = EntityMap::new();
static NIBBLE: EntityMap<i32> = EntityMap::new();

pub(crate) fn blooming(id: u32) -> bool {
    BLOOM.get_or_default(id) > 0
}

pub(crate) fn nibbling(id: u32) -> bool {
    NIBBLE.get_or_default(id) > 0
}

/// Its jaws open for `ticks` more (a fight sets it every tick it lasts).
fn bloom(id: u32, ticks: i32) {
    BLOOM.set(id, ticks);
}

/// Each one's breath: the ticks left of it and of the rest after it (breathing while more than `BREATH_REST` are left).
static BREATH: EntityMap<i32> = EntityMap::new();
/// How long its breath lasts and its rest after it (ticks); every how many ticks its cloud is drawn and it hurts.
const BREATH_FOR: i32 = 60;
const BREATH_REST: i32 = 40;
const BREATH_DRAWN_EVERY: i32 = 2;
const BREATH_HURTS_EVERY: i32 = 10;

/// The dragon's breath (SPECS §2), when its last one and its rest are over: three seconds of breath, its three jaws
/// open (`Upkeep` breathes it, tick by tick, the way it faces).
fn breathe(m: &Body) {
    if BREATH.get_or_default(m.id) > 0 {
        return;
    }
    BREATH.set(m.id, BREATH_FOR + BREATH_REST);
}

/// Whether one is breathing: its `Action::Breath` this tick, if any (`left` ticks of its breath and rest to go).
fn breath_tick(id: u32, yaw: f32, left: i32) -> Option<Action> {
    let into = BREATH_FOR + BREATH_REST - left;
    (left > BREATH_REST && into % BREATH_DRAWN_EVERY == 0).then_some(Action::Breath {
        maw: id,
        yaw,
        first: into == 0,
        hurts: into % BREATH_HURTS_EVERY == 0,
    })
}

/// Ridden, the special ability key (the library's `ride`): the dragon's breath.
pub(crate) fn ridden_breath(m: &Body, _: &World<'_>) {
    breathe(m);
}

/// Below this height (blocks) it climbs back, whatever it was doing: the End's void is under its islands.
const LOWEST: f64 = 40.0;
/// How fast it climbs out of the void's reach (blocks a tick).
const CLIMB: f64 = 0.35;
/// Its call, a low cry now and then (one chance in this many ticks).
const CALL_ONE_IN: i32 = 600;

/// Every tick (claiming nothing): no fall damage (it flies), never into the void (but ridden: its rider steers), its
/// calls now and then, its breath tick by tick, a bloom and a bite wearing off.
#[derive(Debug)]
pub(crate) struct Upkeep;

impl Behaviour for Upkeep {
    fn claims(&self) -> bool {
        false
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        m.fall_distance = 0.0;
        if m.position.y < LOWEST && !m.on_ground && creature::ride::of(m.id).is_none() {
            m.no_gravity = true;
            m.velocity.y = m.velocity.y.max(CLIMB);
        }
        if m.chance(CALL_ONE_IN) {
            let pitch = 0.6 + m.random.next_float() * 0.15;
            creature::sounds::queue(m.id, crate::CALL, 1.2, pitch);
        }
        let left = BREATH.get_or_default(m.id);
        if left > BREATH_REST {
            bloom(m.id, 2);
        }
        if let Some(action) = breath_tick(m.id, m.yaw, left) {
            ACTIONS.push(action);
        }
        for map in [&BLOOM, &NIBBLE, &BREATH] {
            let left = map.get_or_default(m.id);
            if left > 0 {
                map.set(m.id, left - 1);
            }
        }
    }
}

/// Fighting (SPECS §2): its target's distance (blocks between their middles) within which it hovers before it rather
/// than flying at it, bites, and opens its jaws; it bites every `BITE_EVERY` ticks and lets its target go past
/// `GIVE_UP` blocks. It hovers `STAND` blocks off its target, its head (well before its middle) over them. Out of
/// reach but near, one chance in `BREATHES_ONE_IN` a tick it breathes at them.
const HOVER_FROM: f64 = 7.0;
const REACH: f64 = 3.6;
const BLOOM_FROM: f64 = 8.0;
const BITE_EVERY: i32 = 30;
const GIVE_UP: f64 = 24.0;
const STAND: f64 = 2.6;
const BREATHES_ONE_IN: i32 = 40;

// It hovers before its target close enough to bite, and its jaws open before it is in reach: checked as it builds.
const _: () = assert!(STAND < REACH && REACH < HOVER_FROM && HOVER_FROM < BLOOM_FROM && BLOOM_FROM < GIVE_UP);

/// Hit (SPECS §2, the library's `anger`): it flies at whoever hit it, hovers before them with its three jaws open (a
/// roar as they open) and bites, breathing the dragon's breath at them now and then; it lets them go when they are
/// dead or far, and never fights its friend.
#[derive(Debug, Default)]
pub(crate) struct Fight {
    flight: Flight,
    cooldown: i32,
    roared: bool,
    on: bool,
}

impl Behaviour for Fight {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let target = creature::anger::pursued(m, cx, GIVE_UP);
        let friend = creature::friend::of(m.id);
        if let Some((who, _)) = target
            && friend.is_some_and(|f| cx.player.as_ref().is_some_and(|p| p.entity_id == who && f.is(p.uuid)))
        {
            creature::anger::forget(m.id);
            return false;
        }
        let on = target.is_some();
        if on && !self.on {
            self.flight = Flight::default();
            self.roared = false;
        }
        self.on = on;
        on
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        self.on = false;
        bloom(m.id, 0);
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some((who, t)) = creature::anger::pursued(m, cx, GIVE_UP) else {
            return;
        };
        let away = creature::body::distance(m.position.array(), t);
        if away < BLOOM_FROM {
            bloom(m.id, 2);
            if !self.roared {
                ACTIONS.push(Action::Roar { maw: m.id });
                self.roared = true;
            }
        }
        self.cooldown -= 1;
        let yaw = heading_of(t[0] - m.position.x, t[2] - m.position.z);
        if away < HOVER_FROM {
            // Before them, `STAND` blocks off on its own side, a little above their feet.
            let (dx, dz) = (m.position.x - t[0], m.position.z - t[2]);
            let n = dx.hypot(dz).max(0.01);
            let at = [t[0] + dx / n * STAND, t[1] + 0.3, t[2] + dz / n * STAND];
            self.flight.hover(m, at, yaw, &WINGS);
            if away < REACH && self.cooldown <= 0 {
                ACTIONS.push(Action::Bite { maw: m.id, target: who });
                self.cooldown = BITE_EVERY;
            } else if away >= REACH && m.chance(BREATHES_ONE_IN) {
                breathe(m);
            }
        } else {
            self.flight.fly_to(m, [t[0], t[1] + 1.0, t[2]], &WINGS);
        }
    }
}

/// How near (blocks, its middle to the fruit) it eats a chorus fruit: its head reaches well before its middle.
const EATS_WITHIN: f64 = 2.8;
/// How long it tries to reach one (ticks) before giving it up a while.
const EAT_FOR: i32 = 400;

/// Hovering in to eat at `at` (a fruit, a plant's top): its middle a little short of it, its head over it.
fn hover_by(flight: &mut Flight, m: &mut Body, at: [f64; 3]) {
    let yaw = heading_of(at[0] - m.position.x, at[2] - m.position.z);
    let (dx, dz) = (m.position.x - at[0], m.position.z - at[2]);
    let n = dx.hypot(dz).max(0.01);
    let k = (EATS_WITHIN * 0.6).min(n);
    flight.hover(m, [at[0] + dx / n * k, at[1] + 0.4, at[2] + dz / n * k], yaw, &WINGS);
}

/// A chorus fruit on the ground (SPECS §2): it flies to it, hovers over it, its fins rippling fast, and eats it; one a
/// player threw may befriend it (SPECS §3, `crate::act`).
#[derive(Debug, Default)]
pub(crate) struct Eat {
    flight: Flight,
    ticks: i32,
    on: bool,
}

impl Behaviour for Eat {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        let on = food(m.id).is_some() && self.ticks < EAT_FOR;
        if on && !self.on {
            self.flight = Flight::default();
        }
        if !on && food(m.id).is_none() {
            self.ticks = 0;
        }
        self.on = on;
        on
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        self.ticks += 1;
        let Some(fruit) = food(m.id) else {
            return;
        };
        let at = fruit.at;
        let across = creature::body::flat_distance(m.position.array(), at);
        if across < EATS_WITHIN && (m.position.y - at[1]).abs() < 2.0 {
            ACTIONS.push(Action::Eat {
                maw: m.id,
                item: fruit.item,
                thrower: fruit.thrower,
            });
            set_food(m.id, None);
            self.ticks = 0;
            return;
        }
        if across < 8.0 {
            hover_by(&mut self.flight, m, at);
        } else {
            self.flight.fly_to(m, [at[0], at[1] + 3.0, at[2]], &WINGS);
        }
    }
}

/// Befriended and told to sit (SPECS §3): it never lands, so it hovers where it was told, its fins rippling.
#[derive(Debug, Default)]
pub(crate) struct Stay {
    flight: Flight,
    at: Option<[f64; 3]>,
}

impl Behaviour for Stay {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        let on = creature::friend::sits(m.id);
        if !on {
            self.at = None;
        } else if self.at.is_none() {
            self.flight = Flight::default();
            self.at = Some(m.position.array());
        }
        on
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        if let Some(at) = self.at {
            let yaw = m.yaw;
            self.flight.hover(m, at, yaw, &WINGS);
        }
    }
}

/// Free: wild, or its friend told it to wander (it lives as a wild one).
fn free(m: &Body) -> bool {
    creature::friend::of(m.id).is_none_or(|f| f.wandering())
}

/// Whether block `id` is a chorus plant's (its stem or its flower).
fn chorus(id: &str) -> bool {
    id == "minecraft:chorus_plant" || id == "minecraft:chorus_flower"
}

/// Grazing (SPECS §2): hungry every one to three minutes (ticks), it looks for a chorus plant within this many blocks
/// across (and this far above and below it), flies to it, hovers by its top and bites at its fruit this long (ticks);
/// it gives up after `GRAZE_FOR` ticks.
const HUNGRY_EVERY: (i32, i32) = (1200, 3600);
const GRAZE_RANGE: i32 = 16;
const GRAZE_UP: i32 = 8;
const GRAZE_DOWN: i32 = 40;
const BITES_FOR: i32 = 40;
const GRAZE_FOR: i32 = 600;

/// The top of a chorus plant near `m` (within `GRAZE_RANGE` blocks across), if any: the nearest of the columns looked
/// at, every other block across, the first block down from `GRAZE_UP` above it to `GRAZE_DOWN` below.
fn chorus_near(m: &Body, cx: &World<'_>) -> Option<[f64; 3]> {
    let (x0, y0, z0) = (
        m.position.x.floor() as i32,
        m.position.y.floor() as i32,
        m.position.z.floor() as i32,
    );
    let mut best: Option<([f64; 3], i32)> = None;
    for dx in (-GRAZE_RANGE..=GRAZE_RANGE).step_by(2) {
        for dz in (-GRAZE_RANGE..=GRAZE_RANGE).step_by(2) {
            let (x, z) = (x0 + dx, z0 + dz);
            let Some(y) = (y0 - GRAZE_DOWN..=y0 + GRAZE_UP)
                .rev()
                .find(|&y| !matches!(cx.block([x, y, z]).as_str(), "minecraft:air" | ""))
            else {
                continue;
            };
            if !chorus(&cx.block([x, y, z])) {
                continue;
            }
            let d = dx * dx + dz * dz;
            if best.is_none_or(|(_, b)| d < b) {
                best = Some(([f64::from(x) + 0.5, f64::from(y) + 1.0, f64::from(z) + 0.5], d));
            }
        }
    }
    best.map(|(at, _)| at)
}

/// The ticks until each one is hungry again.
static HUNGER: EntityMap<i32> = EntityMap::new();

/// Now and then, hungry (SPECS §2): free, it flies to the nearest chorus plant, hovers by its top and eats its fruit
/// (the plant left as it is). Its friend's following one keeps to its friend.
#[derive(Debug, Default)]
pub(crate) struct Graze {
    flight: Flight,
    plant: Option<[f64; 3]>,
    ticks: i32,
}

impl Behaviour for Graze {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if self.plant.is_some() {
            return true;
        }
        if !free(m) {
            return false;
        }
        let hunger = HUNGER.locked().get(&m.id).copied();
        let Some(left) = hunger else {
            let wait = m.random.between(HUNGRY_EVERY);
            HUNGER.set(m.id, wait);
            return false;
        };
        if left > 0 {
            HUNGER.set(m.id, left - 1);
            return false;
        }
        self.plant = chorus_near(m, cx);
        self.ticks = 0;
        self.flight = Flight::default();
        let wait = m.random.between(HUNGRY_EVERY);
        HUNGER.set(m.id, if self.plant.is_some() { wait } else { wait / 4 });
        self.plant.is_some()
    }
    fn stop(&mut self, _: &mut Body, _: &World<'_>) {
        self.plant = None;
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        let Some(at) = self.plant else {
            return;
        };
        self.ticks += 1;
        if self.ticks > GRAZE_FOR {
            self.plant = None;
            return;
        }
        let across = creature::body::flat_distance(m.position.array(), at);
        if across < EATS_WITHIN && (m.position.y - at[1]).abs() < 2.5 {
            hover_by(&mut self.flight, m, at);
            let left = NIBBLE.get_or_default(m.id);
            if left == 0 {
                NIBBLE.set(m.id, BITES_FOR);
            } else if left == 1 {
                ACTIONS.push(Action::Graze { maw: m.id });
                self.plant = None;
            }
            return;
        }
        if across < 8.0 {
            hover_by(&mut self.flight, m, at);
        } else {
            self.flight.fly_to(m, [at[0], at[1] + 3.0, at[2]], &WINGS);
        }
    }
}

/// Wandering (SPECS §2): how far off it picks its next point (blocks: the first, plus up to the second more), how
/// high over the ground (the same), how near it counts as there (blocks across) and how long it tries (ticks); its
/// height over the void, with no ground under it.
const ROAM: (f64, i32) = (16.0, 24);
const ROAM_HEIGHT: (f64, i32) = (6.0, 16);
const THERE: f64 = 6.0;
const ROAM_FOR: i32 = 500;
const OVER_THE_VOID: f64 = 70.0;
/// Following its friend: past `CHASE` blocks it flies straight to them, nearer it hovers `ESCORT` blocks off them on
/// its own side and `ESCORT_HEIGHT` above; past `TELEPORT` it comes to them at once.
const CHASE: f64 = 14.0;
const ESCORT: f64 = 5.0;
const ESCORT_HEIGHT: f64 = 3.5;
const TELEPORT: f64 = 48.0;
/// How far down from its height it looks for the ground.
const LAND_DEPTH: i32 = 64;

/// The height of the ground under `at` (the top of the first block down that isn't air, within `LAND_DEPTH`), if any.
fn ground_under(cx: &World<'_>, at: [f64; 3]) -> Option<f64> {
    let (x, y, z) = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
    (y - LAND_DEPTH..=y)
        .rev()
        .find(|&by| {
            !matches!(
                cx.block([x, by, z]).as_str(),
                "minecraft:air" | "minecraft:void_air" | ""
            )
        })
        .map(|by| f64::from(by + 1))
}

/// Flying, always (SPECS §2): free, it wanders from one point to the next, each picked at random some way off and at
/// its own height over the ground, over land rather than the void when there is land around; following its
/// friend, it flies to them and keeps by them, a little behind and above. It never lands.
#[derive(Debug, Default)]
pub(crate) struct Roam {
    flight: Flight,
    to: Option<[f64; 3]>,
    ticks: i32,
}

impl Roam {
    /// Its next point: some way off, a way with land under it tried first (eight ways), at its height over that land
    /// (over the void, at `OVER_THE_VOID` at least).
    fn pick(&mut self, m: &mut Body, cx: &World<'_>) {
        let far = ROAM.0 + f64::from(m.random.next_int_bound(ROAM.1 + 1).unwrap_or(0));
        let high = ROAM_HEIGHT.0 + f64::from(m.random.next_int_bound(ROAM_HEIGHT.1 + 1).unwrap_or(0));
        let start = f64::from(m.random.next_float()) * std::f64::consts::TAU;
        let point = |a: f64| {
            [
                m.position.x + a.cos() * far,
                m.position.y + 16.0,
                m.position.z + a.sin() * far,
            ]
        };
        let over_land = (0..8)
            .map(|k| point(start + f64::from(k) * std::f64::consts::FRAC_PI_4))
            .find_map(|p| ground_under(cx, p).map(|g| [p[0], g + high, p[2]]));
        self.to = Some(over_land.unwrap_or_else(|| {
            let p = point(start);
            [p[0], m.position.y.max(OVER_THE_VOID), p[2]]
        }));
        self.ticks = ROAM_FOR;
    }

    /// Following its friend at `p`: far, straight to them; near, hovering by them.
    fn escort(&mut self, m: &mut Body, p: [f64; 3]) {
        let across = creature::body::flat_distance(m.position.array(), p);
        if across > TELEPORT {
            m.position.x = p[0] + ESCORT;
            m.position.y = p[1] + ESCORT_HEIGHT;
            m.position.z = p[2];
            self.flight.speed = 0.0;
        }
        if across > CHASE {
            self.flight.fly_to(m, [p[0], p[1] + ESCORT_HEIGHT, p[2]], &WINGS);
            return;
        }
        let (dx, dz) = (m.position.x - p[0], m.position.z - p[2]);
        let n = dx.hypot(dz).max(0.01);
        let at = [p[0] + dx / n * ESCORT, p[1] + ESCORT_HEIGHT, p[2] + dz / n * ESCORT];
        self.flight.hover(m, at, heading_of(-dx, -dz), &WINGS);
    }
}

impl Behaviour for Roam {
    fn can_use(&mut self, _: &mut Body, _: &World<'_>) -> bool {
        true
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let friend = creature::friend::of(m.id)
            .filter(|f| f.following())
            .and_then(|f| cx.player.as_ref().filter(|p| f.is(p.uuid) && p.alive))
            .map(|p| p.position.array());
        if let Some(p) = friend {
            self.to = None;
            self.escort(m, p);
            return;
        }
        self.ticks -= 1;
        let there = self
            .to
            .is_none_or(|to| creature::body::flat_distance(m.position.array(), to) < THERE);
        if there || self.ticks <= 0 {
            self.pick(m, cx);
        }
        let Some(to) = self.to else {
            return;
        };
        let to = [to[0], to[1].max(LOWEST + 8.0), to[2]];
        let above = m.position.y - to[1];
        let controls = Controls {
            yaw: heading_of(to[0] - m.position.x, to[2] - m.position.z),
            pitch: (above * 3.0).clamp(-30.0, 30.0) as f32,
            flap: above < -1.0 || self.flight.speed < WINGS.cruise * 0.8,
            brake: false,
            boost: m.on_ground || m.in_water,
            ridden: false,
            ..Controls::DEFAULT
        };
        self.flight.tick(m, &controls, &WINGS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_taken_once() {
        ACTIONS.push(Action::Graze { maw: 9_100_001 });
        assert_eq!(actions(), vec![Action::Graze { maw: 9_100_001 }]);
        assert!(actions().is_empty());
    }

    #[test]
    fn its_breath_lasts_three_seconds_hurting_twice_a_second_then_it_rests() {
        let ticks: Vec<Action> = (1..=BREATH_FOR + BREATH_REST)
            .rev()
            .filter_map(|left| breath_tick(1, 0.0, left))
            .collect();
        assert_eq!(ticks.len() as i32, BREATH_FOR / BREATH_DRAWN_EVERY);
        let hurts = ticks
            .iter()
            .filter(|a| matches!(a, Action::Breath { hurts: true, .. }))
            .count();
        assert_eq!(hurts as i32, BREATH_FOR / BREATH_HURTS_EVERY);
        assert!(matches!(ticks[0], Action::Breath { first: true, .. }));
    }

    #[test]
    fn its_jaws_open_a_while() {
        bloom(9_100_002, 3);
        assert!(blooming(9_100_002));
        bloom(9_100_002, 0);
        assert!(!blooming(9_100_002));
    }

    #[test]
    fn it_grazes_on_the_chorus_only() {
        assert!(chorus("minecraft:chorus_flower") && chorus("minecraft:chorus_plant"));
        assert!(!chorus("minecraft:end_stone") && !chorus("minecraft:purpur_block"));
    }
}
