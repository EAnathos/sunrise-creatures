//! Living Flowers (SPECS.md): flowers that are not quite flowers, of the Sunrise Creatures series.
//!
//! A living flower is a copy of the wandering trader drawn with its kind's own model (`model_*.rs`, one per flower
//! shape, the tulips and the dandelions sharing theirs, a texture each). Its **kind** (SPECS §2.1, `kinds`) is its look,
//! rolled by its biome as the library's looks are, saved on it. It spawns among the flowers of its biome (the library's
//! spawning of small creatures, on given blocks) and stands rooted, its petals closed over its face; a player who comes
//! near wakes it, and it goes for them with its kind's attack (`life`, `strike`). Its own flower calms it, and one
//! chance in 3 befriends it: then it follows its friend, sits when told, guards them from monsters and can be potted
//! (`pot`). Killed, it drops its flower.
//!
//! Its box is a small flower's (`SIZE`), a tall one's larger (`TALL`, its `minecraft:scale`); its client box is as tall
//! as it is (`client_box`), and the crosshair picks it by its outline (`creature::pick`).
// The library's settings are built with `..Type::DEFAULT` even when every field is given: a field the library adds
// later then takes its default (docs/CONVENTIONS.md, "Library structs").
#![allow(clippy::needless_update)]
mod kinds;
mod life;
mod model_allium;
mod model_azure_bluet;
mod model_blue_orchid;
mod model_cornflower;
mod model_dandelion;
mod model_eyeblossom;
mod model_lilac;
mod model_lily_of_the_valley;
mod model_oxeye_daisy;
mod model_peony;
mod model_pitcher_plant;
mod model_poppy;
mod model_rose_bush;
mod model_sunflower;
mod model_torchflower;
mod model_tulip;
mod model_wither_rose;
mod pot;

use std::sync::Arc;

use creature::bestiary::{Fact, Species};
use creature::queue::Queue;
use creature::state::EntityMap;
use creature::territory::Ground;
use kinds::{Attack, KINDS, SCHEME};
use life::Action;
use mod_api::{
    BlockEntityDrawContext, BreakBlockEvent, EntityInteractEvent, EntityJoinLevelEvent, EntityRenderState,
    EntityRenderer, EntityTickPostEvent, Flow, Hand, HitHost, Hooks, HostSide, InteractionResult, LevelRef,
    LivingDeathEvent, LivingIncomingDamageEvent, PlayerRef, RegisterEntityRenderersEvent, Registrar,
    RegistrationContext, ServerHost, SoundSource,
};

pub const KIND: &str = "living_flowers:living_flower";

/// A small flower's box (blocks, SPECS §1), drawn at its model's size; a tall one's is `TALL` times as large.
const SIZE: creature::mob::Size = creature::mob::Size {
    width: 0.4,
    height: 0.85,
    eye_height: 0.7,
};
const TALL: f32 = 1.75;
/// Its client box's height (the template's, a trader's 1.95 blocks, scaled: `client_box`), a small flower's.
const CLIENT_HEIGHT: f32 = 0.85;
/// Where the crosshair picks it (`creature::pick`: its client box, scaled as low, is narrow), a small flower's.
const OUTLINE: creature::pick::Outline = creature::pick::Outline {
    side: 0.25,
    depth: 0.25,
    height: 0.9,
    ..creature::pick::Outline::DEFAULT
};
/// Its health and pace, as its content file sets them (a tall one's health twice: `TALL_HEALTH`).
const HEALTH: f64 = 10.0;
const TALL_HEALTH: f64 = 20.0;
const SPEED: f64 = 0.25;

/// Where it lives (SPECS §2.1): its kinds' biomes.
const BIOMES: &[&str] = &[
    "minecraft:plains",
    "minecraft:sunflower_plains",
    "minecraft:meadow",
    "minecraft:flower_forest",
    "minecraft:forest",
    "minecraft:swamp",
    "minecraft:soul_sand_valley",
    "minecraft:pale_garden",
];

/// When it is about (the library's spawning takes a small flier's hours; it doesn't fly): day and night (SPECS §2).
static HOURS: creature::flutter::Kind = creature::flutter::Kind {
    hours: creature::flutter::Hours::Always,
    speed: 0.0,
    height: (0.0, 0.0),
    flight: (1, 2),
    rest: (1, 2),
    wander: 0.0,
    drawn_to_light: false,
    lands_on_flowers: false,
    takeoff: None,
    ..creature::flutter::Kind::DEFAULT
};

/// 1 or 2 together, up to 3 within 48 blocks of a player (SPECS §2).
static SPAWNING: creature::flutter::Spawning = creature::flutter::Spawning {
    kind: KIND,
    flight: &HOURS,
    biomes: BIOMES,
    group: (1, 2),
    cap: 3,
    chance: 6,
    ..creature::flutter::Spawning::DEFAULT
};

/// The ground a flower grows on.
const SOILS: &[&str] = &[
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:podzol",
    "minecraft:coarse_dirt",
    "minecraft:moss_block",
    "minecraft:pale_moss_block",
    "minecraft:mud",
    "minecraft:soul_sand",
    "minecraft:soul_soil",
];
/// How far from a vanilla flower it comes out (blocks, each way).
const AMONG: i32 = 3;

/// Whether `block` is one of the vanilla flowers it hides among.
fn is_flower(block: &str) -> bool {
    KINDS.iter().any(|k| k.flower == block) || block == "minecraft:closed_eyeblossom"
}

/// It comes out on a flower's ground, among the vanilla flowers (SPECS §2): one within `AMONG` blocks.
fn spawns_on(ground: Ground<'_>, p: [i32; 3]) -> bool {
    if !SOILS.contains(&ground.block(p).as_str()) || !ground.block([p[0], p[1] + 1, p[2]]).ends_with(":air") {
        return false;
    }
    (-AMONG..=AMONG).any(|dx| (-AMONG..=AMONG).any(|dz| is_flower(&ground.block([p[0] + dx, p[1] + 1, p[2] + dz]))))
}

const AMBUSH_FACT: &str = "ambush";
/// Befriending it teaches nothing in the guide: `try_befriend` notes this, which no fact shows.
const FLOWER_FACT: &str = "flower";
pub(crate) const POT_FACT: &str = "pot";
const GUARD_FACT: &str = "guard";

/// Its page (SPECS §5): the biomes met in, its kinds met (its looks), its facts.
static BESTIARY: Species = Species {
    id: KIND,
    biomes: BIOMES,
    wild: |id| creature::friend::of(id).is_none(),
    facts: &[
        Fact {
            id: AMBUSH_FACT,
            item: "minecraft:poppy",
            key: "bestiary.living_flowers.ambush",
        },
        Fact {
            id: POT_FACT,
            item: pot::FLOWER_POT,
            key: "bestiary.living_flowers.pot",
        },
        Fact {
            id: GUARD_FACT,
            item: "minecraft:iron_sword",
            key: "bestiary.living_flowers.guard",
        },
    ],
    icon: "living_flowers:living_flower_spawn_egg",
    scheme: Some(&SCHEME),
    rarity: creature::bestiary::Rarity::Uncommon,
    draw: |draw, look| {
        let index = look.map_or(0, |l| l.pattern);
        let k = kinds::kind(index);
        draw.push();
        draw.scale([kinds::drawn(index); 3]);
        creature::model::draw(draw, k.model, k.texture, &|part| pose(part, &Frame::AWAKE));
        draw.pop();
    },
    draw_scale: 1.0,
    draw_lift: 0.0,
    ..Species::DEFAULT
};

/// Following its friend on foot (SPECS §3, the library's `Follow`): past 5 blocks it goes to them, stops within 2,
/// comes to them past 24.
static FOLLOWING: creature::friend::Following = creature::friend::Following {
    follow: 5.0,
    near: 2.0,
    teleport: 24.0,
    speed: 1.3,
    ..creature::friend::Following::DEFAULT
};

/// Its box's scale, its client box's (`creature::mob::client_box_scale`) times its kind's size (a tall one's larger),
/// set when it differs (SPECS §1); a tall one's health too.
fn client_box(host: &mut dyn ServerHost, id: u32) {
    let k = kinds::of(id);
    let size = if k.tall { TALL } else { 1.0 };
    let scale = f64::from(creature::mob::client_box_scale(KIND) * size);
    let Some(living) = host.entity(id).and_then(|e| host.living(e)) else {
        return;
    };
    if living
        .attribute_base(&*host, "minecraft:scale")
        .is_some_and(|s| (s - scale).abs() > 0.01)
    {
        living.set_attribute_base(host, "minecraft:scale", scale);
        if k.tall {
            living.set_attribute_base(host, "minecraft:max_health", TALL_HEALTH);
        }
    }
}

/// From `entity_tick_post`, for each living flower: its kind, its box, its friend and its calm, its guarding, its
/// kind's own upkeep, its behaviours (the library's tick of small creatures: despawning far from players unless
/// befriended), what they queued.
fn tick(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    creature::colours::tick(host, id, &SCHEME);
    client_box(host, id);
    creature::friend::tick(host, id);
    life::tick_calm(id);
    guard(host, id);
    upkeep(host, dimension, id);
    creature::flutter::tick_post(host, dimension, KIND, id, || {
        vec![
            Box::new(life::Fight::default()),
            Box::new(life::Stay),
            Box::new(creature::friend::Follow::new(&FOLLOWING)),
            Box::new(life::Calm),
            Box::new(life::Root),
        ]
    });
    for action in life::actions() {
        act(host, dimension, action);
    }
    // Every rose bush's thorns owed since the last tick, whichever flower ticks first.
    for (flower, attacker) in THORNS.take() {
        if let (Some(me), Some(them)) = (host.entity(flower), host.entity(attacker)) {
            them.hurt(host, "minecraft:thorns", THORNS_DAMAGE, Some(me), Some(me));
        }
    }
}

/// How far it guards its friend (blocks): a monster that hurt them within this is its target (SPECS §3).
const GUARDS: f64 = 16.0;

/// A befriended flower following its friend, with no target yet: the monster that last hurt its friend (as a tamed
/// wolf does), if it is near.
fn guard(host: &mut dyn ServerHost, id: u32) {
    let Some(friend) = creature::friend::of(id).filter(|f| f.following()) else {
        return;
    };
    if creature::anger::target(id).is_some() {
        return;
    }
    let Some(player) = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| friend.is(p.uuid()))
    else {
        return;
    };
    let Some(attacker) = host.living(player.entity()).and_then(|l| l.last_attacker(&*host)) else {
        return;
    };
    let monster = attacker.classification(&*host) == Some(mod_api::MobCategory::Monster);
    let (Some(a), Some(me)) = (
        attacker.position(&*host),
        host.entity(id).and_then(|e| e.position(&*host)),
    ) else {
        return;
    };
    if monster && creature::body::distance(a, me) <= GUARDS {
        creature::anger::provoke(id, attacker.id());
    }
}

/// How often the oxeye daisy's healing comes (ticks), how far (blocks) and for how long (ticks of Regeneration); how
/// often the golden dandelion shimmers (ticks).
const HEAL_EVERY: u64 = 40;
const HEALS: f64 = 6.0;
const HEAL_FOR: i32 = 60;
const SHIMMER_EVERY: u64 = 10;

/// Its kind's own upkeep: the oxeye daisy, awake, makes the living flowers near regenerate; the golden dandelion
/// shimmers; the allium's lobbed balls fly on and burst.
fn upkeep(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    let Some(e) = host.entity(id) else {
        return;
    };
    let (Some(at), Some(level)) = (e.position(&*host), e.level(&*host)) else {
        return;
    };
    let age = e.tick_count(&*host).unwrap_or(0) as u64;
    let index = kinds::index(id);
    if index == kinds::OXEYE_DAISY && life::awake(id) && age.is_multiple_of(HEAL_EVERY) {
        let r = HEALS;
        let near = level
            .entities_in(
                &*host,
                [at[0] - r, at[1] - r, at[2] - r],
                [at[0] + r, at[1] + r, at[2] + r],
            )
            .unwrap_or_default();
        for other in near {
            if other.kind(&*host).is_some_and(|k| k.id(&*host) == KIND) {
                creature::mob::give_effect(host, other.id(), "minecraft:regeneration", HEAL_FOR);
            }
        }
        creature::particles::puff(
            host,
            level,
            "minecraft:happy_villager",
            [at[0], at[1] + 0.8, at[2]],
            0.4,
            4,
        );
    }
    if index == kinds::GOLDEN_DANDELION && age.is_multiple_of(SHIMMER_EVERY) {
        creature::particles::puff(host, level, "minecraft:wax_on", [at[0], at[1] + 0.7, at[2]], 0.25, 2);
    }
    lobs(host, dimension, level, id);
}

/// What the rose bush's thorns owe: (rose bush, who hit it), from the damage hook, dealt by its tick.
static THORNS: Queue<(u32, u32)> = Queue::new();
const THORNS_DAMAGE: f32 = 1.0;

/// The allium's balls in flight: for each allium, the ticks each has left and where it lands.
static LOBS: EntityMap<Vec<(i32, [f64; 3])>> = EntityMap::new();
/// How long a ball flies (ticks) and how far its burst reaches (blocks).
const LOB_FLIGHT: i32 = 14;
const BURST: f64 = 2.0;

/// The allium `id`'s balls fly on a tick; those landing burst: its damage to whoever is within `BURST` blocks of where
/// it lands (but its friend), petals flying.
fn lobs(host: &mut dyn ServerHost, dimension: &str, level: LevelRef, id: u32) {
    let landed: Vec<[f64; 3]> = {
        let mut all = LOBS.locked();
        let Some(balls) = all.get_mut(&id) else {
            return;
        };
        for b in balls.iter_mut() {
            b.0 -= 1;
        }
        let landed = balls.iter().filter(|b| b.0 <= 0).map(|b| b.1).collect();
        balls.retain(|b| b.0 > 0);
        landed
    };
    let friend = creature::friend::of(id);
    let damage = kinds::of(id).damage;
    for at in landed {
        creature::particles::puff(host, level, "minecraft:cherry_leaves", at, 0.8, 16);
        level.play_sound(
            host,
            "minecraft:block.azalea.break",
            at,
            SoundSource::Hostile,
            1.0,
            1.4,
            None,
        );
        let me = host.entity(id);
        for p in host.players().server_players() {
            let here = p.dimension(&*host).is_some_and(|d| d.to_string() == dimension);
            let near = p
                .entity()
                .position(&*host)
                .is_some_and(|pos| creature::body::distance(pos, at) <= BURST);
            if here && near && !friend.is_some_and(|f| f.is(p.uuid())) {
                p.entity().hurt(host, "minecraft:mob_attack", damage, me, me);
            }
        }
    }
}

/// What a behaviour queued (`life::Action`).
fn act(host: &mut dyn ServerHost, dimension: &str, action: Action) {
    match action {
        Action::Woke { flower } => {
            let Some((level, at)) = creature::mob::place(&*host, flower, 0.5) else {
                return;
            };
            level.play_sound(
                host,
                "minecraft:block.rooted_dirt.break",
                at,
                SoundSource::Hostile,
                0.8,
                1.2,
                None,
            );
            creature::particles::puff(host, level, "minecraft:poof", [at[0], at[1] - 0.4, at[2]], 0.2, 4);
            // The eyeblossom opens its glowing eye and stares: Nausea to the player it sees (SPECS §2.1).
            if kinds::index(flower) == kinds::EYEBLOSSOM
                && let Some(target) = creature::anger::target(flower)
            {
                creature::mob::give_effect(host, target, "minecraft:nausea", 80);
                level.play_sound(
                    host,
                    "minecraft:entity.enderman.stare",
                    at,
                    SoundSource::Hostile,
                    0.6,
                    1.4,
                    None,
                );
            }
            for player in creature::bestiary::players_near(&*host, dimension, at) {
                creature::bestiary::learn(host, player, KIND, AMBUSH_FACT);
            }
        }
        Action::Strike { flower, target } => strike(host, flower, target),
    }
}

/// `flower` strikes `target` with its kind's attack (SPECS §2.1): its damage and effect, and what its attack adds (a
/// push, a pull, fire put out or lit, a ball lobbed), with its sound and particles. A befriended flower that strikes a
/// monster teaches its friend that it guards.
fn strike(host: &mut dyn ServerHost, flower: u32, target: u32) {
    let (Some(me), Some(t)) = (host.entity(flower), host.entity(target)) else {
        return;
    };
    let (Some(from), Some(to), Some(level)) = (me.position(&*host), t.position(&*host), me.level(&*host)) else {
        return;
    };
    let k = kinds::of(flower);
    let daylight = !creature::body::is_night(&*host, level);
    let head = [from[0], from[1] + 0.7, from[2]];
    let aim = [to[0], to[1] + 1.0, to[2]];
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let len = dx.hypot(dz).max(0.01);
    let away = |strength: f64| [dx / len * strength, 0.3 * strength.abs(), dz / len * strength];
    let sound = |host: &mut dyn ServerHost, id: &str, pitch: f32| {
        level.play_sound(host, id, from, SoundSource::Hostile, 0.9, pitch, None);
    };
    match k.attack {
        Attack::Bite => {
            if let Some(l) = host.living(me) {
                l.swing(host, Hand::Main, true);
            }
            sound(host, "minecraft:entity.fox.bite", 1.2);
        }
        Attack::Seeds => {
            trail(host, level, head, aim, "minecraft:white_ash", 10);
            sound(host, "minecraft:entity.puffer_fish.blow_out", 1.5);
        }
        Attack::Lash => {
            creature::particles::puff(host, level, "minecraft:sweep_attack", aim, 0.1, 1);
            sound(host, "minecraft:entity.player.attack.sweep", 1.3);
            let _ = t.push(host, away(1.0));
        }
        Attack::Spit => {
            trail(host, level, head, aim, "minecraft:splash", 12);
            sound(host, "minecraft:entity.llama.spit", 1.0);
            let _ = t.push(host, away(0.5));
            let _ = t.extinguish_fire(host);
        }
        Attack::Lob => {
            sound(host, "minecraft:entity.snowball.throw", 0.8);
            trail(host, level, head, aim, "minecraft:cherry_leaves", 6);
            LOBS.locked().entry(flower).or_default().push((LOB_FLIGHT, to));
            // The ball does its harm where it lands (`lobs`), not now.
            return;
        }
        Attack::Scent => {
            creature::particles::puff(host, level, "minecraft:spore_blossom_air", head, 1.0, 12);
            sound(host, "minecraft:block.note_block.bell", 1.6);
        }
        Attack::Pull => {
            sound(host, "minecraft:block.big_dripleaf.tilt_down", 0.8);
            let _ = t.push(host, [-dx / len * 0.8, 0.1, -dz / len * 0.8]);
        }
        Attack::Glare if daylight => {
            trail(host, level, head, aim, "minecraft:end_rod", 10);
            sound(host, "minecraft:block.amethyst_block.chime", 1.6);
        }
        Attack::Glare => {
            if let Some(l) = host.living(me) {
                l.swing(host, Hand::Main, true);
            }
            sound(host, "minecraft:entity.fox.bite", 0.9);
        }
        Attack::Perfume => {
            creature::particles::puff(host, level, "minecraft:cherry_leaves", head, 1.5, 20);
            sound(host, "minecraft:block.azalea_leaves.break", 1.2);
        }
        Attack::Slam => {
            creature::particles::puff(host, level, "minecraft:sweep_attack", aim, 0.1, 1);
            sound(host, "minecraft:entity.player.attack.knockback", 0.7);
            let _ = t.push(host, away(1.5));
        }
    }
    if k.damage > 0.0 {
        t.hurt(host, "minecraft:mob_attack", k.damage, Some(me), Some(me));
    }
    // The sunflower's Blindness is its glare's, by day; at night its bite gives none.
    let glares = k.attack != Attack::Glare || daylight;
    if let Some((effect, ticks)) = k.effect.filter(|_| glares) {
        creature::mob::give_effect(host, target, effect, ticks);
    }
    if kinds::index(flower) == kinds::TORCHFLOWER {
        let _ = t.set_remaining_fire_ticks(host, 60);
    }
    if let Some(friend) = creature::friend::of(flower)
        && t.classification(&*host) == Some(mod_api::MobCategory::Monster)
    {
        creature::bestiary::learn(host, creature::friend::uuid(friend.uuid), KIND, GUARD_FACT);
    }
}

/// `count` particles `id` along the line from `from` to `to`.
fn trail(host: &mut dyn ServerHost, level: LevelRef, from: [f64; 3], to: [f64; 3], id: &str, count: i32) {
    for i in 0..count {
        let t = f64::from(i) / f64::from(count.max(1));
        let at = [
            from[0] + (to[0] - from[0]) * t,
            from[1] + (to[1] - from[1]) * t,
            from[2] + (to[2] - from[2]) * t,
        ];
        creature::particles::puff(host, level, id, at, 0.05, 1);
    }
}

/// How long a flower given its own flower stays calm when it doesn't befriend (ticks, SPECS §3), how much its flower
/// heals a befriended one, and how hard it is to befriend (one chance in `BEFRIENDS`).
const CALM_FOR: i32 = 200;
const FED_HEALS: f32 = 4.0;
const BEFRIENDS: u64 = 3;

/// A right-click on living flower `id` by `player` holding `item` (SPECS §3, §4), on the server: an empty flower pot,
/// sneaking, pots its friend's flower; its own flower befriends a wild one (one chance in `BEFRIENDS`, else it takes the
/// flower and stays calm a while) or heals a befriended one. Whether it answered (else its friend's right-click tells
/// it to sit or follow, the library's).
fn interact(host: &mut dyn ServerHost, id: u32, player: PlayerRef, hand: Hand, item: Option<&str>) -> bool {
    let sneaking = player.entity().is_shift_key_down(&*host).unwrap_or(false);
    if sneaking && item == Some(pot::FLOWER_POT) {
        return pot::pot(host, id, player, hand);
    }
    let k = kinds::of(id);
    if item != Some(k.flower) {
        return false;
    }
    let place = creature::mob::place(&*host, id, 0.8);
    match creature::friend::of(id) {
        Some(f) if f.is(player.uuid()) => {
            if let Some(l) = host.entity(id).and_then(|e| host.living(e)) {
                l.heal(host, FED_HEALS);
            }
            if let Some((level, at)) = place {
                creature::particles::puff(host, level, "minecraft:happy_villager", at, 0.3, 5);
            }
        }
        Some(_) => return false,
        None => {
            let seed = host.entity(id).and_then(|e| e.tick_count(&*host)).unwrap_or(0) as u32 ^ id;
            let befriended =
                creature::friend::try_befriend(host, id, player.uuid(), BEFRIENDS, seed, (KIND, FLOWER_FACT), place);
            if befriended {
                creature::anger::forget(id);
                if let Some((level, at)) = place {
                    creature::particles::puff(host, level, "minecraft:cherry_leaves", at, 0.5, 12);
                }
            } else {
                life::calm(id, CALM_FOR);
            }
        }
    }
    creature::hand::use_one(host, player, hand);
    true
}

/// What its pose reads of a frame: its walk, its age, whether it is awake (its petals open), its sit and its head's
/// turn.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Frame {
    pub walk: f32,
    pub speed: f32,
    pub age: f32,
    pub awake: f32,
    pub sit: f32,
    pub head_yaw: f32,
    pub pitch: f32,
    /// How its kind's petals close (`kinds::Petals`).
    pub petals: kinds::Petals,
}

impl Frame {
    /// Awake and still, as the guide shows it.
    const AWAKE: Frame = Frame {
        walk: 0.0,
        speed: 0.0,
        age: 0.0,
        awake: 1.0,
        sit: 0.0,
        head_yaw: 0.0,
        pitch: 0.0,
        petals: kinds::Petals::FLAT,
    };
}

/// Its petals spread back when awake (degrees); how far they close while it hides is its kind's (`kinds::Petals`).
const OPEN: f32 = 25.0;
/// Sitting (common/SPECS.md §3.19): its roots splayed out to the sides (degrees), its body down on them (texels).
const SIT_ROOTS: f32 = 70.0;
const SIT_DROP: f32 = 1.5;
/// Its waking and rooting again, and its sitting down and getting up, eased (the library's `Ease`).
static WAKE: creature::model::Ease = creature::model::Ease::new(8.0);
static SIT: creature::model::Ease = creature::model::Ease::new(8.0);

/// How it holds itself this frame (SPECS §2): rooted, its petals closed over its face and swaying a little in the wind,
/// as a flower; awake (or befriended), its petals wide open, waddling on its roots, its leaves swinging, its bloom
/// turned to what it looks at; sitting, its roots splayed out under it.
pub(crate) fn pose(name: &str, frame: &Frame) -> [f32; 3] {
    let a = frame.awake;
    let petal = frame.petals.closed * (1.0 - a) - OPEN * a;
    let amount = frame.speed.min(1.0) * a * (1.0 - frame.sit);
    let step = (frame.walk * 0.9).cos() * 30.0 * amount;
    let sway = (frame.age * 0.06).sin() * 4.0;
    let splay = SIT_ROOTS * frame.sit;
    // A tulip's cup: its side petals lean in over the face (or out), its back one forward over it; its bottom one holds.
    if frame.petals.cup {
        match name {
            "petal_top" => return [petal, 0.0, 0.0],
            "petal_left" => return [0.0, 0.0, petal],
            "petal_right" => return [0.0, 0.0, -petal],
            "petal_bottom" => return [0.0; 3],
            _ => {}
        }
    }
    match name {
        "petal_top" => [petal, 0.0, 0.0],
        "petal_bottom" => [-petal, 0.0, 0.0],
        "petal_left" => [0.0, -petal, 0.0],
        "petal_right" => [0.0, petal, 0.0],
        "root_left" => [step, 0.0, splay],
        "root_right" => [-step, 0.0, -splay],
        "leaf_left" => [0.0, 0.0, -step * 0.5 - 10.0 * a],
        "leaf_right" => [0.0, 0.0, step * 0.5 + 10.0 * a],
        "body" => [0.0, 0.0, sway * (1.0 - amount)],
        "head" => [
            frame.pitch.clamp(-30.0, 30.0) * a,
            -frame.head_yaw.clamp(-50.0, 50.0) * a,
            0.0,
        ],
        _ => [0.0; 3],
    }
}

/// Undoes the `minecraft:scale` `living_pose` drew with: it is for its box only (its client box, and a tall one's
/// size), the model keeping its own size.
fn unscale(draw: &mut dyn BlockEntityDrawContext, mob: Option<&mod_api::LivingRenderState>) {
    let scale = mob.map_or(1.0, |m| m.scale);
    if scale > 0.0 && scale != 1.0 {
        draw.scale([1.0 / scale; 3]);
    }
}

/// Its kind's model, in its kind's texture, posed by `pose` every frame.
struct Draw;

impl EntityRenderer for Draw {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let mob = entity.living.as_ref();
        let id = entity.id;
        let in_screen = id == creature::model::IN_A_SCREEN;
        // In the guide (`IN_A_SCREEN`), the kind picked there: the library's look for it.
        let k = kinds::of(id);
        // A befriended one hides from nobody: its petals stay open.
        let awake = if in_screen || creature::friend::of(id).is_some() {
            1.0
        } else {
            WAKE.at(id, entity.age, life::awake(id))
        };
        let frame = Frame {
            walk: mob.map_or(0.0, |m| m.walk_animation_pos),
            speed: mob.map_or(0.0, |m| m.walk_animation_speed),
            age: entity.age,
            awake,
            sit: if in_screen { 0.0 } else { SIT.sit(id, entity.age) },
            head_yaw: mob.map_or(0.0, |m| m.y_rot),
            pitch: mob.map_or(0.0, |m| m.x_rot),
            petals: k.petals,
        };
        draw.push();
        creature::model::living_pose(draw, entity);
        unscale(draw, mob);
        // In the guide's view, the lilac and the peony smaller (they would stand out of it).
        if in_screen {
            draw.scale([kinds::drawn(kinds::index(id)); 3]);
        }
        draw.translate([0.0, -SIT_DROP / 16.0 * frame.sit, 0.0]);
        let pose = |part: &str| pose(part, &frame);
        creature::model::draw_shown(draw, k.model, k.texture, &pose, &|_| true, creature::model::tint(mob));
        draw.pop();
        Ok(())
    }
}

#[derive(Default)]
struct LivingFlowers;

#[mod_api::sunrise_mod]
impl Hooks for LivingFlowers {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        creature::flutter::register(KIND, SIZE);
        creature::flutter::spawns_on(&SPAWNING, spawns_on);
        creature::mob::scale_client_box_to(KIND, CLIENT_HEIGHT);
        // Its attribute row (a type only its content file declares has none: its `minecraft:scale`, its client box,
        // couldn't be set), with the values its content file sets.
        let _ = r.declare_entity_attributes(
            "living_flower",
            "minecraft:wandering_trader",
            vec![
                ("minecraft:max_health".into(), HEALTH),
                ("minecraft:movement_speed".into(), SPEED),
            ],
        );
        creature::pick::outline(KIND, OUTLINE);
        creature::anger::register(KIND);
        creature::bestiary::register(&BESTIARY);
        creature::whistle::answers(KIND, &creature::whistle::Whistle::DEFAULT);
        pot::declare(r);
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(KIND.into(), Arc::new(Draw));
    }

    /// Joining: its client box as tall as it is (a tall one's set again once its kind is rolled, `tick`).
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind == KIND {
            client_box(host, event.entity);
        }
        Flow::Continue
    }

    /// Right-click (SPECS §3, §4): its flower, a flower pot (`interact`), else its friend's right-click tells it to sit
    /// or follow (the library's); a name tag names it as vanilla's does; never the trading screen its template would
    /// open, on both sides.
    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        if event.kind != KIND {
            return None;
        }
        let host = match host {
            HostSide::Server(host) => host,
            client => return creature::friend::right_click(client, event, KIND, 0.9),
        };
        let item = event
            .stack
            .filter(|s| s.count() > 0)
            .map(|s| creature::hand::id(&*host, s));
        if let (Some(player), Ok(id)) = (host.players().acting_player(), u32::try_from(event.entity))
            && interact(host, id, player, event.hand, item.as_deref())
        {
            return Some(InteractionResult::Success);
        }
        creature::friend::right_click(HostSide::Server(host), event, KIND, 0.9)
    }

    fn entity_tick_post(&self, host: HostSide, event: &mut EntityTickPostEvent<'_>) {
        creature::mob::each_ticked(host, event, |host, event| {
            if event.kind == KIND {
                tick(host, event.dimension, event.entity);
            }
        });
    }

    /// A rose bush's thorns: whoever hits it takes 1 back, from its tick (SPECS §2.1).
    fn living_incoming_damage(&self, _: &mut dyn HitHost, event: &mut LivingIncomingDamageEvent<'_>) -> Flow {
        if event.kind == KIND
            && let (Ok(flower), Ok(by)) = (u32::try_from(event.entity), u32::try_from(event.source.causing))
            && kinds::index(flower) == kinds::ROSE_BUSH
            && by != flower
        {
            THORNS.push((flower, by));
        }
        Flow::Continue
    }

    /// Killed, it drops its flower (SPECS §2).
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if event.kind != KIND {
            return Flow::Continue;
        }
        let id = event.entity;
        if let Some(e) = host.entity(id)
            && let (Some(at), Some(level)) = (e.position(&*host), e.level(&*host))
            && let Some(stack) = creature::hand::stack(&*host, kinds::of(id).flower, 1)
        {
            creature::hand::drop_stack(host, level, [at[0], at[1] + 0.3, at[2]], stack);
        }
        Flow::Continue
    }

    /// A pot broken gives its potted living flower back (`pot`).
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        pot::broken(host, event.pos);
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_its_petals_close_over_its_face_and_awake_they_open() {
        let hidden = Frame {
            petals: kinds::Petals::WIDE,
            ..Frame::default()
        };
        let closed = kinds::Petals::WIDE.closed;
        assert_eq!(pose("petal_top", &hidden)[0], closed);
        assert_eq!(pose("petal_left", &hidden)[1], -closed);
        // A tulip's cup: its side petals lean in, about their bottom (z), its back one over its face.
        let tulip = Frame {
            petals: kinds::Petals::CUP,
            ..Frame::default()
        };
        assert_eq!(pose("petal_left", &tulip), [0.0, 0.0, kinds::Petals::CUP.closed]);
        assert_eq!(pose("petal_bottom", &tulip), [0.0; 3]);
        assert_eq!(pose("petal_top", &Frame::AWAKE)[0], -OPEN);
        assert_eq!(pose("petal_bottom", &Frame::AWAKE)[0], OPEN);
    }

    #[test]
    fn sitting_its_roots_splay_out_and_it_stops_waddling() {
        let sat = Frame {
            sit: 1.0,
            speed: 1.0,
            walk: 2.0,
            ..Frame::AWAKE
        };
        assert_eq!(pose("root_left", &sat), [0.0, 0.0, SIT_ROOTS]);
        assert_eq!(pose("root_right", &sat), [0.0, 0.0, -SIT_ROOTS]);
    }

    #[test]
    fn a_flower_by_its_flowers() {
        assert!(is_flower("minecraft:poppy"));
        assert!(is_flower("minecraft:closed_eyeblossom"));
        assert!(!is_flower("minecraft:short_grass"));
    }
}
