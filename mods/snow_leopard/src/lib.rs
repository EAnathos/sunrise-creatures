//! Snow Leopard (SPECS.md): an elusive big cat of snowy peaks and mountain slopes, of the Sunrise Creatures series.
//!
//! A snow leopard is a copy of the wandering trader drawn with its own model (`model.rs`, at `DRAWN` of its size). Wild,
//! it keeps away from players (`life::Shy`) and, hungry, stalks goats, rabbits, sheep and foxes crouched, then pounces
//! (the library's `hunt` and `anger`; `life::Hunt`); hit, it turns on whoever hit it the same way. A player holding raw
//! mutton or rabbit, sneaking, draws a wild one in (`life::Trust`): fed from their hand, it may become their friend
//! (the library's `friend`), following them, sitting where told, answering the whistle. Two befriended ones fed mutton
//! have a cub (the library's `growth`), half its size, growing up.
// The library's settings are built with `..Type::DEFAULT` even when every field is given: a field the library adds
// later then takes its default (docs/CONVENTIONS.md, "Library structs").
#![allow(clippy::needless_update)]
mod life;
mod model;

use std::sync::Arc;

use creature::bestiary::{Fact, Species};
use life::Action;
use mod_api::{
    BlockEntityDrawContext, EntityInteractEvent, EntityJoinLevelEvent, EntityRenderState, EntityRenderer,
    EntityTickPostEvent, Flow, Hand, Hooks, HostSide, InteractionResult, LivingDropsEvent,
    RegisterEntityRenderersEvent, Registrar, RegistrationContext, ServerHost, SoundSource,
};

pub const KIND: &str = "snow_leopard:snow_leopard";
const SPAWN_EGG: &str = "snow_leopard:snow_leopard_spawn_egg";
const TEXTURE: &str = "snow_leopard:entity/snow_leopard";

/// Its box (blocks, SPECS §2), its model drawn at `DRAWN` of its size (about 2 blocks long, tail included).
const SIZE: creature::mob::Size = creature::mob::Size {
    width: 0.8,
    height: 0.8,
    eye_height: 0.7,
};
const DRAWN: f32 = 0.6;
/// Its client box's height (the template's, a trader's 1.95 blocks, scaled: `client_box`).
const CLIENT_HEIGHT: f32 = 0.8;
/// Where the crosshair picks it (`creature::pick`): its head and its long tail reach out of its box.
const OUTLINE: creature::pick::Outline = creature::pick::Outline {
    side: 0.45,
    depth: 1.1,
    height: 0.85,
    ..creature::pick::Outline::DEFAULT
};
/// Its health and pace, as its content file sets them (SPECS §2); the block it steps up without a jump.
const HEALTH: f64 = 22.0;
const SPEED: f64 = 0.3;
const STEP: f64 = 1.0;

/// Its sounds, the game's until its own (SPECS §2: CC0 recordings to pick).
const SNARL: &str = "minecraft:entity.cat.hiss";
const BITE_SOUND: &str = "minecraft:entity.fox.bite";
const EAT: &str = "minecraft:entity.cat.eat";
const PURR: &str = "minecraft:entity.cat.purr";
/// Its bite's damage (SPECS §2).
const BITE: f32 = 5.0;
/// Fed from the hand, a wild one becomes its feeder's friend one time in this many (SPECS §3).
const BEFRIENDS_ONE_IN: u64 = 3;
/// How near it must be to be fed from the hand (blocks).
const FED_WITHIN: f64 = 3.0;

/// What it hunts when hungry (SPECS §2, the library's `hunt`): within 14 blocks; a catch keeps it fed 5 to 10 minutes.
static HUNTING: creature::hunt::Hunting = creature::hunt::Hunting {
    prey: &[
        "minecraft:goat",
        "minecraft:rabbit",
        "minecraft:sheep",
        "minecraft:fox",
        "minecraft:chicken",
    ],
    range: 14.0,
    height: 4.0,
    fed_for: (6_000, 12_000),
    every: 20,
    ..creature::hunt::Hunting::DEFAULT
};

/// Its breeding (SPECS §4, the library's `growth`): two befriended ones fed mutton or rabbit by their friend have a cub,
/// which grows up in 20 minutes.
static BREEDING: creature::growth::Breeding = creature::growth::Breeding {
    kind: KIND,
    young: 24_000,
    pause: 6_000,
    love: 600,
    meal: 1_200,
    search: 10.0,
    near: 2.0,
    pace: 1.0,
    ..creature::growth::Breeding::DEFAULT
};

/// Where it lives (SPECS §2).
const BIOMES: &[&str] = &[
    "minecraft:snowy_slopes",
    "minecraft:jagged_peaks",
    "minecraft:frozen_peaks",
    "minecraft:grove",
];

const POUNCE_FACT: &str = "pounce";
const TRUST_FACT: &str = "trust";
const CUB_FACT: &str = "cub";

/// Its page (SPECS §5): the biomes met in, its facts.
static BESTIARY: Species = Species {
    id: KIND,
    biomes: BIOMES,
    wild: |id| creature::friend::of(id).is_none(),
    facts: &[
        Fact {
            id: POUNCE_FACT,
            item: "minecraft:rabbit_foot",
            key: "bestiary.snow_leopard.pounce",
        },
        Fact {
            id: TRUST_FACT,
            item: "minecraft:mutton",
            key: "bestiary.snow_leopard.trust",
        },
        Fact {
            id: CUB_FACT,
            item: "minecraft:snowball",
            key: "bestiary.snow_leopard.cub",
        },
    ],
    icon: SPAWN_EGG,
    scheme: None,
    rarity: creature::bestiary::Rarity::Rare,
    draw: |draw, _| {
        draw.push();
        draw.scale([DRAWN; 3]);
        creature::model::draw(draw, &model::SNOW_LEOPARD, TEXTURE, &|part| {
            pose(part, &Frame::default())
        });
        draw.pop();
    },
    draw_scale: 0.6,
    draw_lift: 0.0,
    ..Species::DEFAULT
};

/// A young one's size: half its size as it is born, growing to its full size.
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

/// From `entity_tick_post`, for each snow leopard: its friend's and its age's saves, its births, its box, its hunger,
/// its behaviours, what they queued, its sounds, its purr by its friend, its despawning (a wild one's, far from
/// players).
fn tick(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    creature::friend::tick(host, id);
    creature::growth::tick(host, id, |_| None);
    for (_, owner) in creature::growth::births(host, dimension, &BREEDING) {
        if let Some(owner) = owner {
            creature::bestiary::learn(host, owner, KIND, CUB_FACT);
        }
    }
    client_box(host, id);
    creature::hunt::tick(host, id, &HUNTING);
    creature::body::tick(host, id, || {
        vec![
            Box::new(life::Hunt::default()),
            Box::new(life::Stay),
            Box::new(creature::growth::Mate::new(&BREEDING)),
            Box::new(creature::friend::Follow::new(&life::FOLLOWING)),
            Box::new(life::Trust),
            Box::new(life::Shy::default()),
            Box::new(life::Prowl::default()),
        ]
    });
    for action in life::actions() {
        act(host, dimension, action);
    }
    let befriended = creature::friend::of(id).is_some();
    if befriended && creature::friend::sits(id) {
        let age = host.entity(id).and_then(|e| e.tick_count(&*host)).unwrap_or(0);
        if (age + id as i32) % 400 == 0 {
            creature::sounds::queue(id, PURR, 0.8, 1.0);
        }
    }
    creature::sounds::play_queued(host, id, SoundSource::Neutral);
    creature::mob::despawn_far(host, dimension, id, befriended);
}

/// Every player near snow leopard `cat` learns `fact`.
fn teach(host: &mut dyn ServerHost, dimension: &str, cat: u32, fact: &str) {
    let Some(at) = host.entity(cat).and_then(|e| e.position(&*host)) else {
        return;
    };
    for player in creature::bestiary::players_near(&*host, dimension, at) {
        creature::bestiary::learn(host, player, KIND, fact);
    }
}

/// What a behaviour queued (`life::Action`).
fn act(host: &mut dyn ServerHost, dimension: &str, action: Action) {
    match action {
        Action::Pounce { cat } => {
            creature::sounds::queue(cat, SNARL, 0.8, 0.6);
            teach(host, dimension, cat, POUNCE_FACT);
        }
        Action::Bite { cat, target } => {
            let (Some(me), Some(t)) = (host.entity(cat), host.entity(target)) else {
                return;
            };
            if let Some(l) = host.living(me) {
                l.swing(host, Hand::Main, true);
            }
            creature::sounds::queue(cat, BITE_SOUND, 1.0, 0.8);
            t.hurt(host, "minecraft:mob_attack", BITE, Some(me), Some(me));
            creature::hunt::caught(&*host, cat, target, &HUNTING);
        }
    }
}

/// A wild one drawn in, fed from the hand (SPECS §3): `player` holding raw mutton or rabbit right-clicks a grown wild
/// one within `FED_WITHIN` blocks: it eats one (not in creative), and becomes their friend one time in
/// `BEFRIENDS_ONE_IN` (hearts, or smoke; "Trust" learnt). Whether it ate.
fn fed_by_hand(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> bool {
    let (Some(player), Ok(id)) = (host.players().acting_player(), u32::try_from(event.entity)) else {
        return false;
    };
    if creature::friend::of(id).is_some() || creature::growth::is_young(id) {
        return false;
    }
    let food = event
        .stack
        .is_some_and(|s| life::FOODS.contains(&creature::hand::id(&*host, s).as_str()));
    let near = match (
        player.entity().position(&*host),
        host.entity(id).and_then(|e| e.position(&*host)),
    ) {
        (Some(p), Some(at)) => creature::body::distance(p, at) <= FED_WITHIN,
        _ => false,
    };
    if !food || !near {
        return false;
    }
    creature::hand::use_one(host, player, event.hand);
    creature::sounds::queue(id, EAT, 1.0, 1.0);
    let seed = host.entity(id).and_then(|e| e.tick_count(&*host)).unwrap_or(0) as u32 ^ id;
    let sign_at = creature::mob::place(&*host, id, 0.9);
    creature::friend::try_befriend(
        host,
        id,
        player.uuid(),
        BEFRIENDS_ONE_IN,
        seed,
        (KIND, TRUST_FACT),
        sign_at,
    );
    true
}

/// What its pose reads of a frame: its walk, its age, its head's turn and pitch, how far it is crouched and sat (eased),
/// whether it is in the air on a pounce.
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    walk: f32,
    speed: f32,
    age: f32,
    head_yaw: f32,
    pitch: f32,
    crouch: f32,
    sit: f32,
    leaping: bool,
}

/// Crouched: how low its body goes (texels) and how its legs splay forward and back (degrees). Sitting: how far its body
/// tips up and how low its rump goes (degrees, texels), its hind legs folded forward under it (degrees). Leaping: its
/// front legs reaching forward and its hind legs back (degrees).
const CROUCH_DROP: f32 = 2.5;
const CROUCH_LEGS: f32 = 25.0;
const SIT_TIP: f32 = 24.0;
const SIT_DROP: f32 = 3.0;
const SIT_HIND: f32 = 70.0;
const LEAP_FRONT: f32 = 60.0;
const LEAP_HIND: f32 = 50.0;
/// Its crouch and its sit, eased in and out (the library's `Ease`).
static CROUCH: creature::model::Ease = creature::model::Ease::new(5.0);
static SIT: creature::model::Ease = creature::model::Ease::new(10.0);

/// How it holds itself this frame (SPECS §2): walking, its legs step in diagonal pairs and its long tail sways, low and
/// curling up at its end; crouched, low, its legs splayed, its head down and its tail's tip twitching; leaping, its
/// front legs reach forward and its hind legs back; sitting, it sits up on its haunches, its tail curled round it.
fn pose(name: &str, frame: &Frame) -> [f32; 3] {
    let moving = frame.speed.min(1.0) * (1.0 - frame.sit);
    let step = (frame.walk * 0.6662).cos() * 32.0 * moving;
    let crouch = frame.crouch * (1.0 - frame.sit);
    let leap = if frame.leaping { 1.0 } else { 0.0 };
    let tail = |k: f32| {
        let sway = (frame.age * 0.09 - k * 0.7).sin() * (6.0 + 3.0 * k);
        let twitch = (frame.age * 0.6).sin() * 12.0 * crouch * (k / 4.0);
        sway + twitch
    };
    match name {
        "front_left" | "hind_right" if frame.leaping => {
            if name == "front_left" {
                [-LEAP_FRONT, 0.0, 0.0]
            } else {
                [LEAP_HIND, 0.0, 0.0]
            }
        }
        "front_right" | "hind_left" if frame.leaping => {
            if name == "front_right" {
                [-LEAP_FRONT, 0.0, 0.0]
            } else {
                [LEAP_HIND, 0.0, 0.0]
            }
        }
        "front_left" => [step - CROUCH_LEGS * crouch + SIT_TIP * frame.sit, 0.0, 0.0],
        "front_right" => [-step - CROUCH_LEGS * crouch + SIT_TIP * frame.sit, 0.0, 0.0],
        "hind_left" => [-step + CROUCH_LEGS * crouch - SIT_HIND * frame.sit, 0.0, 0.0],
        "hind_right" => [step + CROUCH_LEGS * crouch - SIT_HIND * frame.sit, 0.0, 0.0],
        "body" => [-SIT_TIP * frame.sit - 8.0 * leap, 0.0, 0.0],
        "head" => [
            frame.pitch.clamp(-25.0, 25.0) + 14.0 * crouch + SIT_TIP * 0.6 * frame.sit,
            -frame.head_yaw.clamp(-40.0, 40.0),
            0.0,
        ],
        "ear_left" => [0.0, 0.0, -30.0 * crouch],
        "ear_right" => [0.0, 0.0, 30.0 * crouch],
        "tail_1" => [
            10.0 * crouch + 20.0 * frame.sit - 15.0 * leap,
            tail(1.0) + 40.0 * frame.sit,
            0.0,
        ],
        "tail_2" => [0.0, tail(2.0) + 35.0 * frame.sit, 0.0],
        "tail_3" => [0.0, tail(3.0) + 30.0 * frame.sit, 0.0],
        "tail_4" => [0.0, tail(4.0) + 25.0 * frame.sit, 0.0],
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

/// Its own model, posed by `pose` every frame, at `DRAWN` of its size (a young one smaller).
struct Draw;

impl EntityRenderer for Draw {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let mob = entity.living.as_ref();
        let id = entity.id;
        let in_screen = id == creature::model::IN_A_SCREEN;
        let frame = Frame {
            walk: mob.map_or(0.0, |m| m.walk_animation_pos),
            speed: mob.map_or(0.0, |m| m.walk_animation_speed),
            age: entity.age,
            head_yaw: mob.map_or(0.0, |m| m.y_rot),
            pitch: mob.map_or(0.0, |m| m.x_rot),
            crouch: if in_screen {
                0.0
            } else {
                CROUCH.at(id, entity.age, life::crouching(id))
            },
            sit: if in_screen { 0.0 } else { SIT.sit(id, entity.age) },
            leaping: !in_screen && life::leaping(id),
        };
        draw.push();
        creature::model::living_pose(draw, entity);
        unscale(draw, mob);
        let young = if in_screen { 1.0 } else { age_size(id) };
        draw.scale([DRAWN * young; 3]);
        let drop = CROUCH_DROP * frame.crouch * (1.0 - frame.sit) + SIT_DROP * frame.sit;
        draw.translate([0.0, -drop / 16.0, 0.0]);
        let pose = |part: &str| pose(part, &frame);
        creature::model::draw_shown(
            draw,
            &model::SNOW_LEOPARD,
            TEXTURE,
            &pose,
            &|_| true,
            creature::model::tint(mob),
        );
        draw.pop();
        Ok(())
    }
}

#[derive(Default)]
struct SnowLeopard;

#[mod_api::sunrise_mod]
impl Hooks for SnowLeopard {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        creature::mob::ours(KIND, SIZE);
        creature::mob::scale_client_box_to(KIND, CLIENT_HEIGHT);
        // Its attribute row (a type only its content file declares has none: its `minecraft:scale`, its client box,
        // couldn't be set), with the values its content file sets.
        let _ = r.declare_entity_attributes(
            "snow_leopard",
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
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(KIND.into(), Arc::new(Draw));
    }

    /// Joining: its client box as tall as it is, and a block in its stride (a ledge climbed without a jump).
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind == KIND {
            client_box(host, event.entity);
            if let Some(living) = host.entity(event.entity).and_then(|e| host.living(e)) {
                living.set_attribute_base(host, "minecraft:step_height", STEP);
            }
        }
        Flow::Continue
    }

    /// Right-click (SPECS §3): a wild one drawn in eats raw mutton or rabbit from the hand (`fed_by_hand`); its friend's
    /// mutton or rabbit feeds a befriended one (the library's `growth::feed`: in love, or a cub growing faster); else its
    /// friend's right-click tells it to sit or follow (the library's). Never the trading screen its template would
    /// open, on both sides.
    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        if event.kind != KIND {
            return None;
        }
        let host = match host {
            HostSide::Server(server) => {
                if fed_by_hand(server, event) || creature::growth::feed(server, event, &BREEDING, life::FOODS) {
                    return Some(InteractionResult::Success);
                }
                HostSide::Server(server)
            }
            client => client,
        };
        creature::friend::right_click(host, event, KIND, 0.9)
    }

    fn entity_tick_post(&self, host: HostSide, event: &mut EntityTickPostEvent<'_>) {
        creature::mob::each_ticked(host, event, |host, event| {
            if event.kind == KIND {
                tick(host, event.dimension, event.entity);
            }
        });
    }

    /// A cub drops nothing (SPECS §4).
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
    fn walking_its_legs_step_in_diagonal_pairs() {
        let walking = Frame {
            walk: 1.0,
            speed: 1.0,
            ..Frame::default()
        };
        assert_eq!(pose("front_left", &walking), pose("hind_right", &walking));
        assert_eq!(pose("front_right", &walking), pose("hind_left", &walking));
    }

    #[test]
    fn leaping_its_legs_stretch_and_sitting_its_hind_legs_fold() {
        let leaping = Frame {
            leaping: true,
            ..Frame::default()
        };
        assert_eq!(pose("front_left", &leaping)[0], -LEAP_FRONT);
        assert_eq!(pose("hind_left", &leaping)[0], LEAP_HIND);
        let sat = Frame {
            sit: 1.0,
            ..Frame::default()
        };
        assert_eq!(pose("hind_left", &sat)[0], -SIT_HIND);
        assert_eq!(pose("body", &sat)[0], -SIT_TIP);
    }

    #[test]
    fn it_lives_where_its_page_says_and_hunts_no_player() {
        assert!(BIOMES.contains(&"minecraft:snowy_slopes"));
        assert!(!HUNTING.prey.contains(&"minecraft:player"));
    }

    #[test]
    fn a_cub_is_half_its_size() {
        assert!((age_size(9_300_101) - 1.0).abs() < 1e-6, "an unknown one is grown");
    }
}
