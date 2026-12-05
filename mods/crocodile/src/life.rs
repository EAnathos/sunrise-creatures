//! What a crocodile does (SPECS §2, §3), by hand (the library's `body`), from the server tick; what a behaviour can't
//! do itself (bite, play a sound, teach a fact) it queues as an `Action`, which the mod's tick applies (`crate::act`).
//!
//! In priority order: `Fight` (it goes for whoever it is angry at, the library's `anger`: a player who stayed after its
//! warning, whoever hit it, its prey), `Stay` (befriended and told to sit), the library's `Mate`, `Follow` (its friend,
//! on land or paddling), `Warn` (wild, a player too close: it hisses, jaws open, and goes for them if they stay), `Float`
//! (in the water: low at the surface, drifting, the library's `floating`) and `Bask` (on land: still, now and then
//! crawling a few blocks). Between `Warn` and `Float`, the library's `Ashore` takes it out onto the bank after a while
//! in the water, and its `ToWater` back in now and then; `Upkeep` counts its time in the water every tick.
use creature::body::{Behaviour, Body, World};
use creature::floating::{Ashore, Floating, ToWater};
use creature::friend::Following;
use creature::queue::Queue;
use creature::state::{EntityMap, EntitySet};

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// It hisses at a player too close, its jaws open (the players near learn it warns).
    Hiss { croc: u32 },
    /// It bites `target` (an entity id).
    Bite { croc: u32, target: u32 },
}

static ACTIONS: Queue<Action> = Queue::new();

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    ACTIONS.take()
}

/// The crocodiles with their jaws open now (hissing or closing in to bite), for the drawing.
static JAWS: EntitySet = EntitySet::new();

/// Whether crocodile `id` has its jaws open.
pub(crate) fn jaws_open(id: u32) -> bool {
    JAWS.locked().contains(&id)
}

fn set_jaws(id: u32, open: bool) {
    let mut all = JAWS.locked();
    if open {
        all.insert(id);
    } else {
        all.remove(&id);
    }
}

/// On the water (SPECS §2, the library's `floating`): low, only its eyes, nostrils and scutes out, barely bobbing; it
/// drifts slowly and paddles well.
pub(crate) static FLOATING: Floating = Floating {
    depth: 0.5,
    bob: 0.01,
    pace: 0.05,
    drift: 0.004,
    turn: (120, 300),
    paddle: 0.11,
    ..Floating::DEFAULT
};

/// Following its friend (SPECS §3, the library's `Follow`): past 6 blocks it goes to them, stops within 3, comes to them
/// past 24.
pub(crate) static FOLLOWING: Following = Following {
    follow: 6.0,
    near: 3.0,
    teleport: 24.0,
    speed: 1.2,
    ..Following::DEFAULT
};

/// It bites within this (blocks between their middles: its long snout reaches before it), every `BITE_EVERY` ticks,
/// opening its jaws within `JAWS_FROM`; it gives up past `GIVE_UP`, and chases at `CHASE` (blocks a tick, on land; in
/// the water it paddles faster).
const REACH: f64 = 2.6;
const BITE_EVERY: i32 = 25;
const JAWS_FROM: f64 = 4.5;
const GIVE_UP: f64 = 14.0;
const CHASE: f64 = 0.12;
const CHASE_PADDLE: f64 = 0.16;

/// Awake to a target (SPECS §2): it goes for it, on land or paddling, opens its jaws as it closes in and snaps them
/// shut on a bite; it lets it go past `GIVE_UP` blocks, and never fights its friend.
#[derive(Debug, Default)]
pub(crate) struct Fight {
    cooldown: i32,
}

impl Behaviour for Fight {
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
        set_jaws(m.id, false);
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some((who, t)) = creature::anger::pursued(m, cx, GIVE_UP) else {
            return;
        };
        let (dx, dz) = (t[0] - m.position.x, t[2] - m.position.z);
        let away = dx.hypot(dz).max(0.01);
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        m.yaw = yaw;
        m.body_yaw = yaw;
        m.head_yaw = yaw;
        m.look_at = Some(t);
        set_jaws(m.id, away < JAWS_FROM);
        self.cooldown -= 1;
        if away < REACH {
            m.velocity.x = 0.0;
            m.velocity.z = 0.0;
            if m.in_water {
                creature::floating::hold(m, cx, &FLOATING);
            }
            if self.cooldown <= 0 {
                ACTIONS.push(Action::Bite {
                    croc: m.id,
                    target: who,
                });
                self.cooldown = BITE_EVERY;
            }
            return;
        }
        if m.in_water {
            creature::floating::paddle(m, cx, &FLOATING, t, CHASE_PADDLE / FLOATING.paddle);
        } else {
            m.velocity.x = dx / away * CHASE;
            m.velocity.z = dz / away * CHASE;
        }
    }
}

/// Befriended and told to sit (SPECS §3): flat on its belly where it is (`crate::SIT`), held at the surface in water.
#[derive(Debug)]
pub(crate) struct Stay;

impl Behaviour for Stay {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        creature::friend::sits(m.id)
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
        if m.in_water {
            creature::floating::hold(m, cx, &FLOATING);
        }
    }
}

/// Befriended and following, in the water: it paddles after its friend (on land, the library's `Follow` walks it).
#[derive(Debug)]
pub(crate) struct PaddleAfter;

impl Behaviour for PaddleAfter {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let Some(f) = creature::friend::of(m.id).filter(|f| f.following()) else {
            return false;
        };
        m.in_water
            && cx.player.as_ref().is_some_and(|p| {
                f.is(p.uuid) && creature::body::distance(p.position.array(), m.position.array()) > FOLLOWING.near
            })
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        if let Some(p) = cx.player.as_ref() {
            creature::floating::paddle(m, cx, &FLOATING, p.position.array(), 1.0);
        }
    }
}

/// A player this near makes a wild one hiss (blocks, SPECS §2); if they stay this long after (ticks), it goes for them;
/// past `CALMS` it forgets them.
const WARNS: f64 = 3.0;
const WARNED_FOR: i32 = 40;
const CALMS: f64 = 5.0;

/// The players each crocodile warned, and how long ago (ticks).
static WARNED: EntityMap<(u32, i32)> = EntityMap::new();

/// Wild (SPECS §2): a player too close (not in creative, not a spectator) gets a hiss, its jaws open; one who stays
/// within `WARNS` blocks `WARNED_FOR` ticks after is its target (`Fight`).
#[derive(Debug)]
pub(crate) struct Warn;

impl Behaviour for Warn {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if creature::friend::of(m.id).is_some() || creature::growth::is_young(m.id) {
            return false;
        }
        let near = cx
            .player
            .as_ref()
            .filter(|p| p.alive && !p.spectator && !p.creative)
            .map(|p| {
                (
                    p.entity_id,
                    creature::body::distance(p.position.array(), m.position.array()),
                )
            });
        match near {
            Some((_, d)) if d <= WARNS => true,
            Some((_, d)) if d <= CALMS => WARNED.locked().contains_key(&m.id),
            _ => {
                WARNED.locked().remove(&m.id);
                set_jaws(m.id, false);
                false
            }
        }
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        set_jaws(m.id, false);
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some(p) = cx.player.as_ref() else {
            return;
        };
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
        if m.in_water {
            creature::floating::hold(m, cx, &FLOATING);
        }
        m.look_at = Some(p.eye);
        let (dx, dz) = (p.position.x - m.position.x, p.position.z - m.position.z);
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        m.yaw = yaw;
        m.body_yaw = yaw;
        set_jaws(m.id, true);
        let close = creature::body::distance(p.position.array(), m.position.array()) <= WARNS;
        let warned = WARNED.locked().get(&m.id).copied();
        match warned {
            Some((who, ticks)) if who == p.entity_id => {
                if close && ticks >= WARNED_FOR {
                    WARNED.locked().remove(&m.id);
                    creature::anger::provoke(m.id, p.entity_id);
                } else {
                    WARNED.set(m.id, (who, ticks + 1));
                }
            }
            _ if close => {
                WARNED.set(m.id, (p.entity_id, 0));
                ACTIONS.push(Action::Hiss { croc: m.id });
            }
            _ => {}
        }
    }
}

/// How long it stays in the water before it makes for the bank (ticks), how far it looks for the bank and for the
/// water (blocks), and one chance in how many ticks, on land, it sets off back into the water.
const WET_FOR: (i32, i32) = (1200, 3600);
const BANK_RANGE: i32 = 16;
const WATER_RANGE: i32 = 12;
const TO_WATER_ONE_IN: i32 = 900;

/// Every tick (claiming nothing): its time in the water, its weight back on land (the library's `floating::keep`).
#[derive(Debug)]
pub(crate) struct Upkeep;

impl Behaviour for Upkeep {
    fn claims(&self) -> bool {
        false
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        creature::floating::keep(m, WET_FOR);
    }
}

/// Wild, or told by its friend to wander: it goes in and out of the water as it likes.
fn free(m: &Body) -> bool {
    creature::friend::of(m.id).is_none_or(|f| f.wandering())
}

/// Out onto the bank (SPECS §2): after its while in the water, it paddles to the nearest bank to bask.
pub(crate) fn ashore() -> Ashore {
    Ashore::new(&FLOATING, BANK_RANGE, |m, _| {
        free(m) && creature::floating::stayed(m.id)
    })
}

/// Back into the water (SPECS §2): now and then, basking, it crawls into water at least a block deep near it.
pub(crate) fn to_water() -> ToWater {
    ToWater::new(WATER_RANGE, 1, TO_WATER_ONE_IN, 0.8, |m, _| free(m))
}

/// In the water (SPECS §2): low at the surface, drifting (the library's `floating`).
pub(crate) fn float() -> creature::floating::Float {
    creature::floating::Float::new(&FLOATING)
}

/// On land (SPECS §2): it basks still, and now and then crawls a few blocks.
#[derive(Debug, Default)]
pub(crate) struct Bask {
    wait: i32,
}

impl Behaviour for Bask {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        m.on_ground && !m.in_water
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        self.wait -= 1;
        if self.wait > 0 {
            return;
        }
        self.wait = m.random.between((200, 600));
        if !m.chance(3) {
            return;
        }
        let angle = f64::from(m.random.next_float()) * std::f64::consts::TAU;
        let r = 2.0 + f64::from(m.random.next_float()) * 5.0;
        let to = [
            m.position.x + angle.cos() * r,
            m.position.y,
            m.position.z + angle.sin() * r,
        ];
        m.walk_to = Some((to, 0.7));
    }
}

// Its snout reaches well before its middle, and it warns before it fights: checked as it builds.
const _: () = assert!(REACH > 1.0 && WARNS < CALMS && JAWS_FROM > REACH);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_jaws_open_and_close() {
        set_jaws(8_200_001, true);
        assert!(jaws_open(8_200_001));
        set_jaws(8_200_001, false);
        assert!(!jaws_open(8_200_001));
    }
}
