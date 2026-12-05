//! Floating creatures (SPECS §3.10): air-breathing creatures that sit on the water, the seagull, the auk and the
//! crocodile.
//!
//! A floating creature is held at the surface (no gravity, no sinking), bobbing with the waves; its mod's behaviours
//! paddle it across (`paddle`) or let it drift (`Float`). Nothing else: it breathes air, needs no bucket and never
//! dries out, and out of the water its mod walks it on land. Its look on the water is its mod's drawing.
//!
//! One that lives between land and water (the auk, the crocodile) counts its time on the water (`keep`, every tick),
//! makes for the nearest shore after its stay or when its mod says (`Ashore`), and now and then goes back into the
//! water (`ToWater`); `find` picks a place around it, on land (`land`) or on open water (`water`, `deep`).
use crate::body::{Behaviour, Body, Vec3, World};
use crate::flight::heading_of;
use crate::state::EntityMap;

/// How a bird floats, as its mod gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floating {
    /// How deep it sits (blocks of its feet under the surface).
    pub depth: f64,
    /// How high it bobs (blocks over and under its rest) and how fast (radians a tick).
    pub bob: f64,
    pub pace: f64,
    /// Its drift on the water (blocks a tick), and how long it keeps a heading before it turns (ticks).
    pub drift: f64,
    pub turn: (i32, i32),
    /// How fast it paddles where it means to go (blocks a tick).
    pub paddle: f64,
}

impl Floating {
    /// Its neutral values, for a mod's literal to end with (`..Floating::DEFAULT`): the seagull's.
    pub const DEFAULT: Floating = Floating {
        depth: 0.15,
        bob: 0.03,
        pace: 0.1,
        drift: 0.01,
        turn: (60, 180),
        paddle: 0.05,
    };
}

/// The top of the water over `m` (blocks): its last tenth left out, as vanilla's water is drawn.
pub fn surface(m: &Body, cx: &World<'_>) -> f64 {
    m.position.y + crate::aquatic::water_over(cx, m.position.array(), 4) - 0.1
}

/// Holds `m` at the surface this tick, bobbing (no gravity, its height eased to the waves): what moves it across is
/// its behaviour's.
pub fn hold(m: &mut Body, cx: &World<'_>, how: &Floating) {
    m.no_gravity = true;
    let bob = (f64::from(m.age) * how.pace).sin() * how.bob;
    m.velocity.y = ((surface(m, cx) - how.depth + bob - m.position.y) * 0.3).clamp(-0.1, 0.1);
}

/// Paddles `m` at the surface towards `to` (across), at `how.paddle` times `speed`, facing it.
pub fn paddle(m: &mut Body, cx: &World<'_>, how: &Floating, to: [f64; 3], speed: f64) {
    hold(m, cx, how);
    let (dx, dz) = (to[0] - m.position.x, to[2] - m.position.z);
    let n = dx.hypot(dz);
    if n < 0.05 {
        m.velocity.x = 0.0;
        m.velocity.z = 0.0;
        return;
    }
    let v = (how.paddle * speed).min(n);
    m.velocity.x = dx / n * v;
    m.velocity.z = dz / n * v;
    m.yaw = heading_of(dx, dz);
    m.body_yaw = m.yaw;
}

/// Bobbing on the waves: in the water it floats at the surface, drifting slowly, turning now and then.
#[derive(Debug)]
pub struct Float {
    how: &'static Floating,
    drift: [f64; 2],
    wait: i32,
}

impl Float {
    pub fn new(how: &'static Floating) -> Float {
        Float {
            how,
            drift: [0.0; 2],
            wait: 0,
        }
    }
}

impl Behaviour for Float {
    fn can_use(&mut self, m: &mut Body, _: &World<'_>) -> bool {
        m.in_water
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        self.wait -= 1;
        if self.wait <= 0 {
            self.wait = m.random.between(self.how.turn);
            let angle = f64::from(m.random.next_float()) * std::f64::consts::TAU;
            self.drift = [angle.cos() * self.how.drift, angle.sin() * self.how.drift];
            m.yaw = heading_of(self.drift[0], self.drift[1]);
            m.body_yaw = m.yaw;
        }
        hold(m, cx, self.how);
        m.velocity = Vec3 {
            x: self.drift[0],
            y: m.velocity.y,
            z: self.drift[1],
        };
    }
}

/// How long each creature has been on the water (ticks), and how long it stays this time before it makes for land.
static AT_SEA: EntityMap<(i32, i32)> = EntityMap::new();

/// Every tick, from its mod's upkeep: counts `m`'s time on the water (its stay rolled within `stays`, ticks, as it
/// takes to it), and on land gives it its weight back (`hold` takes it off).
pub fn keep(m: &mut Body, stays: (i32, i32)) {
    if !m.in_water {
        m.no_gravity = false;
    }
    let length = m.random.between(stays);
    let mut all = AT_SEA.locked();
    let sea = all.entry(m.id).or_insert((0, length));
    if m.in_water {
        sea.0 += 1;
    } else if m.on_ground {
        *sea = (0, length);
    }
}

/// Whether creature `id` has been on the water past its stay (`keep`).
pub fn stayed(id: u32) -> bool {
    AT_SEA.locked().get(&id).is_some_and(|(at, length)| at > length)
}

/// The top of the column at `x`, `z` near height `y`: the first block that isn't air from 3 blocks over it down to 4
/// under, and its height.
fn top(cx: &World<'_>, x: i32, y: i32, z: i32) -> Option<(i32, String)> {
    (y - 4..=y + 3).rev().find_map(|ty| {
        let block = cx.block([x, ty, z]);
        (block != "minecraft:air" && !block.is_empty()).then_some((ty, block))
    })
}

/// How many of the nearest places `find` chooses among.
const CHOICES: usize = 8;

/// A place within `range` blocks whose top block `wanted` takes (given where it is and its id), the middle of the block
/// over it: one of the `CHOICES` nearest, at random, so that a group doesn't all make for the same spot. Rings outwards,
/// twelve places a ring.
pub fn find(m: &mut Body, cx: &World<'_>, range: i32, wanted: impl Fn([i32; 3], &str) -> bool) -> Option<[f64; 3]> {
    let offset = f64::from(m.random.next_float()) * std::f64::consts::TAU;
    let (y, here) = (m.position.y.floor() as i32, m.position);
    let mut found = Vec::new();
    'rings: for r in (2..=range).step_by(2) {
        for k in 0..12 {
            let angle = offset + f64::from(k) * std::f64::consts::TAU / 12.0;
            let x = (here.x + angle.cos() * f64::from(r)).floor() as i32;
            let z = (here.z + angle.sin() * f64::from(r)).floor() as i32;
            if let Some((ty, block)) = top(cx, x, y, z)
                && wanted([x, ty, z], &block)
            {
                found.push([f64::from(x) + 0.5, f64::from(ty) + 1.0, f64::from(z) + 0.5]);
                if found.len() == CHOICES {
                    break 'rings;
                }
            }
        }
    }
    let pick = m.random.next_int_bound(found.len() as i32)?;
    Some(found[pick as usize])
}

pub fn water(block: &str) -> bool {
    block == "minecraft:water"
}

/// Land to stand on: a top block that isn't water, lava or leaves.
pub fn land(block: &str) -> bool {
    !water(block) && block != "minecraft:lava" && !block.ends_with("leaves")
}

/// Open water at least `depth` blocks deep at `p` (its top block).
pub fn deep(cx: &World<'_>, p: [i32; 3], depth: i32) -> bool {
    (0..depth).all(|d| water(&cx.block([p[0], p[1] - d, p[2]])))
}

/// Back to land: on the water, when its mod's `when` says (after its stay, `stayed`; at night...), it paddles to the
/// nearest shore within `range` blocks and hops up onto it.
#[derive(Debug)]
pub struct Ashore {
    how: &'static Floating,
    range: i32,
    when: fn(&Body, &World<'_>) -> bool,
    to: Option<[f64; 3]>,
    ticks: i32,
}

impl Ashore {
    pub fn new(how: &'static Floating, range: i32, when: fn(&Body, &World<'_>) -> bool) -> Ashore {
        Ashore {
            how,
            range,
            when,
            to: None,
            ticks: 0,
        }
    }
}

impl Behaviour for Ashore {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if !m.in_water || !(self.when)(m, cx) {
            self.to = None;
            return false;
        }
        self.ticks -= 1;
        if self.to.is_none() || self.ticks <= 0 {
            self.to = find(m, cx, self.range, |_, b| land(b));
            self.ticks = 200;
        }
        self.to.is_some()
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        if let Some(to) = self.to {
            paddle(m, cx, self.how, to, 1.0);
            // At the shore: a hop up onto it.
            if crate::body::flat_distance(m.position.array(), to) < 1.6 && to[1] > m.position.y {
                m.velocity.y = 0.42;
                m.no_gravity = false;
            }
        }
    }
}

/// Into the water: on land, when its mod's `when` says, one chance in `one_in` ticks, it walks (at `speed`) to open
/// water at least `depth` blocks deep within `range` blocks, trying 20 seconds.
#[derive(Debug)]
pub struct ToWater {
    range: i32,
    depth: i32,
    one_in: i32,
    speed: f64,
    when: fn(&Body, &World<'_>) -> bool,
    to: Option<[f64; 3]>,
    ticks: i32,
}

impl ToWater {
    pub fn new(range: i32, depth: i32, one_in: i32, speed: f64, when: fn(&Body, &World<'_>) -> bool) -> ToWater {
        ToWater {
            range,
            depth,
            one_in,
            speed,
            when,
            to: None,
            ticks: 0,
        }
    }
}

impl Behaviour for ToWater {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        if m.in_water || !(self.when)(m, cx) {
            self.to = None;
            return false;
        }
        if self.to.is_none() && m.on_ground && m.chance(self.one_in) {
            let depth = self.depth;
            self.to = find(m, cx, self.range, |p, b| water(b) && deep(cx, p, depth));
            self.ticks = 400;
        }
        self.ticks -= 1;
        if self.ticks <= 0 {
            self.to = None;
        }
        self.to.is_some()
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        self.to = None;
        m.stop_walking = true;
    }
    fn tick(&mut self, m: &mut Body, _: &World<'_>) {
        if let Some(to) = self.to
            && self.ticks % 20 == 0
        {
            m.walk_to = Some((to, self.speed));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_on_land_but_not_on_water_or_leaves() {
        assert!(land("minecraft:gravel") && land("minecraft:ice") && land("minecraft:snow"));
        assert!(!land("minecraft:water") && !land("minecraft:oak_leaves") && !land("minecraft:lava"));
    }
}
