//! Babies, growth and breeding (SPECS §6.3): a creature's age, saved on it (`creature:age`): negative while young,
//! counting up to 0 (grown), and after breeding a pause counting down to 0. Fed in love by its owner (the mod's
//! right-click, `fall_in_love`), a grown tamed creature looks for another of its kind in love (`Mate`); close, they have
//! a baby, tamed to the first one's owner and inheriting their stats (`creature::stats`), and wait. Feeding a young one
//! makes it grow faster (`feed_young`). Users: the Vulture, the Elephant.
//!
//! A kind that **lays** (`Breeding::lays`: the Gecko) brings an egg instead of a baby: its mod's egg entity, carrying its
//! owner (the friend attachment) and its age (counting up from `-hatch` to 0, as a young one's), so that it hatches
//! after a reload too. The mod ticks its eggs (`tick`, `friend::tick`) and, when one is due, `hatch`es it into a young
//! one; `lay` lays one from the mod's own item.
//!
//! A mod calls `tick` from its creature's tick (its age read the first time, or taken from an older save of the mod's,
//! `legacy`), `births` from its kind's tick, and reads `age`, `growth`, `is_young`.
use std::sync::Mutex;

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, ServerHost, Tag};

use crate::body::{Behaviour, Body, World};
use crate::state::{EntityMap, EntitySet};
use crate::sync::Locked;

/// A kind's breeding and growth: its id, how long its young take to grow up, its parents' pause after a baby, how
/// long love lasts, how much a meal speeds a young one (ticks); how far it looks for a partner, how near they breed
/// (blocks), how fast it walks to them (a share of its speed); its stats' ranges, for a baby's.
#[derive(Clone, Copy, Debug)]
pub struct Breeding {
    pub kind: &'static str,
    pub young: i32,
    pub pause: i32,
    pub love: i32,
    pub meal: i32,
    pub search: f64,
    pub near: f64,
    pub pace: f64,
    pub stats: Option<&'static crate::stats::Ranges>,
    /// The egg entity it lays instead of bearing a baby, if it lays (`gecko:gecko_egg`), and how long the egg takes to
    /// hatch (ticks).
    pub lays: Option<&'static str>,
    pub hatch: i32,
    /// The egg item a breeding pair drops beside the mother instead of bearing a baby (the birds': `auk:auk_egg`),
    /// carrying its owner and stats (`egg_stack`), to hatch in the incubator; a wild one may drop one as it dies
    /// (`wild_egg`).
    pub egg: Option<&'static str>,
    /// Whether two of its kind may pair (by entity id), for a kind of two sexes (the blackbird's male and female);
    /// none, any two may.
    pub pairs: Option<fn(u32, u32) -> bool>,
}

impl Breeding {
    /// Its neutral values, for a mod's literal to end with (`..Breeding::DEFAULT`).
    pub const DEFAULT: Breeding = Breeding {
        kind: "",
        young: 24_000,
        pause: 6_000,
        love: 600,
        meal: 1_200,
        search: 8.0,
        near: 2.0,
        pace: 1.0,
        stats: None,
        lays: None,
        hatch: 24_000,
        egg: None,
        pairs: None,
    };
}

static AGE: AttachmentType<i32> = AttachmentType {
    namespace: "creature",
    name: "age",
    default: || 0,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

/// From the library's `register`: the age's attachment is declared.
pub(crate) fn declare(r: &mut dyn mod_api::Registrar) {
    let _ = r.register_attachment_type("creature:age", false);
}

fn encode(age: &i32) -> Result<Compound, AttachmentError> {
    Ok([("Age".into(), Tag::Int(*age))].into())
}

fn decode(c: &Compound) -> Result<i32, AttachmentError> {
    Ok(match c.get(&"Age".into()) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    })
}

/// Each creature's age and the ticks of love it has left, once read; whether its age is to be saved.
#[derive(Clone, Copy, Debug, Default)]
struct Known {
    age: i32,
    love: i32,
    dirty: bool,
}

static KNOWN: EntityMap<Known> = EntityMap::new();
/// Creatures that bred this time, until out of love: one baby a pair.
static BRED: EntitySet = EntitySet::new();

/// How often an age is saved while it counts (ticks), besides when it changes otherwise.
const SAVE_EVERY: i32 = 1_200;

/// Its age (0 grown; negative young, until it reaches 0; positive a pause after breeding). 0 until read.
pub fn age(id: u32) -> i32 {
    KNOWN.locked().get(&id).map_or(0, |k| k.age)
}

/// Whether it is still young.
pub fn is_young(id: u32) -> bool {
    age(id) < 0
}

/// How far it has grown: 0 at birth, 1 grown up (a pause is grown up).
pub fn growth(id: u32, how: &Breeding) -> f32 {
    growth_of(age(id), how)
}

fn growth_of(age: i32, how: &Breeding) -> f32 {
    if age < 0 {
        (1.0 + age as f32 / how.young.max(1) as f32).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Whether it is in love now.
pub fn in_love(id: u32) -> bool {
    KNOWN.locked().get(&id).is_some_and(|k| k.love > 0)
}

/// Fed by its owner: grown and not resting from breeding, it falls in love for `how.love` ticks. Whether it did.
pub fn fall_in_love(id: u32, how: &Breeding) -> bool {
    let mut all = KNOWN.locked();
    let Some(k) = all.get_mut(&id).filter(|k| k.age == 0 && k.love == 0) else {
        return false;
    };
    k.love = how.love;
    true
}

/// Fed while young: it grows `how.meal` ticks older at once. Whether it was young.
pub fn feed_young(id: u32, how: &Breeding) -> bool {
    let mut all = KNOWN.locked();
    let Some(k) = all.get_mut(&id).filter(|k| k.age < 0) else {
        return false;
    };
    k.age = (k.age + how.meal).min(-1);
    k.dirty = true;
    true
}

/// What its tick saw happen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grew {
    /// Nothing new.
    No,
    /// It grew up this tick.
    Up,
}

/// From the mod's tick, for each of its creatures: its age read the first time (or an older save's, `legacy`), then
/// counted (a young one up, a pause down, love down), and saved now and then.
pub fn tick(host: &mut dyn ServerHost, id: u32, legacy: impl FnOnce(&mut dyn ServerHost) -> Option<i32>) -> Grew {
    // Its age read the first time, without the lock held while the game is asked.
    let known = KNOWN.locked().contains_key(&id);
    if !known {
        // Not readable yet (its first tick after loading): next tick.
        let Ok(saved) = AGE.get_existing(host, Holder::Entity(id)) else {
            return Grew::No;
        };
        let (age, dirty) = match saved {
            Some(age) => (age, false),
            None => legacy(host).map_or((0, false), |age| (age, true)),
        };
        KNOWN.locked().insert(id, Known { age, love: 0, dirty });
        return Grew::No;
    }
    // Counted under the lock (a hook's change, fed or in love, is in what it reads), saved after.
    let (grew, save, loveless) = {
        let mut all = KNOWN.locked();
        let Some(k) = all.get_mut(&id) else {
            return Grew::No;
        };
        let was = k.age;
        k.age -= k.age.signum();
        k.love = (k.love - 1).max(0);
        let grew = if was < 0 && k.age == 0 { Grew::Up } else { Grew::No };
        let save = k.dirty || (k.age != 0 && k.age % SAVE_EVERY == 0) || (was != 0 && k.age == 0);
        k.dirty = false;
        (grew, save.then_some(k.age), k.love == 0)
    };
    if loveless {
        BRED.locked().remove(&id);
    }
    if let Some(age) = save {
        let _ = AGE.set(host, Holder::Entity(id), age);
    }
    grew
}

/// A baby to bring into the world: its kind, where, its owner, its stats.
struct Birth {
    how: &'static Breeding,
    at: [f64; 3],
    owner: Option<u128>,
    stats: Option<crate::stats::Stats>,
}

static BIRTHS: Mutex<Vec<Birth>> = Mutex::new(Vec::new());

/// From the kind's tick: its babies waiting to be born (`how.kind`'s), brought into the world in `dimension`. Their
/// ids, with the owner each was born to.
pub fn births(host: &mut dyn ServerHost, dimension: &str, how: &Breeding) -> Vec<(u32, Option<u128>)> {
    let births: Vec<Birth> = {
        let mut all = BIRTHS.locked();
        let (mine, rest) = std::mem::take(&mut *all)
            .into_iter()
            .partition(|b| b.how.kind == how.kind);
        *all = rest;
        mine
    };
    let mut born = Vec::new();
    for b in births {
        // A layer of egg items: the egg drops beside the mother.
        if let Some(item) = b.how.egg {
            if let (Some(level), Some(stack)) = (host.level(dimension), egg_stack(&*host, item, b.owner, b.stats)) {
                crate::hand::drop_stack(host, level, [b.at[0], b.at[1] + 0.3, b.at[2]], stack);
            }
            continue;
        }
        let kind = b.how.lays.unwrap_or(b.how.kind);
        let wait = if b.how.lays.is_some() { b.how.hatch } else { b.how.young };
        if let Some(id) = bring(host, dimension, kind, b.at, wait, b.owner, b.stats) {
            born.push((id, b.owner));
        }
    }
    born
}

/// A creature (or an egg) of `kind` brought into the world at `at`, its age `-wait`, befriended to `owner`, with
/// `stats`.
fn bring(
    host: &mut dyn ServerHost,
    dimension: &str,
    kind: &str,
    at: [f64; 3],
    wait: i32,
    owner: Option<u128>,
    stats: Option<crate::stats::Stats>,
) -> Option<u32> {
    let id = host.summon(dimension, kind, at, Compound::new())?;
    let _ = AGE.set(host, Holder::Entity(id), -wait);
    KNOWN.locked().remove(&id);
    if let Some(owner) = owner {
        crate::friend::befriend(host, id, owner);
    }
    if let Some(stats) = stats {
        crate::stats::set(host, id, stats);
    }
    Some(id)
}

/// An egg of a kind that lays (`how.lays`) put at `at` (its mod's egg item placed), owned by `owner`: it hatches after
/// `how.hatch` ticks. Its id.
pub fn lay(
    host: &mut dyn ServerHost,
    dimension: &str,
    how: &Breeding,
    at: [f64; 3],
    owner: Option<u128>,
) -> Option<u32> {
    bring(host, dimension, how.lays?, at, how.hatch, owner, None)
}

/// A young one of `how.kind` at `at`, befriended to `owner`, with `stats`: an egg hatched in the incubator
/// (`incubator`). Its id.
pub fn born(
    host: &mut dyn ServerHost,
    dimension: &str,
    how: &Breeding,
    at: [f64; 3],
    owner: Option<u128>,
    stats: Option<crate::stats::Stats>,
) -> Option<u32> {
    bring(host, dimension, how.kind, at, how.young, owner, stats)
}

/// Egg item `item` carrying its owner and its chick's stats, in its item data (`minecraft:custom_data`:
/// `creature: {friend, health, pace}`, as a glass jar's): a laid egg's (its parents' friend), or a wild one's (none).
pub fn egg_stack(
    host: &dyn mod_api::Host,
    item: &str,
    owner: Option<u128>,
    stats: Option<crate::stats::Stats>,
) -> Option<mod_api::ItemStack> {
    let mut data = Vec::new();
    if let Some(owner) = owner {
        let f = crate::friend::ints(owner);
        data.push(format!("friend:[I;{},{},{},{}]", f[0], f[1], f[2], f[3]));
    }
    if let Some(s) = stats {
        data.push(format!("health:{}f,pace:{}f", s.health, s.pace));
    }
    let components = if data.is_empty() {
        String::new()
    } else {
        format!(
            ",components:{{\"minecraft:custom_data\":{{{}:{{{}}}}}}}",
            crate::jar::DATA,
            data.join(",")
        )
    };
    host.item_from_snbt(&format!("{{id:{},count:1{components}}}", crate::jar::quoted(item)))
}

/// What an egg item carries (`egg_stack`): its owner and its chick's stats.
pub fn egg_contents(stack: &mod_api::ItemStack) -> (Option<[i32; 4]>, Option<crate::stats::Stats>) {
    let data = stack
        .components()
        .and_then(|c| match c.as_nbt().get(&"minecraft:custom_data".into()) {
            Some(Tag::Compound(custom)) => match custom.get(&crate::jar::DATA.into()) {
                Some(Tag::Compound(d)) => Some(d.clone()),
                _ => None,
            },
            _ => None,
        });
    let Some(d) = data else {
        return (None, None);
    };
    let friend = match d.get(&"friend".into()) {
        Some(Tag::IntArray(a)) if a.len() == 4 => Some([a[0], a[1], a[2], a[3]]),
        _ => None,
    };
    let float = |k: &str| match d.get(&k.into()) {
        Some(Tag::Float(bits)) => Some(f32::from_bits(*bits)),
        _ => None,
    };
    let stats = float("health")
        .zip(float("pace"))
        .map(|(health, pace)| crate::stats::Stats { health, pace });
    (friend, stats)
}

/// From a mod's `entity_interact`, on the server: its friend's right-click with one of `foods` (its love food) feeds
/// creature `entity` (of a kind breeding as `how`): a grown one falls in love (`fall_in_love`), a young one grows faster
/// (`feed_young`); one of the food is used up (not in creative), hearts show. Whether it ate (else the click goes on to
/// the friend's sit or follow, `friend::right_click`).
pub fn feed(
    host: &mut dyn ServerHost,
    event: &mod_api::EntityInteractEvent<'_>,
    how: &Breeding,
    foods: &[&str],
) -> bool {
    let Some(stack) = event.stack.filter(|s| s.count() > 0) else {
        return false;
    };
    if !foods.contains(&crate::hand::id(&*host, stack).as_str()) {
        return false;
    }
    let (Some(player), Ok(id)) = (host.players().acting_player(), u32::try_from(event.entity)) else {
        return false;
    };
    if !crate::friend::of(id).is_some_and(|f| f.is(player.uuid())) {
        return false;
    }
    if !(fall_in_love(id, how) || feed_young(id, how)) {
        return false;
    }
    crate::hand::use_one(host, player, event.hand);
    if let Some((level, at)) = crate::mob::place(&*host, id, 0.6) {
        crate::particles::puff(host, level, "minecraft:heart", at, 0.3, 4);
    }
    true
}

/// A wild one's egg (common/SPECS.md §3.21): one chance in this many, as it dies, that it drops one.
const WILD_EGG: u32 = 20;

/// From a mod's `living_death`, for a creature of a kind that lays egg items (`how.egg`): a wild, grown one drops an egg
/// with no owner, one time in `WILD_EGG`.
pub fn wild_egg(host: &mut dyn ServerHost, id: u32, how: &Breeding) {
    let Some(item) = how.egg else {
        return;
    };
    if crate::friend::of(id).is_some() || is_young(id) {
        return;
    }
    let Some(e) = host.entity(id) else {
        return;
    };
    let roll = (e.tick_count(&*host).unwrap_or(0) as u32 ^ id.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85EB_CA6B);
    if !(roll >> 16).is_multiple_of(WILD_EGG) {
        return;
    }
    let (Some(at), Some(level)) = (e.position(&*host), e.level(&*host)) else {
        return;
    };
    if let Some(stack) = egg_stack(&*host, item, None, None) {
        crate::hand::drop_stack(host, level, [at[0], at[1] + 0.3, at[2]], stack);
    }
}

/// Egg `egg`, due (its `tick` said `Grew::Up`), hatches: a young one of `how.kind` where it was, befriended to its owner,
/// with its stats; the egg is gone. The young one's id.
pub fn hatch(host: &mut dyn ServerHost, dimension: &str, how: &Breeding, egg: u32) -> Option<u32> {
    let e = host.entity(egg)?;
    let at = e.position(&*host)?;
    let owner = crate::friend::of(egg).map(|f| crate::friend::uuid(f.uuid));
    let stats = crate::stats::of(egg);
    e.discard(host);
    crate::state::forget(egg);
    bring(host, dimension, how.kind, at, how.young, owner, stats)
}

/// Breeding (`Breeding`): grown, tamed and in love, it walks to the nearest other of its kind in love and tamed (or
/// flies, one that never lands: `flying`); close, the one with the smaller id brings a baby, and both wait.
pub struct Mate {
    how: &'static Breeding,
    partner: Option<u32>,
    /// A flier's wings (the Aether-Maw's): it flies to its partner and hovers by it rather than walk.
    wings: Option<&'static crate::flight::Wings>,
    flight: crate::flight::Flight,
}

impl std::fmt::Debug for Mate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mate")
            .field("partner", &self.partner)
            .field("flying", &self.wings.is_some())
            .finish()
    }
}

impl Mate {
    pub fn new(how: &'static Breeding) -> Mate {
        Mate {
            how,
            partner: None,
            wings: None,
            flight: crate::flight::Flight::default(),
        }
    }

    /// A flier's breeding (one that never lands, the Aether-Maw): it flies to its partner on `wings`, and hovers by it.
    pub fn flying(how: &'static Breeding, wings: &'static crate::flight::Wings) -> Mate {
        Mate {
            wings: Some(wings),
            ..Mate::new(how)
        }
    }

    /// The nearest other of its kind, in love and tamed.
    fn find(&self, m: &Body, cx: &World<'_>) -> Option<u32> {
        let host = cx.host();
        let r = self.how.search;
        let (x, y, z) = (m.position.x, m.position.y, m.position.z);
        cx.ground
            .level
            .entities_in(host, [x - r, y - r, z - r], [x + r, y + r, z + r])
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.id() != m.id && e.kind(host).is_some_and(|k| k.id(host) == self.how.kind))
            .filter(|e| in_love(e.id()) && crate::friend::of(e.id()).is_some())
            .filter(|e| self.how.pairs.is_none_or(|pairs| pairs(m.id, e.id())))
            .filter_map(|e| Some((e.id(), e.position(host)?)))
            .map(|(id, at)| (id, (at[0] - x).powi(2) + (at[2] - z).powi(2)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}

impl Behaviour for Mate {
    fn can_use(&mut self, m: &mut Body, cx: &World<'_>) -> bool {
        let ready = crate::friend::of(m.id).is_some() && in_love(m.id) && age(m.id) == 0;
        if !ready {
            self.partner = None;
            return false;
        }
        if self.partner.is_none() {
            self.partner = self.find(m, cx);
        }
        self.partner.is_some()
    }
    fn stop(&mut self, m: &mut Body, _: &World<'_>) {
        self.partner = None;
        m.stop_walking = true;
        if self.wings.is_some() {
            self.flight.land(m);
        }
    }
    fn tick(&mut self, m: &mut Body, cx: &World<'_>) {
        let Some(partner) = self.partner else {
            return;
        };
        let Some(at) = cx.host().entity(partner).and_then(|e| e.position(cx.host())) else {
            self.partner = None;
            return;
        };
        m.look_at = Some(at);
        let d2 = (at[0] - m.position.x).powi(2) + (at[2] - m.position.z).powi(2);
        if let Some(wings) = self.wings {
            let yaw = crate::flight::heading_of(at[0] - m.position.x, at[2] - m.position.z);
            if d2 > (self.how.near * 3.0).powi(2) {
                self.flight.fly_to(m, at, wings);
            } else {
                // Beside it, on its own side, rather than into it.
                let (dx, dz) = (m.position.x - at[0], m.position.z - at[2]);
                let n = dx.hypot(dz).max(0.01);
                let k = self.how.near * 0.8;
                self.flight
                    .hover(m, [at[0] + dx / n * k, at[1], at[2] + dz / n * k], yaw, wings);
            }
        } else if d2 > self.how.near * self.how.near {
            m.walk_to = Some((at, self.how.pace));
            return;
        }
        if d2 > self.how.near * self.how.near {
            return;
        }
        // Both see each other close; the one with the smaller id brings the baby, both wait.
        let first = {
            let mut bred = BRED.locked();
            let first = !bred.contains(&m.id) && !bred.contains(&partner);
            bred.insert(m.id);
            bred.insert(partner);
            first
        };
        if first {
            let rolls = [m.random.next_float(), m.random.next_float()];
            let stats = self.how.stats.map(|ranges| {
                let parent = |id: u32| crate::stats::of(id).unwrap_or_else(|| crate::stats::roll(ranges, [0.5, 0.5]));
                crate::stats::inherit(ranges, parent(m.id), parent(partner), rolls)
            });
            BIRTHS.locked().push(Birth {
                how: self.how,
                at: [m.position.x, m.position.y, m.position.z],
                owner: crate::friend::of(m.id).map(|f| crate::friend::uuid(f.uuid)),
                stats,
            });
        }
        for id in [m.id, partner] {
            if let Some(k) = KNOWN.locked().get_mut(&id) {
                k.love = 0;
                k.age = self.how.pause;
                k.dirty = true;
            }
        }
        self.partner = None;
        m.stop_walking = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOW: Breeding = Breeding {
        young: 1_000,
        ..Breeding::DEFAULT
    };

    #[test]
    fn a_young_one_grows_from_nothing_to_grown_and_a_pause_is_grown() {
        assert_eq!(growth_of(-1_000, &HOW), 0.0);
        assert!((growth_of(-500, &HOW) - 0.5).abs() < 1e-6);
        assert_eq!(growth_of(0, &HOW), 1.0);
        assert_eq!(growth_of(300, &HOW), 1.0);
    }

    #[test]
    fn an_age_is_saved_and_read_back() {
        assert_eq!(decode(&encode(&-24_000).unwrap()).unwrap(), -24_000);
    }
}
