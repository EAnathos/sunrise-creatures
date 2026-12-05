//! Where it appears (SPECS §2): anywhere in the End away from the dragon's island, over an island or over the void,
//! always in the air (it never lands). Every `SPAWN_EVERY` ticks, one chance in `SPAWN_CHANCE` for each player in the
//! End (not a spectator) that one comes out `SPAWN_MIN` to `SPAWN_MAX` blocks from them, `ABOVE` blocks over the
//! ground there (or at `OVER_THE_VOID` at least, over the void), unless another is already within `CAP_NEAR` blocks.
//! Its content declares no spawns of its own: this is its only way in.
use creature::territory::Ground;
use mod_api::{Compound, DimensionKey, LevelRef, ServerHost};

use crate::KIND;

const SPAWN_EVERY: u32 = 1200;
const SPAWN_CHANCE: u64 = 4;
const SPAWN_MIN: f64 = 40.0;
const SPAWN_MAX: f64 = 72.0;
const CAP_NEAR: f64 = 128.0;
/// How far from the End's centre none comes out (blocks): the dragon's island.
const CENTRE: f64 = 160.0;
/// How high over the ground, or the void, it comes out (blocks).
const ABOVE: f64 = 14.0;
const OVER_THE_VOID: f64 = 72.0;
/// How far down from the player's height the ground is looked for.
const DEPTH: i32 = 80;

static TICKS: std::sync::Mutex<u32> = std::sync::Mutex::new(0);

/// From the mod's `level_tick_post`, in the End.
pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    use creature::sync::Locked;
    if level.dimension() != DimensionKey::END {
        return;
    }
    {
        let mut t = TICKS.locked();
        *t += 1;
        if *t < SPAWN_EVERY {
            return;
        }
        *t = 0;
    }
    let Some(dimension) = level.dimension().id(&*host) else {
        return;
    };
    let mut random = creature::colours::Random::new(level.game_time(&*host).unwrap_or(0) as u32);
    let players: Vec<[f64; 3]> = host
        .players()
        .server_players()
        .into_iter()
        .filter(|p| p.level(&*host) == Some(level) && p.is_spectator(&*host) != Some(true))
        .filter_map(|p| p.entity().position(&*host))
        .collect();
    for p in players {
        if !random.next().is_multiple_of(SPAWN_CHANCE) || near(&*host, level, p) {
            continue;
        }
        let angle = ((random.next() % 3600) as f64 / 10.0).to_radians();
        let distance = SPAWN_MIN + (random.next() % 1000) as f64 / 1000.0 * (SPAWN_MAX - SPAWN_MIN);
        let (x, z) = (p[0] + angle.cos() * distance, p[2] + angle.sin() * distance);
        if x.hypot(z) < CENTRE {
            continue;
        }
        let top = p[1].floor() as i32 + 16;
        let column = Ground::new(&*host, level);
        let ground = (top - DEPTH..=top)
            .rev()
            .find(|&y| {
                let block = column.block([x.floor() as i32, y, z.floor() as i32]);
                !block.is_empty() && !block.ends_with("air")
            })
            .map(|y| f64::from(y + 1));
        let y = ground.map_or(p[1].max(OVER_THE_VOID), |g| g + ABOVE);
        let _ = host.summon(&dimension, KIND, [x, y, z], Compound::new());
    }
}

/// Whether one is already within `CAP_NEAR` blocks of `at`.
fn near(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    let r = CAP_NEAR;
    level
        .entities_in(
            host,
            [at[0] - r, at[1] - r, at[2] - r],
            [at[0] + r, at[1] + r, at[2] + r],
        )
        .unwrap_or_default()
        .into_iter()
        .any(|e| e.kind(host).is_some_and(|k| k.id(host) == KIND))
}
