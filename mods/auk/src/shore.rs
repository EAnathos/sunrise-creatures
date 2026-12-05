//! What an auk does (SPECS §2, §3), by hand (the library's `body`), from the server tick. It floats with the library's
//! `creature::floating`; what a behaviour can't do itself (eat an item, befriend, teach a fact) it queues as an
//! `Action`, which the mod's tick applies (`crate::act`).
//!
//! In priority order: `Stay` (sat where its friend told it), `Flee` (a wild one, from a player within 6 blocks or a
//! fox or a wolf), `Eat` (a raw fish on the ground), `Swim` (to its friend, on the water), following its friend on land
//! (the library's `Follow`, as `FOLLOWING` says), `Dive` (for a fish of its own), the library's `Ashore` (back to
//! land, at night or after a while at sea), `Roam` (off across the water), the library's `ToWater` (into the water, by
//! day), `Rest` (on the shore at night), the library's `Float` (bobbing on the water), `Walk`; `Upkeep` watches every
//! tick (held at the surface in the water, its time at sea, its splashes and calls).

use creature::body::{Behaviour, Body, Vec3, World};
use creature::floating::{Ashore, Floating, ToWater, deep, find, water};
use creature::friend::Following;
use creature::state::EntityMap;

use crate::{CALL, CROAK, SPLASH};

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// Eats the item (entity id) on the ground; `befriends` a player (UUID) when it was a fish they threw.
    Eat {
        auk: u32,
        item: u32,
        befriends: Option<u128>,
    },
    /// Back at the surface with a fish, which it swallows.
    Caught { auk: u32 },
}

static ACTIONS: creature::queue::Queue<Action> = creature::queue::Queue::new();

fn queue(action: Action) {
    ACTIONS.push(action);
}

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    ACTIONS.take()
}

/// What the mod's tick finds around each auk (every 10 ticks): the nearest raw fish on the ground, the nearest fox or
/// wolf.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    /// The nearest raw fish on the ground (the library's `creature::food`).
    pub food: Option<creature::food::Found>,
    /// Where the nearest fox or wolf is.
    pub hunter: Option<[f64; 3]>,
}

static AROUND: EntityMap<Around> = EntityMap::new();

pub(crate) fn set_around(id: u32, around: Around) {
    AROUND.set(id, around);
}

fn around(id: u32) -> Around {
    AROUND.get_or_default(id)
}

/// For its drawing (single player: the renderer reads them): under the water, resting on the shore.
static DIVING: EntityMap<()> = EntityMap::new();
static RESTING: EntityMap<()> = EntityMap::new();

pub(crate) fn diving(id: u32) -> bool {
    DIVING.locked().contains_key(&id)
}

pub(crate) fn resting(id: u32) -> bool {
    RESTING.locked().contains_key(&id)
}

fn set(map: &'static EntityMap<()>, id: u32, on: bool) {
    let mut all = map.locked();
    if on {
        all.insert(id, ());
    } else {
        all.remove(&id);
    }
}

/// The behaviours, in priority order.
pub(crate) fn behaviours() -> Vec<Box<dyn Behaviour>> {
    vec![
        Box::new(Upkeep::default()),
        Box::new(Stay),
        Box::new(creature::growth::Mate::new(&crate::BREEDING)),
        Box::new(Flee::default()),
        Box::new(Eat::default()),
        Box::new(Swim),
        Box::new(creature::friend::Follow::new(&FOLLOWING)),
        Box::new(Dive::default()),
        Box::new(Ashore::new(&FLOATING, SHORE_RANGE, ashore)),
        Box::new(Roam::default()),
        Box::new(ToWater::new(SEA_RANGE, 3, 600, 1.1, to_sea)),
        Box::new(Rest),
        Box::new(creature::floating::Float::new(&FLOATING)),
        Box::new(Walk::default()),
    ]
}

/// On the water (SPECS §2, the library's `creature::floating`): it sits low, bobbing a little, and paddles well.
pub(crate) static FLOATING: Floating = Floating {
    depth: 0.1,
    bob: 0.03,
    pace: 0.08,
    drift: 0.008,
    turn: (80, 200),
    paddle: 0.09,
    ..Floating::DEFAULT
};

/// Following its friend on foot (SPECS §3, the library's `Follow`): past 6 blocks it waddles to them, stops within 3,
/// comes to them past 24.
pub(crate) static FOLLOWING: Following = Following {
    follow: 6.0,
    near: 3.0,
    teleport: 24.0,
    speed: 1.2,
    ..Following::DEFAULT
};

fn wild(m: &Body) -> bool {
    creature::friend::of(m.id).is_none()
}

/// Wild, or told by its friend to wander: it lives as a wild one (but flees nobody).
fn free(m: &Body) -> bool {
    creature::friend::of(m.id).is_none_or(|f| f.wandering())
}

fn night(cx: &World<'_>) -> bool {
    !cx.daylight
}

/// Goes to `to`: waddling on land, paddling on the water, at `speed`.
fn go(m: &mut Body, cx: &World<'_>, to: [f64; 3], speed: f64) {
    if m.in_water {
        creature::floating::paddle(m, cx, &FLOATING, to, speed);
    } else {
        m.walk_to = Some((to, speed));
    }
}

/// Every tick: held at the surface in the water (unless it dives), its splash in and out of it, its time at sea, its
/// calls now and then: a croak by day, louder as it takes to the water, a quiet call while it rests.
#[derive(Debug, Default)]
struct Upkeep {
    wet: Option<bool>,
}

/// How long it stays at sea by day before it comes back to the shore (ticks).
const SEA_FOR: (i32, i32) = (1200, 3600);

impl Behaviour for Upkeep {
    fn claims(&self) -> bool {
        false
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        if m.in_water && !diving(m.id) {
            creature::floating::hold(m, cx, &FLOATING);
        }
        if self.wet.is_some_and(|w| w != m.in_water) {
            creature::sounds::queue(m.id, SPLASH, 0.6, 1.0);
            if m.in_water {
                creature::sounds::queue(m.id, CROAK, 1.4, 1.0);
            }
        }
        self.wet = Some(m.in_water);
        creature::floating::keep(m, SEA_FOR);
        if resting(m.id) {
            if m.chance(900) {
                creature::sounds::queue(m.id, CALL, 0.5, 0.9 + m.random.next_float() * 0.2);
            }
        } else if cx.daylight && m.chance(600) {
            creature::sounds::queue(m.id, CROAK, 1.0, 0.9 + m.random.next_float() * 0.2);
        }
    }
}

/// Told to sit: it stays where it is (on the water, it bobs where it is), resting.
#[derive(Debug)]
struct Stay;

impl Behaviour for Stay {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        let on = creature::friend::of(m.id).is_some_and(|f| f.sitting());
        set(&RESTING, m.id, on && !m.in_water);
        on
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
        set(&RESTING, m.id, !m.in_water);
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        set(&RESTING, m.id, false);
    }
}

/// How near a player frightens a wild one (SPECS §2), and a fox or a wolf; how far it runs before it calms down.
const SHY: f64 = 6.0;
const FEAR: f64 = 8.0;
const SAFE: f64 = 12.0;

/// Fleeing (SPECS §2): a wild one runs (or paddles) away from a player within `SHY` blocks, or a fox or a wolf within
/// `FEAR`, until it is `SAFE`.
#[derive(Debug, Default)]
struct Flee {
    from: Option<[f64; 3]>,
    ticks: i32,
    /// Its own angle off straight away from what frightens it (radians), rolled as it takes fright: a group scatters.
    swerve: f64,
}

/// How far off straight away a fleeing auk may run (radians either side).
const SCATTER: f64 = 1.0;

/// What frightens it now: the nearer of a player too close and a hunter.
fn fright(m: &Body, cx: &World<'_>, reach: (f64, f64)) -> Option<[f64; 3]> {
    let here = m.position.array();
    let player = cx
        .player
        .as_ref()
        .filter(|p| p.alive && !p.spectator)
        .map(|p| p.position.array())
        .filter(|p| creature::body::distance(*p, here) < reach.0);
    let hunter = around(m.id)
        .hunter
        .filter(|h| creature::body::distance(*h, here) < reach.1);
    [player, hunter]
        .into_iter()
        .flatten()
        .min_by(|a, b| creature::body::distance(*a, here).total_cmp(&creature::body::distance(*b, here)))
}

impl Behaviour for Flee {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if !wild(m) {
            self.from = None;
            return false;
        }
        let reach = if self.from.is_some() { (SAFE, SAFE) } else { (SHY, FEAR) };
        let from = fright(m, cx, reach);
        if from.is_some() && self.from.is_none() {
            self.ticks = 0;
            self.swerve = (f64::from(m.random.next_float()) * 2.0 - 1.0) * SCATTER;
            creature::sounds::queue(m.id, CROAK, 1.2, 1.2);
        }
        self.from = from;
        from.is_some()
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        self.from = None;
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some(from) = self.from else {
            return;
        };
        self.ticks -= 1;
        if self.ticks > 0 && !m.in_water {
            return;
        }
        self.ticks = 10;
        let away = creature::body::unit([m.position.x - from[0], m.position.z - from[2]]).unwrap_or([1.0, 0.0]);
        let away = creature::body::turned(away, self.swerve);
        let far = 6.0 + f64::from(m.random.next_float()) * 4.0;
        let to = [m.position.x + away[0] * far, m.position.y, m.position.z + away[1] * far];
        go(m, cx, to, 1.6);
    }
}

/// The raw fish that it eats and that befriend it (SPECS §3).
pub(crate) const FISH: &[&str] = &["minecraft:cod", "minecraft:salmon"];

/// A raw fish on the ground (SPECS §3): it waddles or swims over and eats it. One thrown by the player near it may
/// befriend a wild one (`crate::act`).
#[derive(Debug, Default)]
struct Eat {
    ticks: i32,
}

impl Behaviour for Eat {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        let on = around(m.id).food.is_some() && self.ticks < 300;
        if !on {
            self.ticks = 0;
        }
        on
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        self.ticks += 1;
        let Some(food) = around(m.id).food else {
            return;
        };
        if creature::body::distance(m.position.array(), food.at) < 1.3 {
            let player = cx.player.as_ref().filter(|p| food.thrower == Some(p.entity_id));
            let befriends = player.filter(|_| wild(m)).map(|p| p.uuid);
            queue(Action::Eat {
                auk: m.id,
                item: food.item,
                befriends,
            });
            AROUND.locked().entry(m.id).or_default().food = None;
            self.ticks = 0;
            m.stop_walking = true;
            return;
        }
        if m.in_water || self.ticks % 10 == 1 {
            go(m, cx, food.at, 1.2);
        }
    }
}

/// Following its friend on the water (SPECS §3): it paddles after them (on land, the library's `Follow` walks it).
#[derive(Debug)]
struct Swim;

impl Behaviour for Swim {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let following = creature::friend::of(m.id).is_some_and(|f| f.following());
        m.in_water
            && following
            && creature::friend::friend_near(m, cx)
                .is_some_and(|at| creature::body::distance(at, m.position.array()) > FOLLOWING.near)
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        if let Some(at) = creature::friend::friend_near(m, cx) {
            creature::floating::paddle(m, cx, &FLOATING, at, 1.5);
        }
    }
}

/// Its dives (SPECS §2): how often (ticks), how long it goes down, stays under and how fast it comes back up.
const DIVE_EVERY: (i32, i32) = (300, 900);
const DOWN: i32 = 20;
const UNDER: i32 = 30;
const RISE: f64 = 0.12;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum DivePhase {
    #[default]
    Down,
    Under,
    Up,
}

/// Diving for a fish of its own (SPECS §2): on open water deep enough, a short plunge, a moment under, and it surfaces
/// with a raw cod or salmon, which it swallows. Wild, or wandering.
#[derive(Debug, Default)]
struct Dive {
    phase: DivePhase,
    ticks: i32,
    wait: i32,
    /// Its first wait was rolled: each its own, so a group doesn't all dive at once.
    rolled: bool,
    on: bool,
    heading: [f64; 2],
}

impl Dive {
    fn end(&mut self, m: &mut Body) {
        self.on = false;
        self.wait = m.random.between(DIVE_EVERY);
        set(&DIVING, m.id, false);
    }
}

impl Behaviour for Dive {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if self.on {
            return true;
        }
        if !self.rolled {
            self.rolled = true;
            self.wait = m.random.between(DIVE_EVERY);
        }
        self.wait -= 1;
        let feet = [
            m.position.x.floor() as i32,
            m.position.y.floor() as i32 - 1,
            m.position.z.floor() as i32,
        ];
        let start = free(m) && m.in_water && self.wait <= 0 && deep(cx, feet, 3);
        if start {
            self.on = true;
            self.phase = DivePhase::Down;
            self.ticks = DOWN;
            let angle = f64::from(m.random.next_float()) * std::f64::consts::TAU;
            self.heading = [angle.cos(), angle.sin()];
            set(&DIVING, m.id, true);
            creature::sounds::queue(m.id, SPLASH, 0.5, 1.2);
        } else if self.wait <= 0 {
            self.wait = 40;
        }
        start
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        self.end(m);
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        m.no_gravity = true;
        let yaw = creature::flight::heading_of(self.heading[0], self.heading[1]);
        m.yaw = yaw;
        m.body_yaw = yaw;
        self.ticks -= 1;
        match self.phase {
            DivePhase::Down => {
                m.velocity = Vec3 {
                    x: self.heading[0] * 0.05,
                    y: -0.12,
                    z: self.heading[1] * 0.05,
                };
                if self.ticks <= 0 {
                    self.phase = DivePhase::Under;
                    self.ticks = UNDER;
                }
            }
            DivePhase::Under => {
                m.velocity = Vec3 {
                    x: self.heading[0] * 0.08,
                    y: 0.0,
                    z: self.heading[1] * 0.08,
                };
                if self.ticks <= 0 {
                    self.phase = DivePhase::Up;
                }
            }
            DivePhase::Up => {
                m.velocity = Vec3 {
                    x: self.heading[0] * 0.03,
                    y: RISE,
                    z: self.heading[1] * 0.03,
                };
                let under = creature::floating::surface(m, cx) - m.position.y;
                // At the surface again (or out of the water: a dive cut short).
                if under < FLOATING.depth + 0.2 || !m.in_water || self.ticks < -100 {
                    if m.in_water {
                        queue(Action::Caught { auk: m.id });
                    }
                    self.end(m);
                }
            }
        }
    }
}

/// How far it looks for the shore or the sea (blocks).
const SHORE_RANGE: i32 = 24;
const SEA_RANGE: i32 = 12;

/// Back to land (SPECS §2): at night, or after its while at sea (the library's `Ashore`). Wild, or wandering.
fn ashore(m: &Body, cx: &World<'_>) -> bool {
    free(m) && (night(cx) || creature::floating::stayed(m.id))
}

/// Out at sea: now and then it paddles off to open water somewhere around it, each its own way, between its drifts and
/// dives. Wild, or wandering.
#[derive(Debug, Default)]
struct Roam {
    to: Option<[f64; 3]>,
    ticks: i32,
}

/// How far it roams at sea (blocks), one chance in how many ticks it sets off, and how long it tries (ticks).
const ROAM_RANGE: i32 = 16;
const ROAM_ONE_IN: i32 = 240;
const ROAM_FOR: i32 = 300;

impl Behaviour for Roam {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if !m.in_water || !free(m) {
            self.to = None;
            return false;
        }
        if self.to.is_none() && m.chance(ROAM_ONE_IN) {
            // Somewhere at least 6 blocks off, not the spot it floats on.
            let here = m.position.array();
            self.to = find(m, cx, ROAM_RANGE, |p, b| {
                water(b) && deep(cx, p, 3) && (f64::from(p[0]) - here[0]).hypot(f64::from(p[2]) - here[2]) > 6.0
            });
            self.ticks = ROAM_FOR;
        }
        self.ticks -= 1;
        if self.ticks <= 0
            || self
                .to
                .is_some_and(|to| creature::body::flat_distance(to, m.position.array()) < 1.5)
        {
            self.to = None;
        }
        self.to.is_some()
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        if let Some(to) = self.to {
            let pace = 0.7 + f64::from(m.random.next_float()) * 0.1;
            creature::floating::paddle(m, cx, &FLOATING, to, pace);
        }
    }
}

/// Into the water (SPECS §2): by day, now and then, it waddles down to open water near it (the library's `ToWater`).
/// Wild, or wandering.
fn to_sea(m: &Body, cx: &World<'_>) -> bool {
    free(m) && !night(cx)
}

/// Resting on the shore at night (SPECS §2): it stands still, calling quietly now and then (`Upkeep`).
#[derive(Debug)]
struct Rest;

impl Behaviour for Rest {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let on = night(cx) && m.on_ground && !m.in_water && free(m);
        if !on {
            set(&RESTING, m.id, false);
        }
        on
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        if !resting(m.id) {
            m.stop_walking = true;
        }
        set(&RESTING, m.id, true);
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        set(&RESTING, m.id, false);
    }
}

/// On land: it waddles about now and then.
#[derive(Debug, Default)]
struct Walk {
    wait: i32,
}

impl Behaviour for Walk {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        m.on_ground
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        self.wait -= 1;
        if self.wait > 0 {
            return;
        }
        self.wait = m.random.between((120, 320));
        let angle = f64::from(m.random.next_float()) * std::f64::consts::TAU;
        let r = if m.chance(5) {
            6.0 + f64::from(m.random.next_float()) * 6.0
        } else {
            2.0 + f64::from(m.random.next_float()) * 4.0
        };
        let to = [
            m.position.x + angle.cos() * r,
            m.position.y,
            m.position.z + angle.sin() * r,
        ];
        m.walk_to = Some((to, 0.8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_taken_once() {
        queue(Action::Caught { auk: 3 });
        assert_eq!(actions(), vec![Action::Caught { auk: 3 }]);
        assert!(actions().is_empty());
    }
}
