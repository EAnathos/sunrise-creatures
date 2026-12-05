//! What a snow leopard does (SPECS §2, §3), by hand (the library's `body`), from the server tick; what a behaviour
//! can't do itself (bite, play a sound, teach a fact) it queues as an `Action`, which the mod's tick applies
//! (`crate::act`).
//!
//! In priority order: `Hunt` (its target, the library's `anger`: its prey when hungry, the library's `hunt`, or whoever
//! hit it; it stalks up to it crouched, pounces and bites), `Stay` (befriended and told to sit), the library's `Mate`,
//! the library's `Follow` (its friend, on foot), `Trust` (wild: a player holding raw mutton or rabbit, sneaking near,
//! draws it in), `Shy` (wild: it slinks away from a player who comes near otherwise) and `Prowl` (it walks a few blocks
//! now and then, and rests).
use creature::body::{Behaviour, Body, World};
use creature::friend::Following;
use creature::queue::Queue;
use creature::state::EntityMap;

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// It leaps at `target` with a snarl (the players near learn it pounces).
    Pounce { cat: u32 },
    /// It bites `target` (an entity id).
    Bite { cat: u32, target: u32 },
}

static ACTIONS: Queue<Action> = Queue::new();

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    ACTIONS.take()
}

/// For its drawing (single player: the renderer reads them by id): crouched (stalking, waiting to pounce, drawn in by
/// food), and in the air on a pounce.
static CROUCHING: EntityMap<()> = EntityMap::new();
static LEAPING: EntityMap<()> = EntityMap::new();

pub(crate) fn crouching(id: u32) -> bool {
    CROUCHING.locked().contains_key(&id)
}

pub(crate) fn leaping(id: u32) -> bool {
    LEAPING.locked().contains_key(&id)
}

fn set(map: &'static EntityMap<()>, id: u32, on: bool) {
    let mut all = map.locked();
    if on {
        all.insert(id, ());
    } else {
        all.remove(&id);
    }
}

/// The foods that draw a wild one in and befriend it, fed from the hand (SPECS §3).
pub(crate) const FOODS: &[&str] = &["minecraft:mutton", "minecraft:rabbit"];

/// Its friend's following (SPECS §3, the library's `Follow`): past 6 blocks it goes to them, stops within 2.5, comes to
/// them past 24.
pub(crate) static FOLLOWING: Following = Following {
    follow: 6.0,
    near: 2.5,
    teleport: 24.0,
    speed: 1.3,
    ..Following::DEFAULT
};

/// Hunting (SPECS §2): it runs to its target past `STALK_FROM` blocks (between their middles), stalks it crouched from
/// there, crouches still `CROUCH_FOR` ticks within `POUNCE_FROM`, then pounces; it bites within `REACH`, every
/// `BITE_EVERY` ticks, and lets its target go past `GIVE_UP` blocks. Its pounce's next try after `POUNCE_EVERY`
/// ticks; how fast it runs and stalks (its own pace times this).
const STALK_FROM: f64 = 10.0;
const POUNCE_FROM: f64 = 5.0;
const CROUCH_FOR: i32 = 20;
const REACH: f64 = 1.8;
const BITE_EVERY: i32 = 20;
const GIVE_UP: f64 = 20.0;
const POUNCE_EVERY: i32 = 60;
const RUN: f64 = 1.5;
const STALK: f64 = 0.6;
/// A pounce's leap: how far it reaches (blocks a tick across, for each block to its target, at most `LEAP_MAX`) and
/// how high it springs (blocks a tick).
const LEAP_ACROSS: f64 = 0.17;
const LEAP_MAX: f64 = 0.95;
const LEAP_UP: f64 = 0.42;

// It stalks before it pounces and pounces from out of its reach: checked as it builds.
const _: () = assert!(REACH < POUNCE_FROM && POUNCE_FROM < STALK_FROM && STALK_FROM < GIVE_UP);

/// Hunting, or hit (SPECS §2, the library's `anger` and `hunt`): it goes for its target, stalking up to it crouched,
/// then pounces and bites; it never hunts its friend.
#[derive(Debug, Default)]
pub(crate) struct Hunt {
    crouched: i32,
    cooldown: i32,
    pounce_in: i32,
    in_the_air: bool,
}

impl Behaviour for Hunt {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let Some((who, _)) = creature::anger::pursued(m, cx, GIVE_UP) else {
            return false;
        };
        let friend = creature::friend::of(m.id);
        if friend.is_some_and(|f| cx.player.as_ref().is_some_and(|p| p.entity_id == who && f.is(p.uuid))) {
            creature::anger::forget(m.id);
            return false;
        }
        true
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        set(&CROUCHING, m.id, false);
        set(&LEAPING, m.id, false);
        self.in_the_air = false;
        self.crouched = 0;
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some((who, t)) = creature::anger::pursued(m, cx, GIVE_UP) else {
            return;
        };
        let (dx, dz) = (t[0] - m.position.x, t[2] - m.position.z);
        let away = dx.hypot(dz).max(0.01);
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        m.look_at = Some(t);
        self.cooldown -= 1;
        self.pounce_in -= 1;
        // In the air on its pounce: it flies on until it lands, its bite as it reaches its target.
        if self.in_the_air {
            if m.on_ground {
                self.in_the_air = false;
                set(&LEAPING, m.id, false);
            } else {
                if away < REACH && self.cooldown <= 0 {
                    ACTIONS.push(Action::Bite { cat: m.id, target: who });
                    self.cooldown = BITE_EVERY;
                }
                return;
            }
        }
        if away < REACH {
            set(&CROUCHING, m.id, false);
            m.stop_walking = true;
            m.yaw = yaw;
            m.body_yaw = yaw;
            if self.cooldown <= 0 {
                ACTIONS.push(Action::Bite { cat: m.id, target: who });
                self.cooldown = BITE_EVERY;
            }
            return;
        }
        if away < POUNCE_FROM && self.pounce_in <= 0 && m.on_ground {
            // Crouched still, its tail twitching, then the leap.
            set(&CROUCHING, m.id, true);
            m.stop_walking = true;
            m.velocity.x = 0.0;
            m.velocity.z = 0.0;
            m.yaw = yaw;
            m.body_yaw = yaw;
            self.crouched += 1;
            if self.crouched >= CROUCH_FOR {
                let speed = (away * LEAP_ACROSS).min(LEAP_MAX);
                m.velocity.x = dx / away * speed;
                m.velocity.z = dz / away * speed;
                m.velocity.y = LEAP_UP;
                self.in_the_air = true;
                self.crouched = 0;
                self.pounce_in = POUNCE_EVERY;
                set(&CROUCHING, m.id, false);
                set(&LEAPING, m.id, true);
                ACTIONS.push(Action::Pounce { cat: m.id });
            }
            return;
        }
        self.crouched = 0;
        let stalking = away < STALK_FROM;
        set(&CROUCHING, m.id, stalking);
        m.walk_to = Some((t, if stalking { STALK } else { RUN }));
    }
}

/// Befriended and told to sit (SPECS §3): it sits where it is (its drawing's sit).
#[derive(Debug)]
pub(crate) struct Stay;

impl Behaviour for Stay {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        creature::friend::sits(m.id)
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
    }
}

/// Wild: not befriended.
fn wild(m: &Body) -> bool {
    creature::friend::of(m.id).is_none()
}

/// The nearest player as a wild one sees them, when they are near and not to be ignored (alive, not a spectator nor in
/// creative): their entity id, where they are, how far, whether they hold its food sneaking (`Trust`).
fn watched(m: &Body, cx: &World<'_>, within: f64) -> Option<(u32, [f64; 3], f64, bool)> {
    let p = cx.player.as_ref().filter(|p| p.alive && !p.spectator && !p.creative)?;
    let at = p.position.array();
    let d = creature::body::distance(at, m.position.array());
    let food = p.main_hand.as_deref().is_some_and(|h| FOODS.contains(&h));
    (d <= within).then_some((p.entity_id, at, d, food && p.sneaking))
}

/// Drawn in (SPECS §3): how near a player holding its food, sneaking, draws a wild one (blocks), and how near it comes.
const DRAWN_FROM: f64 = 12.0;
const COMES_TO: f64 = 2.0;

/// Wild, a player holding raw mutton or rabbit and sneaking within `DRAWN_FROM` blocks draws it in (SPECS §3): it comes
/// crouched to `COMES_TO` blocks and waits, watching them, for the food from their hand (`crate::fed_by_hand`).
#[derive(Debug)]
pub(crate) struct Trust;

impl Behaviour for Trust {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let on = wild(m) && !creature::growth::is_young(m.id) && watched(m, cx, DRAWN_FROM).is_some_and(|w| w.3);
        if !on {
            set(&CROUCHING, m.id, false);
        }
        on
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        set(&CROUCHING, m.id, false);
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some((_, at, d, _)) = watched(m, cx, DRAWN_FROM) else {
            return;
        };
        set(&CROUCHING, m.id, true);
        m.look_at = cx.player.as_ref().map(|p| p.eye);
        if d > COMES_TO {
            m.walk_to = Some((at, STALK));
        } else {
            m.stop_walking = true;
        }
    }
}

/// Shy (SPECS §2): how near a player sends a wild one away (blocks; nearer still a sprinting one), how far it goes, how
/// fast (its pace times this).
const SHY_OF: f64 = 8.0;
const SHY_OF_SPRINTING: f64 = 14.0;
const SLINKS: f64 = 10.0;
const SLINK: f64 = 1.3;

/// Wild, a player near (not drawing it in with food): it slinks away from them, low.
#[derive(Debug, Default)]
pub(crate) struct Shy {
    ticks: i32,
}

impl Behaviour for Shy {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if !wild(m) {
            return false;
        }
        let sprinting = cx.player.as_ref().is_some_and(|p| p.sprinting);
        let reach = if sprinting { SHY_OF_SPRINTING } else { SHY_OF };
        watched(m, cx, reach).is_some_and(|w| !w.3)
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        m.stop_walking = true;
        self.ticks = 0;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        self.ticks -= 1;
        if self.ticks > 0 {
            return;
        }
        self.ticks = 20;
        let Some((_, at, d, _)) = watched(m, cx, SHY_OF_SPRINTING) else {
            return;
        };
        let (dx, dz) = (m.position.x - at[0], m.position.z - at[2]);
        let n = d.max(0.01);
        let to = [
            m.position.x + dx / n * SLINKS,
            m.position.y,
            m.position.z + dz / n * SLINKS,
        ];
        m.walk_to = Some((to, SLINK));
    }
}

/// Prowling (SPECS §2): now and then it walks a few blocks, and rests between.
#[derive(Debug, Default)]
pub(crate) struct Prowl {
    wait: i32,
}

impl Behaviour for Prowl {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        m.on_ground
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        self.wait -= 1;
        if self.wait > 0 {
            return;
        }
        self.wait = m.random.between((120, 400));
        let angle = f64::from(m.random.next_float()) * std::f64::consts::TAU;
        let r = 3.0 + f64::from(m.random.next_float()) * 7.0;
        let to = [
            m.position.x + angle.cos() * r,
            m.position.y,
            m.position.z + angle.sin() * r,
        ];
        m.walk_to = Some((to, 0.9));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_taken_once() {
        ACTIONS.push(Action::Pounce { cat: 9_300_001 });
        assert_eq!(actions(), vec![Action::Pounce { cat: 9_300_001 }]);
        assert!(actions().is_empty());
    }

    #[test]
    fn it_crouches_and_leaps_by_id() {
        set(&CROUCHING, 9_300_002, true);
        assert!(crouching(9_300_002) && !leaping(9_300_002));
        set(&CROUCHING, 9_300_002, false);
        assert!(!crouching(9_300_002));
    }
}
