//! What a living flower does (SPECS §2, §3), by hand (the library's `body`), from the server tick; what a behaviour
//! can't do itself (strike, play a sound, teach a fact) it queues as an `Action`, which the mod's tick applies
//! (`crate::act`).
//!
//! In priority order: `Fight` (awake, it goes for whoever woke or hit it, the library's `anger`, or a monster that hurt
//! its friend, and strikes with its kind's attack), `Stay` (befriended and told to sit), the library's `Follow`
//! (befriended), `Calm` (a player holding its flower: it watches the flower), and `Root` (it stands rooted where it
//! is; wild, a player who comes near wakes it).
use creature::body::{Behaviour, Body, World};
use creature::queue::Queue;
use creature::state::{EntityMap, EntitySet};

use crate::kinds;

/// What the mod's tick does for a behaviour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// It woke: a rustle as it pulls up its roots, and the players near learn it ambushes.
    Woke { flower: u32 },
    /// It strikes `target` (an entity id) with its kind's attack.
    Strike { flower: u32, target: u32 },
}

static ACTIONS: Queue<Action> = Queue::new();

/// What the behaviours queued since the last call.
pub(crate) fn actions() -> Vec<Action> {
    ACTIONS.take()
}

/// The flowers awake now (`Fight`), for the drawing (their petals open).
static AWAKE: EntitySet = EntitySet::new();

/// Whether living flower `id` is awake.
pub(crate) fn awake(id: u32) -> bool {
    AWAKE.locked().contains(&id)
}

fn set_awake(id: u32, on: bool) {
    let mut all = AWAKE.locked();
    if on {
        all.insert(id);
    } else {
        all.remove(&id);
    }
}

/// How long each calmed flower stays calm (ticks): given its flower, not befriending (SPECS §3).
static CALM: EntityMap<i32> = EntityMap::new();

/// Calms living flower `id` for `ticks`: it lets its target go and wakes at nobody meanwhile.
pub(crate) fn calm(id: u32, ticks: i32) {
    CALM.set(id, ticks);
    creature::anger::forget(id);
}

/// Whether living flower `id` is calm now.
fn calmed(id: u32) -> bool {
    CALM.get_or_default(id) > 0
}

/// From the mod's tick: its calm wears off.
pub(crate) fn tick_calm(id: u32) {
    if let Some(left) = CALM.locked().get_mut(&id) {
        *left = (*left - 1).max(0);
    }
}

/// A player this near wakes it (blocks, SPECS §2): sprinting from further, sneaking only very close.
const WAKE: f64 = 4.0;
const WAKE_SPRINTING: f64 = 6.0;
const WAKE_SNEAKING: f64 = 2.0;
/// It gives up past this (blocks); it waddles at `CHASE_SPEED` (blocks a tick), the azure bluet, small and quick,
/// faster.
const GIVE_UP: f64 = 16.0;
const CHASE_SPEED: f64 = 0.13;
const QUICK_SPEED: f64 = 0.18;
/// A player holding its flower within this calms it (blocks, SPECS §3).
const CALMS: f64 = 6.0;

/// Whether living flower `id` sees `who` (an entity id): nothing solid between them. It strikes, and wakes, only at
/// what it sees: never through a wall.
fn sees(cx: &World<'_>, id: u32, who: u32) -> bool {
    let host = cx.host();
    let (Some(me), Some(them)) = (host.entity(id), host.entity(who)) else {
        return false;
    };
    host.living(me)
        .and_then(|l| l.has_line_of_sight(host, them))
        .unwrap_or(false)
}

/// Whether the nearest player is `who` and holds living flower `id`'s own flower in their main hand.
fn holds_its_flower(cx: &World<'_>, who: u32, id: u32) -> bool {
    cx.player
        .as_ref()
        .is_some_and(|p| p.entity_id == who && p.main_hand.as_deref() == Some(kinds::of(id).flower))
}

/// Whether the nearest player is `who` and living flower `id`'s friend.
fn is_its_friend(cx: &World<'_>, who: u32, id: u32) -> bool {
    let Some(friend) = creature::friend::of(id) else {
        return false;
    };
    cx.player
        .as_ref()
        .is_some_and(|p| p.entity_id == who && friend.is(p.uuid))
}

/// Awake (SPECS §2): it goes for whoever woke or hit it, or a monster that hurt its friend (`crate::guard`), waddling
/// fast on its roots, and strikes with its kind's attack every so often: up close, or from afar for a ranged kind, which
/// backs off from one too close. It lets them go past `GIVE_UP` blocks, calmed or given its flower, and never fights its
/// friend.
#[derive(Debug, Default)]
pub(crate) struct Fight {
    cooldown: i32,
}

impl Behaviour for Fight {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let Some((who, _)) = creature::anger::pursued(m, cx, GIVE_UP) else {
            return false;
        };
        if calmed(m.id) || is_its_friend(cx, who, m.id) || holds_its_flower(cx, who, m.id) {
            creature::anger::forget(m.id);
            return false;
        }
        true
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        set_awake(m.id, false);
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some((who, t)) = creature::anger::pursued(m, cx, GIVE_UP) else {
            return;
        };
        set_awake(m.id, true);
        let kind = kinds::of(m.id);
        let (reach, keep) = kind.attack.reach(cx.daylight);
        let (dx, dz) = (t[0] - m.position.x, t[2] - m.position.z);
        let away = dx.hypot(dz).max(0.01);
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        m.yaw = yaw;
        m.body_yaw = yaw;
        m.head_yaw = yaw;
        m.look_at = Some(t);
        self.cooldown -= 1;
        let speed = if kinds::index(m.id) == kinds::AZURE_BLUET {
            QUICK_SPEED
        } else {
            CHASE_SPEED
        };
        let step = if away < keep {
            -speed
        } else if away > reach * 0.9 {
            speed
        } else {
            0.0
        };
        m.velocity.x = dx / away * step;
        m.velocity.z = dz / away * step;
        if away <= reach && self.cooldown <= 0 && sees(cx, m.id, who) {
            ACTIONS.push(Action::Strike {
                flower: m.id,
                target: who,
            });
            self.cooldown = kind.every;
        }
    }
}

/// Befriended and told to sit (SPECS §3): it keeps still where it is, drawn sitting (`crate::SIT`).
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

/// A player near holding its flower in their main hand (SPECS §3): it keeps still and watches the flower.
#[derive(Debug)]
pub(crate) struct Calm;

impl Behaviour for Calm {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        cx.player.as_ref().is_some_and(|p| {
            p.main_hand.as_deref() == Some(kinds::of(m.id).flower)
                && creature::body::distance(p.position.array(), m.position.array()) <= CALMS
        })
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
        m.look_at = cx.player.as_ref().map(|p| p.eye);
    }
}

/// Rooted (SPECS §2): it stands still where it is, as a flower. A wild one wakes at a player who comes near (not in
/// creative, not a spectator), unless it is calm, and an eyeblossom only at night; it goes for them (`Fight`, next
/// tick). A befriended one told to wander roots too.
#[derive(Debug)]
pub(crate) struct Root;

impl Behaviour for Root {
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        m.stop_walking = true;
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
        if creature::friend::of(m.id).is_some() || calmed(m.id) {
            return;
        }
        if kinds::index(m.id) == kinds::EYEBLOSSOM && cx.daylight {
            return;
        }
        let Some(p) = cx.player.as_ref() else {
            return;
        };
        if !p.alive || p.spectator || p.creative {
            return;
        }
        let near = if p.sneaking {
            WAKE_SNEAKING
        } else if p.sprinting {
            WAKE_SPRINTING
        } else {
            WAKE
        };
        if wakes(m.position.array(), p.position.array(), near) && sees(cx, m.id, p.entity_id) {
            creature::anger::provoke(m.id, p.entity_id);
            ACTIONS.push(Action::Woke { flower: m.id });
        }
    }
}

/// Whether a player at `player` is within `near` blocks of a flower at `at` (a block up or down counts as level).
fn wakes(at: [f64; 3], player: [f64; 3], near: f64) -> bool {
    (player[0] - at[0]).hypot(player[2] - at[2]) <= near && (player[1] - at[1]).abs() <= 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_wakes_it_within_its_reach_only() {
        assert!(wakes([0.0; 3], [3.0, 0.5, 0.0], WAKE));
        assert!(!wakes([0.0; 3], [5.0, 0.0, 0.0], WAKE));
        assert!(!wakes([0.0; 3], [1.0, 4.0, 0.0], WAKE), "far above");
        assert!(wakes([0.0; 3], [5.0, 0.0, 0.0], WAKE_SPRINTING));
        assert!(!wakes([0.0; 3], [3.0, 0.0, 0.0], WAKE_SNEAKING));
    }

    #[test]
    fn it_is_awake_only_while_it_fights_and_calm_wears_off() {
        set_awake(8_000_001, true);
        assert!(awake(8_000_001));
        set_awake(8_000_001, false);
        assert!(!awake(8_000_001));
        CALM.set(8_000_002, 2);
        assert!(calmed(8_000_002));
        tick_calm(8_000_002);
        tick_calm(8_000_002);
        assert!(!calmed(8_000_002));
    }
}
