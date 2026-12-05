//! Aether-Maw (SPECS.md): a great serpent of the End with two pairs of ribbon fins and three jaws, of the Sunrise
//! Creatures series.
//!
//! An Aether-Maw is a copy of the wandering trader drawn with its own model (`model.rs`), its eyes and the tips of its
//! lure full-bright (`emissive`). It never lands: it wanders through the End's air from one point to the next (the
//! library's `flight`), eats the chorus fruit it finds on the ground and grazes on the chorus plants (`life`); it
//! comes out near players in the End (`spawn`). It leaves everyone alone, but turns on whoever hits it (the library's
//! `anger`), its three jaws opening wide, biting and breathing the dragon's breath.
//!
//! A chorus fruit thrown to a wild one may befriend it (the library's `friend`): it keeps by its friend, hovers
//! where it is told to stay, answers the whistle; fitted with a saddle (the library's `saddle`), its friend rides it
//! (the library's ridden flight, `creature::flight::Ridden`). Two befriended ones fed chorus fruit lay an egg, hatched
//! in the library's incubator (`growth`).
//!
//! Its box is wide and low (`SIZE`); its client box is as tall as it is (`client_box`), and the crosshair picks it by
//! its outline, its head and tail reaching well out of its box (`creature::pick`).
// The library's settings are built with `..Type::DEFAULT` even when every field is given: a field the library adds
// later then takes its default (docs/CONVENTIONS.md, "Library structs").
#![allow(clippy::needless_update)]
mod life;
mod model;
mod spawn;

use std::sync::Arc;

use creature::bestiary::{Fact, Species};
use creature::flight::{Riding, Wings};
use life::Action;
use mod_api::{
    BlockEntityDrawContext, ClientHost, EmissiveEvent, EntityInteractEvent, EntityJoinLevelEvent, EntityMountEvent,
    EntityRenderState, EntityRenderer, EntityTickPostEvent, Flow, Hand, Hooks, HostSide, InteractionResult,
    LevelTickPostEvent, LivingDeathEvent, LivingDropsEvent, RegisterEntityRenderersEvent, Registrar,
    RegistrationContext, ServerHost, SoundSource,
};

pub const KIND: &str = "aether_maw:aether_maw";
const SPAWN_EGG: &str = "aether_maw:aether_maw_spawn_egg";
const TEXTURE: &str = "aether_maw:entity/aether_maw";
/// Its texture's full-bright overlay: its eyes and its lure's tips.
const GLOW: &str = "aether_maw:entity/aether_maw_glow";

/// Its box (blocks, SPECS §2): wide and low, its model drawn at its own size (about 5.7 blocks long).
const SIZE: creature::mob::Size = creature::mob::Size {
    width: 2.4,
    height: 1.6,
    eye_height: 1.2,
};
/// Its client box's height (the template's, a trader's 1.95 blocks, scaled: `client_box`).
const CLIENT_HEIGHT: f32 = 1.6;
/// Where the crosshair picks it (`creature::pick`): its head and tail reach well out of its box.
const OUTLINE: creature::pick::Outline = creature::pick::Outline {
    side: 1.0,
    depth: 3.0,
    height: 1.8,
    ..creature::pick::Outline::DEFAULT
};
/// Its health, pace and armour, as its content file sets them (SPECS §2).
const HEALTH: f64 = 60.0;
const SPEED: f64 = 0.25;
const ARMOR: f64 = 4.0;

/// Its sounds, the game's until its own (SPECS §2: CC0 recordings to pick).
pub(crate) const CALL: &str = "minecraft:entity.phantom.ambient";
const FLAP: &str = "minecraft:entity.phantom.flap";
const TAKEOFF: &str = "minecraft:entity.phantom.swoop";
const ROAR: &str = "minecraft:entity.ender_dragon.growl";
const SNAP: &str = "minecraft:entity.fox.bite";
const EAT: &str = "minecraft:entity.generic.eat";
const BREATH_SOUND: &str = "minecraft:entity.ender_dragon.shoot";
/// The dragon's breath (SPECS §2), three seconds long: how far it reaches ahead of its jaws (blocks), how wide it
/// spreads (blocks to each side at its end, besides a block), what each of its hurts does to each creature in it (but
/// its rider and its friend: twice a second), how often its sound plays again (ticks).
const BREATH_REACH: f64 = 4.5;
const BREATH_SPREAD: f64 = 1.5;
const BREATH_HURTS: f32 = 2.0;
const BREATH_SOUND_EVERY: i32 = 20;
/// Where its jaws are, ahead of its middle and up (blocks).
const JAWS_AHEAD: f64 = 2.2;
const JAWS_UP: f64 = 1.2;
/// Its bite's damage, and what a chorus fruit heals it, on the ground or grazed (SPECS §2).
const BITE: f32 = 7.0;
const FRUIT_HEALS: f32 = 4.0;
const GRAZE_HEALS: f32 = 2.0;
/// What it eats, and how far it sees one on the ground (blocks); how often it looks (ticks).
const FRUIT: &str = "minecraft:chorus_fruit";
const SEES_FRUIT: f64 = 12.0;
const LOOK_EVERY: i32 = 10;
/// A chorus fruit thrown to a wild one befriends it one time in this many (SPECS §3).
const BEFRIENDS_ONE_IN: u64 = 5;

/// Its flight (the library's `flight`): a big, slow glider.
pub(crate) static WINGS: Wings = Wings {
    cruise: 0.45,
    dive: 1.0,
    flap: FLAP,
    takeoff: TAKEOFF,
    pace: |_| 1.0,
    ..Wings::DEFAULT
};

/// Ridden (SPECS §3, the library's `Ridden`): as the vulture, a little faster on the ground; the special ability key
/// makes it breathe the dragon's breath; held still in the air, S backs it up, up to 0.12 blocks a tick.
static RIDING: Riding = Riding {
    walk: 0.12,
    air_back: 0.12,
    ability: life::ridden_breath,
    ..Riding::DEFAULT
};

/// Its egg (SPECS §4): laid by two befriended ones in love, dropped beside the mother, hatched in the library's
/// incubator; a wild one may drop one as it dies (the library's `growth`).
const LAID_EGG: &str = "aether_maw:aether_maw_egg";
/// Its love food: fed by its friend, a grown befriended one falls in love, a young one grows faster.
const LOVE_FOOD: &[&str] = &[FRUIT];
/// Its breeding (the library's `growth`): an egg rather than a baby; a young one grows up in 20 minutes. The pair fly
/// to each other (`Mate::flying`).
static BREEDING: creature::growth::Breeding = creature::growth::Breeding {
    kind: KIND,
    young: 24_000,
    pause: 6_000,
    love: 600,
    meal: 1_200,
    search: 16.0,
    near: 3.0,
    pace: 1.0,
    egg: Some(LAID_EGG),
    ..creature::growth::Breeding::DEFAULT
};
/// Its egg in the incubator: best hot, at 90 degrees, hatching in 10 minutes there.
static INCUBATED: creature::incubator::Egg = creature::incubator::Egg {
    item: LAID_EGG,
    breeding: &BREEDING,
    warmth: 90,
    hatch: 12_000,
    fact: Some(HATCH_FACT),
    ..creature::incubator::Egg::DEFAULT
};
static EGG_PAGE: creature::items::ItemPage = creature::items::ItemPage {
    item: LAID_EGG,
    dropped_by: &[KIND],
    given_by: &[],
    uses: &[creature::items::Use {
        icon: creature::incubator::ITEM,
        key: "bestiary.aether_maw.item.aether_maw_egg.use",
    }],
    ..creature::items::ItemPage::DEFAULT
};

/// Where it lives (SPECS §2): all over the End, its islands and the void between them, away from the dragon's island
/// (`spawn`).
const BIOMES: &[&str] = &[
    "minecraft:the_end",
    "minecraft:end_highlands",
    "minecraft:end_midlands",
    "minecraft:small_end_islands",
];

const CHORUS_FACT: &str = "chorus";
const BLOOM_FACT: &str = "bloom";
const BEFRIEND_FACT: &str = "befriend";
const RIDE_FACT: &str = "ride";
const HATCH_FACT: &str = "hatch";
const BREATH_FACT: &str = "breath";

/// Its page (SPECS §6): the biomes met in, its facts; drawn small, its jaws half open.
static BESTIARY: Species = Species {
    id: KIND,
    biomes: BIOMES,
    wild: |id| creature::friend::of(id).is_none(),
    facts: &[
        Fact {
            id: CHORUS_FACT,
            item: FRUIT,
            key: "bestiary.aether_maw.chorus",
        },
        Fact {
            id: BLOOM_FACT,
            item: "minecraft:ender_pearl",
            key: "bestiary.aether_maw.bloom",
        },
        Fact {
            id: BREATH_FACT,
            item: "minecraft:dragon_breath",
            key: "bestiary.aether_maw.breath",
        },
        Fact {
            id: BEFRIEND_FACT,
            item: "minecraft:popped_chorus_fruit",
            key: "bestiary.aether_maw.befriend",
        },
        Fact {
            id: RIDE_FACT,
            item: creature::saddle::SADDLE,
            key: "bestiary.aether_maw.ride",
        },
        Fact {
            id: HATCH_FACT,
            item: LAID_EGG,
            key: "bestiary.aether_maw.hatch",
        },
    ],
    icon: SPAWN_EGG,
    scheme: None,
    rarity: creature::bestiary::Rarity::Rare,
    draw: |draw, _| {
        creature::model::draw_shown(
            draw,
            &model::AETHER_MAW,
            TEXTURE,
            &|part| pose(part, &Frame::in_the_guide()),
            &|part| part != "saddle",
            creature::model::WHITE,
        );
    },
    draw_scale: 0.15,
    draw_lift: 0.0,
    ..Species::DEFAULT
};

/// A young one's size: half its size as it hatches, growing to its full size.
fn age_size(id: u32) -> f32 {
    0.5 + 0.5 * creature::growth::growth(id, &BREEDING)
}

/// Its box's scale, its client box's (`creature::mob::client_box_scale`) times its age's size, set when it differs.
fn client_box(host: &mut dyn ServerHost, id: u32) {
    let scale = f64::from(creature::mob::client_box_scale(KIND) * age_size(id));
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

/// From `entity_tick_post`, for each Aether-Maw: its friend's, its saddle's and its age's saves, its box, its rider,
/// the chorus fruit near it, its behaviours, what they queued, its sounds, its despawning (a wild one's, far from
/// players).
fn tick(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    creature::friend::tick(host, id);
    creature::saddle::tick(host, id);
    creature::growth::tick(host, id, |_| None);
    creature::growth::births(host, dimension, &BREEDING);
    client_box(host, id);
    creature::ride::read(&*host, id);
    let age = host.entity(id).and_then(|e| e.tick_count(&*host)).unwrap_or(0);
    if (age + id as i32) % LOOK_EVERY == 0 {
        let found = host.entity(id).and_then(|e| {
            let (at, level) = (e.position(&*host)?, e.level(&*host)?);
            creature::food::nearest(&*host, level, at, SEES_FRUIT, |item| item == FRUIT)
        });
        life::set_food(id, found);
    }
    creature::body::tick(host, id, || {
        vec![
            Box::new(life::Upkeep),
            Box::new(creature::flight::Ridden::new(&RIDING, &WINGS)),
            Box::new(life::Fight::default()),
            Box::new(creature::growth::Mate::flying(&BREEDING, &WINGS)),
            Box::new(life::Eat::default()),
            Box::new(life::Stay::default()),
            Box::new(life::Graze::default()),
            Box::new(life::Roam::default()),
        ]
    });
    for action in life::actions() {
        act(host, dimension, action);
    }
    creature::sounds::play_queued(host, id, SoundSource::Neutral);
    let befriended = creature::friend::of(id).is_some();
    creature::mob::despawn_far(host, dimension, id, befriended);
}

/// Every player near Aether-Maw `maw` learns `fact`.
fn teach(host: &mut dyn ServerHost, dimension: &str, maw: u32, fact: &str) {
    let Some(at) = host.entity(maw).and_then(|e| e.position(&*host)) else {
        return;
    };
    for player in creature::bestiary::players_near(&*host, dimension, at) {
        creature::bestiary::learn(host, player, KIND, fact);
    }
}

/// What a behaviour queued (`life::Action`).
fn act(host: &mut dyn ServerHost, dimension: &str, action: Action) {
    match action {
        Action::Roar { maw } => {
            if let Some((level, at)) = creature::mob::place(&*host, maw, 1.0) {
                level.play_sound(host, ROAR, at, SoundSource::Neutral, 0.6, 1.6, None);
            }
            teach(host, dimension, maw, BLOOM_FACT);
        }
        Action::Bite { maw, target } => {
            let (Some(me), Some(t)) = (host.entity(maw), host.entity(target)) else {
                return;
            };
            if let Some(l) = host.living(me) {
                l.swing(host, Hand::Main, true);
            }
            if let Some((level, at)) = creature::mob::place(&*host, maw, 1.0) {
                level.play_sound(host, SNAP, at, SoundSource::Neutral, 1.0, 0.5, None);
            }
            t.hurt(host, "minecraft:mob_attack", BITE, Some(me), Some(me));
        }
        Action::Eat { maw, item, thrower } => {
            if !creature::food::take_one(host, item) {
                return;
            }
            creature::sounds::queue(maw, EAT, 1.0, 0.7);
            if let Some(l) = host.entity(maw).and_then(|e| host.living(e)) {
                l.heal(host, FRUIT_HEALS);
            }
            teach(host, dimension, maw, CHORUS_FACT);
            // A fruit a player threw to a wild one may befriend it.
            if let Some(player) = thrower.and_then(|t| creature::mob::player_of(&*host, t)) {
                let sign_at = creature::mob::place(&*host, maw, 1.6);
                creature::friend::try_befriend(
                    host,
                    maw,
                    player,
                    BEFRIENDS_ONE_IN,
                    maw ^ item,
                    (KIND, BEFRIEND_FACT),
                    sign_at,
                );
            }
        }
        Action::Breath { maw, yaw, first, hurts } => breath(host, dimension, maw, yaw, first, hurts),
        Action::Graze { maw } => {
            creature::sounds::queue(maw, EAT, 1.0, 0.8);
            if let Some(l) = host.entity(maw).and_then(|e| host.living(e)) {
                l.heal(host, GRAZE_HEALS);
            }
            if let Some((level, at)) = creature::mob::place(&*host, maw, 0.6) {
                creature::particles::puff(host, level, "minecraft:end_rod", at, 0.5, 4);
            }
            teach(host, dimension, maw, CHORUS_FACT);
        }
    }
}

/// A tick of the dragon's breath (SPECS §2) of Aether-Maw `maw` facing `yaw`: a cone of purple breath from its jaws,
/// `BREATH_REACH` blocks ahead; when it `hurts`, every living thing in it but the Aether-Maw itself, its rider and its
/// friend is hurt. Its sound as it starts (`first`), and again now and then.
fn breath(host: &mut dyn ServerHost, dimension: &str, maw: u32, yaw: f32, first: bool, hurts: bool) {
    let Some(me) = host.entity(maw) else {
        return;
    };
    let (Some(at), Some(level)) = (me.position(&*host), me.level(&*host)) else {
        return;
    };
    let (s, c) = f64::from(yaw).to_radians().sin_cos();
    let ahead = [-s, c];
    let jaws = [
        at[0] + ahead[0] * JAWS_AHEAD,
        at[1] + JAWS_UP,
        at[2] + ahead[1] * JAWS_AHEAD,
    ];
    let age = me.tick_count(&*host).unwrap_or(0);
    if first || age % BREATH_SOUND_EVERY == 0 {
        level.play_sound(host, BREATH_SOUND, jaws, SoundSource::Neutral, 0.8, 1.3, None);
    }
    let mut d = 0.5;
    while d <= BREATH_REACH {
        let p = [jaws[0] + ahead[0] * d, jaws[1] - d * 0.08, jaws[2] + ahead[1] * d];
        let spread = 0.2 + d / BREATH_REACH * BREATH_SPREAD * 0.5;
        creature::particles::puff(host, level, "minecraft:reverse_portal", p, spread, 4);
        creature::particles::puff(host, level, "minecraft:witch", p, spread, 1);
        d += 0.6;
    }
    if !hurts {
        return;
    }
    let rider = creature::ride::of(maw).map(|r| r.player);
    let friend = creature::friend::of(maw);
    let r = BREATH_REACH + 1.0;
    let near = level
        .entities_in(
            &*host,
            [jaws[0] - r, jaws[1] - 3.0, jaws[2] - r],
            [jaws[0] + r, jaws[1] + 3.0, jaws[2] + r],
        )
        .unwrap_or_default();
    for e in near {
        if e.id() == maw || host.living(e).is_none() {
            continue;
        }
        let player = creature::mob::player_of(&*host, e.id());
        if player.is_some_and(|p| rider == Some(p) || friend.is_some_and(|f| f.is(p))) {
            continue;
        }
        let Some(q) = e.position(&*host) else {
            continue;
        };
        // In the cone: ahead of the jaws, within its reach, no further to a side than it has spread there.
        let (dx, dz) = (q[0] - jaws[0], q[2] - jaws[2]);
        let along = dx * ahead[0] + dz * ahead[1];
        let aside = (dx * ahead[1] - dz * ahead[0]).abs();
        if (0.0..=BREATH_REACH).contains(&along) && aside <= 1.0 + along / BREATH_REACH * BREATH_SPREAD {
            e.hurt(host, "minecraft:dragon_breath", BREATH_HURTS, Some(me), Some(me));
        }
    }
    teach(host, dimension, maw, BREATH_FACT);
}

/// Its friend's right-click, on the server (SPECS §3, §4): chorus fruit feeds it (in love, or a young one growing
/// faster: the library's `growth::feed`); a saddle is fitted on a grown one (the library's `saddle`); a saddled grown
/// one carries them (but sneaking); otherwise it is told to stay or to follow (the library's `friend`).
fn clicked(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if creature::growth::feed(host, event, &BREEDING, LOVE_FOOD) {
        return Some(InteractionResult::Success);
    }
    let (Some(player), Ok(id)) = (host.players().acting_player(), u32::try_from(event.entity)) else {
        return Some(InteractionResult::Consume);
    };
    let mine = creature::friend::of(id).is_some_and(|f| f.is(player.uuid()));
    if mine && !creature::growth::is_young(id) {
        if creature::saddle::fit(host, id, player, event.hand) {
            return Some(InteractionResult::Success);
        }
        let sneaking = player.entity().is_shift_key_down(&*host).unwrap_or(false);
        let name_tag = event
            .stack
            .is_some_and(|s| creature::hand::is(&*host, s, "minecraft:name_tag"));
        if creature::saddle::on(id) && !sneaking && !name_tag {
            if creature::friend::sits(id) {
                creature::friend::set_staying(id, false);
            }
            if let Some(maw) = host.entity(id) {
                let _ = player.entity().start_riding(host, maw, true);
                creature::bestiary::learn(host, player.uuid(), KIND, RIDE_FACT);
            }
            return Some(InteractionResult::Success);
        }
    }
    creature::friend::right_click(HostSide::Server(host), event, KIND, 1.8)
}

/// What its pose reads of a frame: its age, its flight's pitch and its head's turn (the bank), whether it beats its
/// fins, and how far its jaws are open (0 closed, 1 the three-jaw bloom).
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    age: f32,
    pitch: f32,
    head_yaw: f32,
    flapping: bool,
    open: f32,
}

impl Frame {
    /// In the guide: gliding, its jaws half open.
    fn in_the_guide() -> Frame {
        Frame {
            open: 0.6,
            ..Frame::default()
        }
    }
}

/// Its jaws at rest, a little parted (the model's are wide open: the bloom); grazing, they open and close this much
/// more.
const JAWS_REST: f32 = 0.15;
const JAWS_NIBBLE: f32 = 0.35;
/// How far each jaw closes from the model's bloom (degrees, x y z; the right jaw mirrored).
const UPPER_CLOSES: f32 = 22.0;
const LOWER_CLOSES: [f32; 3] = [-18.0, -30.0, 12.0];
/// Its fins' ripple: how fast and how far, gliding and beating them (hovering, climbing).
const RIPPLE: [(f32, f32); 2] = [(0.12, 6.0), (0.35, 14.0)];
/// Its tail's waves: how fast, and how far each joint bends (degrees: the hips', and how much more each joint on).
const TAIL_PACE: f32 = 0.15;
const TAIL_WAVE: (f32, f32) = (3.0, 2.2);
/// Its legs' strokes: how fast, and how far the thigh, the shin and the foot swing (degrees).
const LEG_PACE: f32 = 0.12;
const LEG_SWING: [f32; 3] = [14.0, 18.0, 22.0];
const PI: f32 = std::f32::consts::PI;
/// Its jaws opening into the bloom and closing, eased (the library's `Ease`).
static BLOOM: creature::model::Ease = creature::model::Ease::new(6.0);

/// A fin's group (`fin_front_left_3`): its side (1 left, -1 right), whether a hind one, and which length (1 the root).
fn fin(name: &str) -> Option<(f32, bool, u32)> {
    let rest = name.strip_prefix("fin_")?;
    let side = if rest.contains("_left") { 1.0 } else { -1.0 };
    let length = rest.rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(1);
    Some((side, rest.starts_with("hind"), length))
}

/// How it holds itself this frame (SPECS §2): always in flight, its body takes the flight's pitch and banks with the
/// turn, its fins ripple from root to tip (faster as it beats them), its tail waves up and down joint by joint, its
/// legs paddle; its three jaws close but for a little, open wide in the bloom.
fn pose(name: &str, frame: &Frame) -> [f32; 3] {
    let shut = 1.0 - frame.open;
    if let Some((side, hind, length)) = fin(name) {
        let (speed, size) = RIPPLE[usize::from(frame.flapping)];
        let phase = length as f32 * 0.7 + if hind { 1.2 } else { 0.0 };
        let ripple = (frame.age * speed - phase).sin() * size;
        let root = if length > 1 { 1.0 } else { 0.6 };
        return [0.0, 0.0, side * ripple * root];
    }
    // Its body sways a little side to side, and waves up and down from the hips to the lure, each joint after the one
    // before it and further, as a swimmer's.
    let sway = |k: f32| (frame.age * 0.07 - k * 0.8).sin() * 3.0;
    let wave = |k: f32| (frame.age * TAIL_PACE - k * 0.9).sin() * (TAIL_WAVE.0 + TAIL_WAVE.1 * k);
    let stroke = |phase: f32| (frame.age * LEG_PACE - phase).sin();
    let bank = (frame.head_yaw * 0.6).clamp(-35.0, 35.0);
    match name {
        "body" => [frame.pitch.clamp(-40.0, 40.0), 0.0, bank],
        "head" => [
            -frame.pitch.clamp(-40.0, 40.0) * 0.4,
            (-frame.head_yaw * 0.4).clamp(-25.0, 25.0),
            0.0,
        ],
        "jaw_upper" => [UPPER_CLOSES * shut, 0.0, 0.0],
        "jaw_left" => LOWER_CLOSES.map(|d| d * shut),
        "jaw_right" => [LOWER_CLOSES[0] * shut, -LOWER_CLOSES[1] * shut, -LOWER_CLOSES[2] * shut],
        "hips" => [wave(0.0), sway(0.0), 0.0],
        "seg_1" => [wave(1.0), sway(1.0), 0.0],
        "seg_2" => [wave(2.0), sway(2.0), 0.0],
        "seg_3" => [wave(3.0), sway(3.0), 0.0],
        "seg_4" => [wave(4.0), sway(4.0), 0.0],
        "tail" => [wave(5.0), sway(5.0), 0.0],
        "lure" => [wave(6.0), sway(6.0) * 2.0, 0.0],
        // Its legs paddle the air, one after the other: the thigh, then the shin, then the foot.
        "leg_left" => [stroke(0.0) * LEG_SWING[0], 0.0, 0.0],
        "leg_right" => [stroke(PI) * LEG_SWING[0], 0.0, 0.0],
        "shin_left" => [stroke(1.0) * LEG_SWING[1], 0.0, 0.0],
        "shin_right" => [stroke(PI + 1.0) * LEG_SWING[1], 0.0, 0.0],
        "foot_left" => [stroke(2.0) * LEG_SWING[2], 0.0, 0.0],
        "foot_right" => [stroke(PI + 2.0) * LEG_SWING[2], 0.0, 0.0],
        _ => [0.0; 3],
    }
}

/// Undoes the `minecraft:scale` `living_pose` drew with: it is for its box only (its client box, and a young one's
/// size), the model keeping its own size.
fn unscale(draw: &mut dyn BlockEntityDrawContext, mob: Option<&mod_api::LivingRenderState>) {
    let scale = mob.map_or(1.0, |m| m.scale);
    if scale > 0.0 && scale != 1.0 {
        draw.scale([1.0 / scale; 3]);
    }
}

/// Its own model, posed by `pose` every frame, at its own size (a young one smaller).
struct Draw;

impl EntityRenderer for Draw {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let mob = entity.living.as_ref();
        let id = entity.id;
        let in_screen = id == creature::model::IN_A_SCREEN;
        let frame = if in_screen {
            Frame::in_the_guide()
        } else {
            let bloom = BLOOM.at(id, entity.age, life::blooming(id));
            let nibble = if life::nibbling(id) {
                (entity.age * 0.6).sin().abs() * JAWS_NIBBLE
            } else {
                0.0
            };
            Frame {
                age: entity.age,
                pitch: mob.map_or(0.0, |m| m.x_rot),
                head_yaw: mob.map_or(0.0, |m| m.y_rot),
                flapping: creature::flight::flapping(id),
                open: (JAWS_REST + nibble).max(bloom),
            }
        };
        draw.push();
        creature::model::living_pose(draw, entity);
        unscale(draw, mob);
        let young = if in_screen { 1.0 } else { age_size(id) };
        let saddled = !in_screen && creature::saddle::on(id);
        draw.scale([young; 3]);
        let pose = |part: &str| pose(part, &frame);
        creature::model::draw_shown(
            draw,
            &model::AETHER_MAW,
            TEXTURE,
            &pose,
            &|part| part != "saddle" || saddled,
            creature::model::tint(mob),
        );
        draw.pop();
        Ok(())
    }
}

#[derive(Default)]
struct AetherMaw;

#[mod_api::sunrise_mod]
impl Hooks for AetherMaw {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        creature::mob::ours(KIND, SIZE);
        creature::mob::scale_client_box_to(KIND, CLIENT_HEIGHT);
        // Its attribute row (a type only its content file declares has none: its `minecraft:scale`, its client box,
        // couldn't be set), with the values its content file sets.
        let _ = r.declare_entity_attributes(
            "aether_maw",
            "minecraft:wandering_trader",
            vec![
                ("minecraft:max_health".into(), HEALTH),
                ("minecraft:movement_speed".into(), SPEED),
                ("minecraft:armor".into(), ARMOR),
            ],
        );
        creature::pick::outline(KIND, OUTLINE);
        creature::anger::register(KIND);
        creature::bestiary::register(&BESTIARY);
        creature::incubator::register(&INCUBATED);
        creature::bestiary::register_item(&EGG_PAGE);
        creature::whistle::answers(KIND, &creature::whistle::Whistle::DEFAULT);
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(KIND.into(), Arc::new(Draw));
    }

    /// Joining: its client box as tall as it is.
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind == KIND {
            client_box(host, event.entity);
        }
        Flow::Continue
    }

    /// Right-click (SPECS §3): its friend's (`clicked`); never the trading screen its template would open, on both
    /// sides.
    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        if event.kind != KIND {
            return None;
        }
        match host {
            HostSide::Server(server) => clicked(server, event),
            client => creature::friend::right_click(client, event, KIND, 1.8),
        }
    }

    /// Ridden, a rider getting off in the air (sneaking to descend) stays on; one getting off leaves their keys behind.
    fn entity_mount(&self, host: &mut dyn ServerHost, event: &mut EntityMountEvent<'_>) -> Flow {
        if event.vehicle_kind != KIND || event.mounting {
            return Flow::Continue;
        }
        if creature::ride::keep_seated(&*host, event.vehicle) {
            return Flow::Cancel;
        }
        if let Some(player) = creature::mob::player_of(&*host, event.entity) {
            creature::ride::left(player);
        }
        Flow::Continue
    }

    /// In the End, now and then, one comes out near a player (`spawn`).
    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            spawn::tick(host, event.level);
        }
    }

    fn entity_tick_post(&self, host: HostSide, event: &mut EntityTickPostEvent<'_>) {
        creature::mob::each_ticked(host, event, |host, event| {
            if event.kind == KIND {
                tick(host, event.dimension, event.entity);
            }
        });
    }

    /// Dying: its saddle drops; a wild one may drop an egg (the library's `growth::wild_egg`).
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if event.kind == KIND {
            creature::saddle::died(host, event.entity);
            creature::growth::wild_egg(host, event.entity, &BREEDING);
        }
        Flow::Continue
    }

    /// A young one drops nothing (SPECS §5).
    fn living_drops(&self, _: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        if event.kind == KIND && creature::growth::is_young(event.entity) {
            event.drops.clear();
        }
        Flow::Continue
    }

    /// Its eyes and its lure's tips are full-bright.
    fn emissive(&self, _: &dyn ClientHost, event: &mut EmissiveEvent<'_>) {
        event.layers.push((TEXTURE, GLOW));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fin_s_group_tells_its_side_pair_and_length() {
        assert_eq!(fin("fin_front_left"), Some((1.0, false, 1)));
        assert_eq!(fin("fin_hind_right_4"), Some((-1.0, true, 4)));
        assert_eq!(fin("jaw_left"), None);
    }

    #[test]
    fn its_jaws_close_but_for_a_little_and_open_wide_in_the_bloom() {
        let rest = Frame {
            open: JAWS_REST,
            ..Frame::default()
        };
        assert!(pose("jaw_upper", &rest)[0] > 0.0);
        let bloom = Frame {
            open: 1.0,
            ..Frame::default()
        };
        assert_eq!(pose("jaw_upper", &bloom), [0.0; 3]);
        assert_eq!(pose("jaw_left", &bloom), [0.0; 3]);
    }

    #[test]
    fn its_mirrored_parts_move_alike() {
        let shut = Frame {
            age: 7.0,
            ..Frame::default()
        };
        let (l, r) = (pose("jaw_left", &shut), pose("jaw_right", &shut));
        assert_eq!((l[0], l[1], l[2]), (r[0], -r[1], -r[2]));
        let (l, r) = (pose("fin_front_left_3", &shut), pose("fin_front_right_3", &shut));
        assert_eq!(l[2], -r[2]);
    }

    #[test]
    fn its_tail_waves_up_and_down_more_at_each_joint_and_its_legs_paddle_in_turn() {
        // At its widest, each joint's up and down swing grows from the hips to the lure.
        let widest = |part: &str| {
            (0..200)
                .map(|t| {
                    pose(
                        part,
                        &Frame {
                            age: t as f32,
                            ..Frame::default()
                        },
                    )[0]
                    .abs()
                })
                .fold(0.0, f32::max)
        };
        assert!(widest("tail") > widest("seg_2") && widest("seg_2") > widest("hips"));
        let frame = Frame {
            age: 5.0,
            ..Frame::default()
        };
        assert!((pose("leg_left", &frame)[0] + pose("leg_right", &frame)[0]).abs() < 1e-3);
    }

    #[test]
    fn a_young_one_is_half_its_size() {
        assert!((age_size(9_200_001) - 1.0).abs() < 1e-6, "an unknown one is grown");
    }
}
