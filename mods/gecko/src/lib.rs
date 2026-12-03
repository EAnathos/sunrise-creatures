//! Gecko (SPECS.md): a small green gecko of warm lands, of the Sunrise Creatures series.
//!
//! A gecko is a copy of the wandering trader drawn with its own model (`model.rs`, from `sources/models/gecko.bbmodel`)
//! at 0.4 of its size. It comes out at night on the rocks, logs and sand of warm biomes (the library's spawning of small
//! creatures), crawls over tops, up walls and across ceilings (the library's wall climber, `creature::creep`), hunts
//! the series' insects and worms when their mods are installed (the library's prey, sparing settled ones), and now and
//! then licks one eye; cats and ocelots hunt wild ones. A spider eye thrown near a wild one may befriend it (the
//! library's `friend`): it follows its friend or sits; two friends fed spider eyes lay an egg (`gecko:gecko_egg`, an
//! entity of its own) which hatches after a day into a young gecko (the library's `growth`, laying). Its behaviours
//! are in `life.rs`; what they can't do themselves, the tick does (`act`).
// The library's settings are built with `..Type::DEFAULT` even when every field is given: a field the library adds
// later then takes its default (docs/CONVENTIONS.md, "Library structs").
#![allow(clippy::needless_update)]
mod life;
mod model;

use std::sync::Arc;

use creature::bestiary::{Fact, Species};
use creature::growth::Breeding;
use creature::model::{Cube, Part};
use creature::state::EntityMap;
use life::{Action, Around};
use mod_api::{
    BlockEntityDrawContext, EntityInteractEvent, EntityJoinLevelEvent, EntityRenderState, EntityRenderer,
    EntityTickPostEvent, Flow, Hooks, HostSide, InteractionResult, ItemPart, LivingDropsEvent,
    RegisterEntityRenderersEvent, Registrar, RegistrationContext, ServerHost, UseOnEvent,
};

pub const KIND: &str = "gecko:gecko";
/// Its egg: an entity on the ground, and the item it is when picked up (the same id).
pub const EGG: &str = "gecko:gecko_egg";
const SPAWN_EGG: &str = "gecko:gecko_spawn_egg";
const RAW: &str = "gecko:raw_gecko";
const COOKED: &str = "gecko:cooked_gecko";
const TEXTURE: &str = "gecko:entity/gecko";

/// Its box (blocks, SPECS §2): small and low; the scale its model (1.64 blocks long) is drawn at.
const SIZE: creature::mob::Size = creature::mob::Size {
    width: 0.4,
    height: 0.2,
    eye_height: 0.15,
};
const SCALE: f32 = 0.4;
/// How far its middle is held from a wall it holds on to, and its feet under a ceiling (blocks): its half width.
pub(crate) const GAP: f64 = 0.21;
/// The heights of its client box and its egg's (blocks, `client_box`): a box as low as it (0.2 blocks) would be the
/// template's width scaled as much, too narrow to hit; at these, about as wide as its body (0.24) and the egg (0.15).
const CLIENT_HEIGHT: f32 = 0.78;
const EGG_CLIENT_HEIGHT: f32 = 0.5;
/// Where the crosshair picks it and its egg (`creature::pick`: their client boxes, shrunk to their height, are narrow).
const OUTLINE: creature::pick::Outline = creature::pick::Outline {
    side: 0.2,
    depth: 0.35,
    height: 0.25,
    ..creature::pick::Outline::DEFAULT
};
const EGG_OUTLINE: creature::pick::Outline = creature::pick::Outline {
    side: 0.15,
    depth: 0.15,
    height: 0.3,
    ..creature::pick::Outline::DEFAULT
};
/// Its egg's box.
const EGG_SIZE: creature::mob::Size = creature::mob::Size {
    width: 0.25,
    height: 0.25,
    eye_height: 0.1,
};

/// Its chirp (SPECS §2, `sources/sounds.toml`, cut from CC0 freesound recordings of geckos); hurt and death are its
/// entity type's.
pub(crate) const CHIRP: &str = "gecko:entity.gecko.chirp";

/// Where it lives (SPECS §2).
const BIOMES: &[&str] = &[
    "minecraft:jungle",
    "minecraft:sparse_jungle",
    "minecraft:bamboo_jungle",
    "minecraft:savanna",
    "minecraft:savanna_plateau",
    "minecraft:badlands",
    "minecraft:wooded_badlands",
    "minecraft:desert",
];

/// When it comes out (the library's spawning takes a small creature's hours; it doesn't fly): at night.
static HOURS: creature::flutter::Kind = creature::flutter::Kind {
    hours: creature::flutter::Hours::Night,
    ..creature::flutter::Kind::DEFAULT
};

/// Rare, alone or in pairs, up to 2 within 48 blocks of a player (SPECS §2).
static SPAWNING: creature::flutter::Spawning = creature::flutter::Spawning {
    kind: KIND,
    flight: &HOURS,
    biomes: BIOMES,
    group: (1, 2),
    cap: 2,
    chance: 8,
    ..creature::flutter::Spawning::DEFAULT
};

/// Where it comes out (`creature::flutter::spawns_on`): on logs, stone, sandstone, terracotta or sand, an open block
/// over them.
fn on_rock(ground: creature::territory::Ground<'_>, p: [i32; 3]) -> bool {
    let block = ground.block(p);
    let open = matches!(
        ground.block([p[0], p[1] + 1, p[2]]).as_str(),
        "minecraft:air" | "minecraft:cave_air"
    );
    let rock = block.ends_with("_log")
        || block.ends_with("stone")
        || block.ends_with("sandstone")
        || block.ends_with("terracotta")
        || block == "minecraft:sand"
        || block == "minecraft:red_sand";
    open && rock
}

/// Its breeding (SPECS §3, the library's `growth`): fed a spider eye by its friend it falls in love; two in love lay an
/// egg, which hatches after a day; a young one grows up in 20 minutes.
pub(crate) static BREEDING: Breeding = Breeding {
    kind: KIND,
    young: 24_000,
    pause: 6_000,
    love: 600,
    meal: 2_400,
    search: 8.0,
    near: 1.0,
    pace: 1.2,
    stats: None,
    lays: Some(EGG),
    hatch: 24_000,
    ..Breeding::DEFAULT
};

/// Its egg in the library's incubator (SPECS §3): best at 30 degrees, hatching in 10 minutes there.
static INCUBATED: creature::incubator::Egg = creature::incubator::Egg {
    item: EGG,
    breeding: &BREEDING,
    warmth: 30,
    hatch: 12_000,
    fact: Some(HATCH_FACT),
    ..creature::incubator::Egg::DEFAULT
};

/// Cats and ocelots hunt wild geckos (SPECS §2, the library's `prey`).
static PREY: creature::prey::Prey = creature::prey::Prey {
    kind: KIND,
    hunters: &[
        creature::prey::Hunter {
            kind: "minecraft:cat",
            range: 10.0,
            speed: 1.2,
            ..creature::prey::Hunter::DEFAULT
        },
        creature::prey::Hunter {
            kind: "minecraft:ocelot",
            range: 12.0,
            speed: 1.2,
            ..creature::prey::Hunter::DEFAULT
        },
    ],
    fact: None,
    ..creature::prey::Prey::DEFAULT
};

/// It hunts the series' insects and worms within 8 blocks (SPECS §2), when their mods are installed, sparing settled ones.
static HUNTER: creature::prey::Hunter = creature::prey::Hunter {
    kind: KIND,
    range: 8.0,
    speed: 1.0,
    wild_only: true,
    ..creature::prey::Hunter::DEFAULT
};
const ITS_PREY: &[&str] = &[
    "ladybugs:ladybug",
    "dung_beetles:dung_beetle",
    "worms:worm",
    "butterflies:butterfly",
    "butterflies:moth",
    "fireflies:firefly",
    "phasmids:stick_insect",
    "phasmids:leaf_insect",
];

const CLIMB_FACT: &str = "climb";
const HUNT_FACT: &str = "hunt";
const FRIEND_FACT: &str = "friend";
const HATCH_FACT: &str = "hatch";

/// Its page (SPECS §4): the biomes met in, its facts.
static BESTIARY: Species = Species {
    id: KIND,
    biomes: BIOMES,
    wild: |id| creature::friend::of(id).is_none(),
    facts: &[
        Fact {
            id: CLIMB_FACT,
            item: "minecraft:ladder",
            key: "bestiary.gecko.climb",
        },
        Fact {
            id: HUNT_FACT,
            item: "minecraft:cobweb",
            key: "bestiary.gecko.hunt",
        },
        Fact {
            id: FRIEND_FACT,
            item: life::FOOD,
            key: "bestiary.gecko.friend",
        },
        Fact {
            id: HATCH_FACT,
            item: EGG,
            key: "bestiary.gecko.hatch",
        },
    ],
    icon: SPAWN_EGG,
    scheme: None,
    rarity: creature::bestiary::Rarity::Rare,
    // Never in a glass jar: too big for one (SPECS §3).
    draw: |_, _| {},
    draw_scale: 1.0,
    draw_lift: 0.0,
    ..Species::DEFAULT
};

static RAW_PAGE: creature::items::ItemPage = creature::items::ItemPage {
    item: RAW,
    dropped_by: &[KIND],
    given_by: &[],
    uses: &[creature::items::Use {
        icon: "minecraft:chicken",
        key: "bestiary.gecko.item.raw_gecko.use",
    }],
    ..creature::items::ItemPage::DEFAULT
};
static COOKED_PAGE: creature::items::ItemPage = creature::items::ItemPage {
    item: COOKED,
    dropped_by: &[],
    given_by: &[],
    uses: &[creature::items::Use {
        icon: "minecraft:cooked_chicken",
        key: "bestiary.gecko.item.cooked_gecko.use",
    }],
    ..creature::items::ItemPage::DEFAULT
};
static EGG_PAGE: creature::items::ItemPage = creature::items::ItemPage {
    item: EGG,
    dropped_by: &[KIND],
    given_by: &[],
    uses: &[creature::items::Use {
        icon: SPAWN_EGG,
        key: "bestiary.gecko.item.gecko_egg.use",
    }],
    ..creature::items::ItemPage::DEFAULT
};

/// One spider eye in this many befriends it (SPECS §3).
const FRIEND_CHANCE: u64 = 4;
/// How far it looks for a spider eye (blocks), and how often it looks (ticks).
const FOOD_RANGE: f64 = 8.0;
const LOOK_EVERY: i32 = 10;

/// From `entity_tick_post`, for each gecko: its friend's save, its age, its hunters (a wild one), its behaviours (the
/// library's tick of small creatures: despawning far from players unless befriended), what they queued, its eggs
/// laid, its size as it grows, what it finds around it.
fn tick(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    creature::friend::tick(host, id);
    creature::growth::tick(host, id, |_| None);
    if creature::friend::of(id).is_none() && creature::prey::tick(host, dimension, id, KIND) {
        return;
    }
    creature::flutter::tick_post(host, dimension, KIND, id, life::behaviours);
    for action in life::actions() {
        act(host, dimension, action);
    }
    creature::growth::births(host, dimension, &BREEDING);
    let Some(e) = host.entity(id) else {
        return;
    };
    let ticks = e.tick_count(&*host).unwrap_or(0) + id as i32;
    if ticks % 20 == 0 {
        size_to_age(host, id);
    }
    if ticks % LOOK_EVERY == 0 {
        look_around(host, dimension, id);
    }
}

/// How big gecko `id` is for its age: half size when just hatched, full grown up.
fn age_size(id: u32) -> f32 {
    0.5 + 0.5 * creature::growth::growth(id, &BREEDING)
}

/// Its `minecraft:scale` (`client_box`) as it grows.
fn size_to_age(host: &mut dyn ServerHost, id: u32) {
    client_box(host, id, KIND, age_size(id));
}

/// Its client box brought down from the template's (sunrise-org/sunrise#1134: a client keeps a creature at its
/// template's size, a trader's 1.95 blocks; `creature::mob::scale_client_box_to`, `CLIENT_HEIGHT`), times `size`: its
/// `minecraft:scale`, set when it differs. Its outline (`OUTLINE`) is where the crosshair picks it too.
fn client_box(host: &mut dyn ServerHost, id: u32, kind: &str, size: f32) {
    let scale = f64::from(creature::mob::client_box_scale(kind) * size);
    let Some(living) = host.entity(id).and_then(|e| host.living(e)) else {
        return;
    };
    if living
        .attribute_base(&*host, "minecraft:scale")
        .is_some_and(|s| (s - scale).abs() > 0.01)
    {
        living.set_attribute_base(host, "minecraft:scale", scale);
    }
}

/// What gecko `id` finds around it (`life::Around`); the players near one on a wall or a ceiling learn that it climbs.
fn look_around(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    let Some(e) = host.entity(id) else {
        return;
    };
    let (Some(at), Some(level)) = (e.position(&*host), e.level(&*host)) else {
        return;
    };
    let food = creature::food::nearest(&*host, level, at, FOOD_RANGE, |item| item == life::FOOD);
    life::set_around(id, Around { food });
    if creature::creep::clinging(id) || creature::creep::on_ceiling(id) {
        for player in creature::bestiary::players_near(&*host, dimension, at) {
            creature::bestiary::learn(host, player, KIND, CLIMB_FACT);
        }
    }
}

/// How far over its feet its signs and particles go (blocks, `creature::mob::place`).
const SIGN_LIFT: f64 = 0.3;

/// What a behaviour queued (`life::Action`).
fn act(host: &mut dyn ServerHost, dimension: &str, action: Action) {
    match action {
        Action::Eat { gecko, item, thrower } => {
            if !creature::food::take_one(host, item) {
                return;
            }
            creature::sounds::queue(gecko, "minecraft:entity.generic.eat", 0.6, 1.5);
            // A spider eye thrown by a player, to a wild one: one in `FRIEND_CHANCE` befriends it (SPECS §3).
            let Some(player) = thrower.and_then(|t| creature::mob::player_of(&*host, t)) else {
                return;
            };
            let sign_at = creature::mob::place(&*host, gecko, SIGN_LIFT);
            creature::friend::try_befriend(
                host,
                gecko,
                player,
                FRIEND_CHANCE,
                gecko ^ item,
                (KIND, FRIEND_FACT),
                sign_at,
            );
        }
        Action::Caught { gecko } => {
            let Some((_, at)) = creature::mob::place(&*host, gecko, SIGN_LIFT) else {
                return;
            };
            for player in creature::bestiary::players_near(&*host, dimension, at) {
                creature::bestiary::learn(host, player, KIND, HUNT_FACT);
            }
        }
    }
}

/// From `entity_tick_post`, for each egg: its owner's and its age's saves; due, it hatches (SPECS §3).
fn egg_tick(host: &mut dyn ServerHost, dimension: &str, egg: u32) {
    creature::friend::tick(host, egg);
    if creature::growth::tick(host, egg, |_| None) != creature::growth::Grew::Up {
        return;
    }
    let Some((level, at)) = creature::mob::place(&*host, egg, SIGN_LIFT) else {
        return;
    };
    let players = creature::bestiary::players_near(&*host, dimension, at);
    if creature::growth::hatch(host, dimension, &BREEDING, egg).is_some() {
        creature::particles::puff(host, level, "minecraft:happy_villager", at, 0.2, 6);
        for player in players {
            creature::bestiary::learn(host, player, KIND, HATCH_FACT);
        }
    }
}

/// Fed a spider eye by its friend (SPECS §3): a young one grows faster, a grown one falls in love. Whether it ate.
fn feed(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> bool {
    let (Some(player), Ok(id)) = (host.players().acting_player(), u32::try_from(event.entity)) else {
        return false;
    };
    if !creature::friend::of(id).is_some_and(|f| f.is(player.uuid())) {
        return false;
    }
    let (fed, particle) = if creature::growth::is_young(id) {
        (creature::growth::feed_young(id, &BREEDING), "minecraft:happy_villager")
    } else {
        (creature::growth::fall_in_love(id, &BREEDING), "minecraft:heart")
    };
    if !fed {
        return false;
    }
    if !player.has_infinite_materials(&*host).unwrap_or(false) {
        creature::hand::use_one(host, player, event.hand);
    }
    creature::sounds::queue(id, "minecraft:entity.generic.eat", 0.6, 1.5);
    if let Some((level, at)) = creature::mob::place(&*host, id, SIGN_LIFT) {
        creature::particles::puff(host, level, particle, at, 0.2, 5);
    }
    true
}

/// The blocks an egg is placed on (SPECS §3).
fn nest(name: &str) -> bool {
    matches!(
        name,
        "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:dirt"
            | "minecraft:coarse_dirt"
            | "minecraft:rooted_dirt"
            | "minecraft:grass_block"
            | "minecraft:podzol"
            | "minecraft:moss_block"
    )
}

/// The egg item (SPECS §3): used on the top of sand, dirt, grass or moss, it places an egg there, owned by the player.
struct EggItem;

#[mod_api::sunrise_part]
impl ItemPart for EggItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.face != [0, 1, 0] {
            return None;
        }
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(_) => return Some(InteractionResult::Success),
        };
        let player = host.player(event.player)?;
        let level = player.level(&*host)?;
        if !nest(&creature::territory::Ground::new(&*host, level).block(event.pos)) {
            return Some(InteractionResult::Fail);
        }
        let at = [
            f64::from(event.pos[0]) + 0.5,
            f64::from(event.pos[1]) + 1.0,
            f64::from(event.pos[2]) + 0.5,
        ];
        let dimension = level.dimension().id(&*host).unwrap_or_default();
        creature::growth::lay(host, &dimension, &BREEDING, at, Some(event.player))?;
        if !player.has_infinite_materials(&*host).unwrap_or(false) {
            creature::hand::use_one(host, player, event.hand);
        }
        Some(InteractionResult::Success)
    }
}

/// How long a lick lasts (ticks of its age), and the wait between two while it keeps still (ticks: 8 to 14 seconds).
const LICK_FOR: f32 = 24.0;
const LICK_WAIT: (u32, u32) = (160, 280);
/// How fast a creature walking counts as moving (its walk animation's speed).
const STILL: f32 = 0.05;

/// Each gecko's next lick: when it starts (its age), how many it has done, for the drawing (single player).
static LICKS: EntityMap<(f32, u32)> = EntityMap::new();

/// A hash of gecko `id`'s `n`th lick, for its wait and its eye.
fn roll(id: u32, n: u32) -> u32 {
    let mut x = id.wrapping_mul(0x9E37_79B9) ^ n.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 12)
}

fn wait(id: u32, n: u32) -> f32 {
    (LICK_WAIT.0 + roll(id, n) % (LICK_WAIT.1 - LICK_WAIT.0)) as f32
}

/// Where gecko `id` is in a lick at `age` (0 to 1) and which eye (true: the right), if it licks now. One that moves
/// puts its next lick off.
fn lick(id: u32, age: f32, still: bool) -> Option<(f32, bool)> {
    let mut all = LICKS.locked();
    let (start, n) = all.entry(id).or_insert((age + wait(id, 0), 0));
    if age >= *start + LICK_FOR || age + 2.0 * LICK_FOR < *start - LICK_WAIT.1 as f32 {
        // Done (or its age went back: a creature come into view again).
        *n += 1;
        *start = age + wait(id, *n);
    }
    if !still && age < *start {
        *start = start.max(age + LICK_WAIT.0 as f32 / 2.0);
    }
    (age >= *start).then(|| ((age - *start) / LICK_FOR, roll(id, *n).is_multiple_of(2)))
}

/// The lick at `t` (0 to 1): how open its jaw is, how far out its tongue, and whether it holds there (0 to 1 each).
fn lick_curve(t: f32) -> (f32, f32, f32) {
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let open = ease(t / 0.15) * (1.0 - ease((t - 0.9) / 0.1));
    let out = ease((t - 0.15) / 0.3) * (1.0 - ease((t - 0.7) / 0.2));
    let hold = if (0.45..0.7).contains(&t) { 1.0 } else { 0.0 };
    (open, out, hold)
}

/// Its tongue's turn to reach the right eye (SPECS §2), on top of its rest (folded back into its mouth): its base out of
/// the mouth and up over the snout's tip, its tip back along the snout to the eye's front (degrees, x and y; the left
/// eye's is the mirror, y the other way).
const TONGUE: [f32; 2] = [-63.0, -153.0];
const TONGUE_TIP: [f32; 2] = [-99.0, 36.5];
/// How far its jaw opens (degrees).
const JAW: f32 = 25.0;

/// What a frame of a gecko shows, for `pose`.
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    age: f32,
    head_yaw: f32,
    pitch: f32,
    walk_position: f32,
    walk_speed: f32,
    /// Its lick now: where in it (0 to 1) and which eye (true: the right).
    lick: Option<(f32, bool)>,
    /// How far into its sitting pose it is (0 to 1, `SIT`).
    sit: f32,
}

/// Its sitting pose (common/SPECS.md §3.19), eased over 8 ticks, as a basking lizard sits: its front raised on straight
/// front legs (the whole gecko tilted back about its hips, `SIT_TILT`), its head level, its tail flat behind it
/// (degrees).
static SIT: creature::model::Ease = creature::model::Ease::new(8.0);
const SIT_TILT: f32 = 22.0;

/// How it holds itself this frame (SPECS §2): its splayed legs swinging forward and back in diagonal pairs as it goes,
/// its tail swaying, its head turned to what it looks at; now and then, keeping still, the lick: its jaw opens, its
/// tongue comes out over the snout to one eye and goes back in, its jaw closes.
fn pose(name: &str, frame: &Frame) -> [f32; 3] {
    let step = (frame.walk_position * 0.9).cos() * frame.walk_speed.min(1.0) * 30.0;
    let (open, out, hold) = frame.lick.map_or((0.0, 0.0, 0.0), |(t, _)| lick_curve(t));
    let side = if frame.lick.is_some_and(|(_, right)| !right) {
        -1.0
    } else {
        1.0
    };
    let wiggle = hold * (frame.age * 2.0).sin() * 6.0;
    let sit = SIT_TILT * frame.sit;
    match name {
        "front_left" | "front_right" => [sit, step, 0.0],
        "hind_left" | "hind_right" => [0.0, -step, 0.0],
        "tail" => [sit, -step * 0.5 + (frame.age * 0.05).sin() * 5.0, 0.0],
        "head" => [
            frame.pitch.clamp(-30.0, 30.0) + sit * 0.7,
            -frame.head_yaw.clamp(-50.0, 50.0),
            0.0,
        ],
        "jaw" => [JAW * open, 0.0, 0.0],
        "tongue" => [TONGUE[0] * out, TONGUE[1] * side * out, 0.0],
        "tongue_tip" => [(TONGUE_TIP[0] + wiggle) * out, TONGUE_TIP[1] * side * out, 0.0],
        _ => [0.0; 3],
    }
}

/// Undoes the `minecraft:scale` `living_pose` drew with: it is for the box only (its client box, `client_box`, and a
/// young one's size), the model keeping its own size.
fn unscale(draw: &mut dyn BlockEntityDrawContext, mob: Option<&mod_api::LivingRenderState>) {
    let scale = mob.map_or(1.0, |m| m.scale);
    if scale > 0.0 && scale != 1.0 {
        draw.scale([1.0 / scale; 3]);
    }
}

/// Its own model, posed by `pose` every frame; turned onto a wall (its belly to it, head up) or upside down under a
/// ceiling while it holds on to one (`creature::creep`).
struct Draw;

impl EntityRenderer for Draw {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let mob = entity.living.as_ref();
        let id = entity.id;
        let walk_speed = mob.map_or(0.0, |m| m.walk_animation_speed);
        let frame = Frame {
            age: entity.age,
            head_yaw: mob.map_or(0.0, |m| m.y_rot),
            pitch: mob.map_or(0.0, |m| m.x_rot),
            walk_position: mob.map_or(0.0, |m| m.walk_animation_pos),
            walk_speed,
            lick: lick(id, entity.age, walk_speed < STILL),
            sit: if id == creature::model::IN_A_SCREEN {
                0.0
            } else {
                SIT.sit(id, entity.age)
            },
        };
        draw.push();
        creature::model::living_pose(draw, entity);
        // Its `minecraft:scale` is for its box (its client box's, and its age's): the model is drawn at its age's size.
        unscale(draw, mob);
        let gap = GAP as f32;
        if creature::creep::on_ceiling(id) {
            // Its feet against the ceiling, `GAP` over its box's feet.
            draw.translate([0.0, gap, 0.0]);
            draw.rotate_about([0.0, 0.0, 1.0], 180.0, [0.0; 3]);
        } else if creature::creep::clinging(id) {
            // Its belly to the wall it faces, its head up.
            draw.translate([0.0, gap, gap]);
            draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
        }
        let young = if id == creature::model::IN_A_SCREEN {
            1.0
        } else {
            age_size(id)
        };
        draw.scale([SCALE * young; 3]);
        // Sitting: its front raised, tilted back about its hips.
        if frame.sit > 0.0
            && let Some(hip) = creature::model::pivot_of(&model::GECKO, "hind_left")
        {
            draw.rotate_about(
                [1.0, 0.0, 0.0],
                -SIT_TILT * frame.sit,
                [0.0, hip[1] / 16.0, hip[2] / 16.0],
            );
        }
        let pose = |part: &str| pose(part, &frame);
        let all = |_: &str| true;
        creature::model::draw_shown(draw, &model::GECKO, TEXTURE, &pose, &all, creature::model::tint(mob));
        draw.pop();
        Ok(())
    }
}

/// Its egg's model: a small pale egg (texels, drawn at full size).
static EGG_MODEL: Part = Part {
    name: "egg",
    pivot: [0.0; 3],
    rotation: [0.0; 3],
    cubes: &[
        Cube {
            name: "egg",
            from: [-1.5, 0.0, -1.2],
            to: [1.5, 3.2, 1.2],
            uv: [[4.0, 0.0, 8.0, 4.0]; 6],
        },
        Cube {
            name: "top",
            from: [-1.0, 3.2, -0.8],
            to: [1.0, 3.9, 0.8],
            uv: [[4.0, 0.0, 8.0, 4.0]; 6],
        },
    ],
    children: &[],
};

/// Its egg, drawn with the gecko's texture's pale belly.
struct DrawEgg;

impl EntityRenderer for DrawEgg {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let mob = entity.living.as_ref();
        draw.push();
        creature::model::living_pose(draw, entity);
        unscale(draw, mob);
        creature::model::draw_shown(
            draw,
            &EGG_MODEL,
            TEXTURE,
            &|_| [0.0; 3],
            &|_| true,
            creature::model::tint(mob),
        );
        draw.pop();
        Ok(())
    }
}

#[derive(Default)]
struct Gecko;

#[mod_api::sunrise_mod]
impl Hooks for Gecko {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        creature::flutter::register(KIND, SIZE);
        creature::flutter::spawns_on(&SPAWNING, on_rock);
        creature::mob::ours(EGG, EGG_SIZE);
        creature::incubator::register(&INCUBATED);
        creature::mob::scale_client_box_to(KIND, CLIENT_HEIGHT);
        creature::mob::scale_client_box_to(EGG, EGG_CLIENT_HEIGHT);
        // Their attribute rows (a type only its content file declares has none: its `minecraft:scale`, its client box,
        // couldn't be set), with the values their content files set.
        let _ = r.declare_entity_attributes(
            "gecko",
            "minecraft:wandering_trader",
            vec![
                ("minecraft:max_health".into(), 8.0),
                ("minecraft:movement_speed".into(), 0.2),
            ],
        );
        let _ = r.declare_entity_attributes(
            "gecko_egg",
            "minecraft:wandering_trader",
            vec![
                ("minecraft:max_health".into(), 1.0),
                ("minecraft:movement_speed".into(), 0.0),
            ],
        );
        creature::pick::outline(KIND, OUTLINE);
        creature::pick::outline(EGG, EGG_OUTLINE);
        creature::prey::register(&PREY);
        for prey in ITS_PREY {
            creature::prey::add_hunter(prey, &HUNTER);
        }
        creature::bestiary::register(&BESTIARY);
        creature::bestiary::register_item(&RAW_PAGE);
        creature::bestiary::register_item(&COOKED_PAGE);
        creature::bestiary::register_item(&EGG_PAGE);
        creature::whistle::answers(KIND, &creature::whistle::Whistle::DEFAULT);
        let egg = r.item_key(EGG);
        r.item_part(egg, EggItem);
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(KIND.into(), Arc::new(Draw));
        event.renderers.register(EGG.into(), Arc::new(DrawEgg));
    }

    /// Right-click: its friend's spider eye feeds it (SPECS §3); else its friend tells it to sit or follow (the
    /// library's `friend::right_click`). An egg answers nothing (no trading screen, which its template would open).
    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        if event.kind == EGG {
            return Some(InteractionResult::Consume);
        }
        if event.kind != KIND {
            return None;
        }
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(client) => {
                if event.stack.is_some_and(|s| creature::hand::is(&*client, s, life::FOOD)) {
                    return Some(InteractionResult::Consume);
                }
                return creature::friend::right_click(HostSide::Client(client), event, KIND, 0.3);
            }
        };
        if event.stack.is_some_and(|s| creature::hand::is(&*host, s, life::FOOD)) {
            feed(host, event);
            return Some(InteractionResult::Consume);
        }
        creature::friend::right_click(HostSide::Server(host), event, KIND, 0.3)
    }

    fn entity_tick_post(&self, host: HostSide, event: &mut EntityTickPostEvent<'_>) {
        creature::mob::each_ticked(host, event, |host, event| {
            if event.kind == KIND {
                tick(host, event.dimension, event.entity);
            } else if event.kind == EGG {
                egg_tick(host, event.dimension, event.entity);
            }
        });
    }

    /// A gecko or an egg joining: its client box as low as it is (`client_box`).
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind == KIND {
            client_box(host, event.entity, KIND, 1.0);
        } else if event.kind == EGG {
            client_box(host, event.entity, EGG, 1.0);
        }
        Flow::Continue
    }

    /// A young one drops nothing (SPECS §3).
    fn living_drops(&self, _: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        if event.kind == KIND && creature::growth::is_young(event.entity) {
            event.drops.clear();
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitting_its_front_legs_and_tail_take_back_its_tilt() {
        let sat = Frame {
            sit: 1.0,
            ..Frame::default()
        };
        assert_eq!(pose("front_left", &sat)[0], SIT_TILT);
        assert_eq!(pose("tail", &sat)[0], SIT_TILT);
        assert_eq!(pose("hind_left", &sat)[0], 0.0, "its hind legs stay where they stand");
    }

    #[test]
    fn a_lick_starts_and_ends_closed_and_reaches_out_midway() {
        for t in [0.0, 1.0] {
            let (open, out, _) = lick_curve(t);
            assert!(open.abs() < 1e-6 && out.abs() < 1e-6, "closed at {t}");
        }
        let (open, out, hold) = lick_curve(0.55);
        assert!(open > 0.99 && out > 0.99 && hold == 1.0);
        let frame = Frame {
            lick: Some((0.55, false)),
            ..Frame::default()
        };
        assert_eq!(pose("tongue", &frame)[1], -TONGUE[1], "the left eye's mirror");
    }

    #[test]
    fn it_licks_now_and_then_when_still_and_puts_it_off_when_moving() {
        let id = 7_000_001;
        let first = wait(id, 0);
        assert!(lick(id, 0.0, true).is_none());
        assert!(lick(id, first + 1.0, true).is_some());
        let id = 7_000_002;
        let first = wait(id, 0);
        assert!(lick(id, first - 1.0, false).is_none());
        assert!(lick(id, first + 1.0, true).is_none(), "put off while it moved");
    }

    #[test]
    fn its_egg_goes_on_sand_dirt_grass_or_moss() {
        assert!(nest("minecraft:sand") && nest("minecraft:grass_block") && nest("minecraft:moss_block"));
        assert!(!nest("minecraft:stone") && !nest("minecraft:water"));
    }
}
