//! Crocodile (SPECS.md): a heavy, armoured semi-aquatic crocodile of swamps, rivers and warm jungles, of the Sunrise
//! Creatures series.
//!
//! A crocodile is a copy of the wandering trader drawn with its own model (`model.rs`, at three quarters of its size).
//! It floats low in the water (the library's `floating`) and basks on the banks (`life`); a wild one hisses at a
//! player who comes too close and bites one who stays, fights back when hit (the library's `anger`) and, hungry, hunts
//! fish and farm animals (the library's `hunt`). It can't be tamed: only a chick hatched from its egg in the library's
//! incubator is a friend (whoever's egg it was, or whoever hatched it). Befriended ones, fed raw meat or fish, lay eggs (the library's
//! `growth`); a wild one sometimes drops one as it dies. It drops the library's reptile meat and leather.
//!
//! Its box is low and long (`SIZE`); its client box is as tall as it is (`client_box`), and the crosshair picks it by
//! its outline, its snout and tail reaching out of its box (`creature::pick`).
// The library's settings are built with `..Type::DEFAULT` even when every field is given: a field the library adds
// later then takes its default (docs/CONVENTIONS.md, "Library structs").
#![allow(clippy::needless_update)]
mod life;
mod model;

use std::sync::Arc;

use creature::bestiary::{Fact, Species};
use creature::state::EntityMap;
use life::Action;
use mod_api::{
    BlockEntityDrawContext, EntityInteractEvent, EntityJoinLevelEvent, EntityRenderState, EntityRenderer,
    EntityTickPostEvent, Flow, Hand, Hooks, HostSide, InteractionResult, LivingDeathEvent, LivingDropsEvent,
    RegisterEntityRenderersEvent, Registrar, RegistrationContext, ServerHost, SoundSource,
};

pub const KIND: &str = "crocodile:crocodile";
const SPAWN_EGG: &str = "crocodile:crocodile_spawn_egg";
const TEXTURE: &str = "crocodile:entity/crocodile";

/// Its box (blocks, SPECS §2): low and long, drawn at one and an eighth of its model (`DRAWN`).
const SIZE: creature::mob::Size = creature::mob::Size {
    width: 2.1,
    height: 1.05,
    eye_height: 0.75,
};
const DRAWN: f32 = 1.125;
/// Its client box's height (the template's, a trader's 1.95 blocks, scaled: `client_box`).
const CLIENT_HEIGHT: f32 = 1.05;
/// Where the crosshair picks it (`creature::pick`): its snout and tail reach out of its box.
const OUTLINE: creature::pick::Outline = creature::pick::Outline {
    side: 0.9,
    depth: 2.1,
    height: 0.9,
    ..creature::pick::Outline::DEFAULT
};
/// Its health, pace and armour, as its content file sets them (SPECS §2); the block it steps up without a jump.
const HEALTH: f64 = 26.0;
const SPEED: f64 = 0.2;
const ARMOR: f64 = 4.0;
const STEP: f64 = 1.0;

/// Its sounds, the game's until its own (SPECS §2: CC0 recordings to pick).
const HISS: &str = "minecraft:entity.cat.hiss";
const SNAP: &str = "minecraft:entity.fox.bite";
/// Its bite's damage (SPECS §2).
const BITE: f32 = 5.0;

/// Its egg (SPECS §4): laid by two befriended ones in love, dropped beside the mother, hatched in the library's
/// incubator at its warmth; a wild one may drop one as it dies (the library's `growth`).
const LAID_EGG: &str = "crocodile:crocodile_egg";
/// Its love food: fed by its friend, a grown befriended one falls in love, a young one grows faster.
const LOVE_FOOD: &[&str] = &[
    "minecraft:beef",
    "minecraft:porkchop",
    "minecraft:chicken",
    "minecraft:mutton",
    "minecraft:rabbit",
    "minecraft:cod",
    "minecraft:salmon",
];
/// Its breeding (the library's `growth`): an egg rather than a baby; a young one grows up in 20 minutes.
pub(crate) static BREEDING: creature::growth::Breeding = creature::growth::Breeding {
    kind: KIND,
    young: 24_000,
    pause: 6_000,
    love: 600,
    meal: 1_200,
    search: 10.0,
    near: 2.5,
    pace: 1.0,
    egg: Some(LAID_EGG),
    ..creature::growth::Breeding::DEFAULT
};
/// Its egg in the incubator: best at 45 degrees, hatching in 10 minutes there.
static INCUBATED: creature::incubator::Egg = creature::incubator::Egg {
    item: LAID_EGG,
    breeding: &BREEDING,
    warmth: 45,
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
        key: "bestiary.crocodile.item.crocodile_egg.use",
    }],
    ..creature::items::ItemPage::DEFAULT
};

/// Where it lives (SPECS §2).
const BIOMES: &[&str] = &[
    "minecraft:swamp",
    "minecraft:mangrove_swamp",
    "minecraft:river",
    "minecraft:jungle",
    "minecraft:sparse_jungle",
];

const HISS_FACT: &str = "hiss";
const HUNT_FACT: &str = "hunt";
const HATCH_FACT: &str = "hatch";

/// Its page (SPECS §6): the biomes met in, its facts.
static BESTIARY: Species = Species {
    id: KIND,
    biomes: BIOMES,
    wild: |id| creature::friend::of(id).is_none(),
    facts: &[
        Fact {
            id: HISS_FACT,
            item: "minecraft:bone",
            key: "bestiary.crocodile.hiss",
        },
        Fact {
            id: HUNT_FACT,
            item: "minecraft:cod",
            key: "bestiary.crocodile.hunt",
        },
        Fact {
            id: HATCH_FACT,
            item: LAID_EGG,
            key: "bestiary.crocodile.hatch",
        },
    ],
    icon: SPAWN_EGG,
    scheme: None,
    rarity: creature::bestiary::Rarity::Uncommon,
    draw: |draw, _| {
        draw.push();
        draw.scale([DRAWN; 3]);
        creature::model::draw(draw, &model::CROCODILE, TEXTURE, &|part| pose(part, &Frame::default()));
        draw.pop();
    },
    draw_scale: 0.233,
    draw_lift: 0.0,
    ..Species::DEFAULT
};

/// What it hunts when hungry (SPECS §2, the library's `hunt`): fish, frogs and farm animals, within 10 blocks; a catch
/// keeps it fed 4 to 8 minutes.
static HUNTING: creature::hunt::Hunting = creature::hunt::Hunting {
    prey: &[
        "minecraft:cod",
        "minecraft:salmon",
        "minecraft:tropical_fish",
        "minecraft:frog",
        "minecraft:chicken",
        "minecraft:pig",
        "minecraft:sheep",
        "minecraft:rabbit",
    ],
    range: 10.0,
    height: 3.0,
    fed_for: (4_800, 9_600),
    every: 20,
    ..creature::hunt::Hunting::DEFAULT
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

/// From `entity_tick_post`, for each crocodile: its friend's and its age's saves, its box, its hunting, its behaviours,
/// what they queued, its despawning (a wild one's, far from players).
fn tick(host: &mut dyn ServerHost, dimension: &str, id: u32) {
    creature::friend::tick(host, id);
    creature::growth::tick(host, id, |_| None);
    creature::growth::births(host, dimension, &BREEDING);
    client_box(host, id);
    creature::hunt::tick(host, id, &HUNTING);
    creature::body::tick(host, id, || {
        vec![
            Box::new(life::Upkeep),
            Box::new(life::Fight::default()),
            Box::new(life::Stay),
            Box::new(creature::growth::Mate::new(&BREEDING)),
            Box::new(life::PaddleAfter),
            Box::new(creature::friend::Follow::new(&life::FOLLOWING)),
            Box::new(life::Warn),
            Box::new(life::ashore()),
            Box::new(life::to_water()),
            Box::new(life::float()),
            Box::new(life::Bask::default()),
        ]
    });
    for action in life::actions() {
        act(host, dimension, action);
    }
    let wild = creature::friend::of(id).is_none();
    creature::mob::despawn_far(host, dimension, id, !wild);
}

/// What a behaviour queued (`life::Action`).
fn act(host: &mut dyn ServerHost, dimension: &str, action: Action) {
    match action {
        Action::Hiss { croc } => {
            let Some((level, at)) = creature::mob::place(&*host, croc, 0.4) else {
                return;
            };
            level.play_sound(host, HISS, at, SoundSource::Hostile, 1.0, 0.55, None);
            for player in creature::bestiary::players_near(&*host, dimension, at) {
                creature::bestiary::learn(host, player, KIND, HISS_FACT);
            }
        }
        Action::Bite { croc, target } => {
            let (Some(me), Some(t)) = (host.entity(croc), host.entity(target)) else {
                return;
            };
            if let Some(l) = host.living(me) {
                l.swing(host, Hand::Main, true);
            }
            if let Some((level, at)) = creature::mob::place(&*host, croc, 0.4) {
                level.play_sound(host, SNAP, at, SoundSource::Hostile, 1.0, 0.6, None);
            }
            t.hurt(host, "minecraft:mob_attack", BITE, Some(me), Some(me));
            // Prey caught (not a player): it is fed a while, and the players near learn it hunts.
            if creature::hunt::caught(&*host, croc, target, &HUNTING)
                && let Some(at) = me.position(&*host)
            {
                for p in creature::bestiary::players_near(&*host, dimension, at) {
                    creature::bestiary::learn(host, p, KIND, HUNT_FACT);
                }
            }
        }
    }
}

/// What its pose reads of a frame: its walk, its age, whether it swims, its jaws, its sit and its head's turn.
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    walk: f32,
    speed: f32,
    age: f32,
    swimming: bool,
    jaws: f32,
    sit: f32,
    head_yaw: f32,
    pitch: f32,
}

/// Its jaws, open wide (degrees); its legs folded back along its flanks while it swims (degrees); sitting, its legs
/// splayed out flat (degrees) and its belly down (texels).
const JAWS_OPEN: f32 = 38.0;
const SWIM_LEGS: f32 = 65.0;
const SIT_LEGS: f32 = 45.0;
const SIT_DROP: f32 = 1.5;
/// Its jaws opening and closing, and its sitting down and getting up, eased (the library's `Ease`).
static JAWS: creature::model::Ease = creature::model::Ease::new(4.0);
static SIT: creature::model::Ease = creature::model::Ease::new(10.0);

/// How it holds itself this frame (SPECS §2): on land, a low sprawling walk, the legs stepping in diagonal pairs, the
/// body swaying and the tail following in a slow wave; in the water, its legs folded back along its flanks and its tail
/// driving it in a broad S; its jaws open while it hisses or closes in; sitting, flat on its belly, its legs splayed.
fn pose(name: &str, frame: &Frame) -> [f32; 3] {
    let moving = frame.speed.min(1.0) * (1.0 - frame.sit);
    let step = (frame.walk * 0.6).cos() * 25.0 * moving;
    let wave_speed = if frame.swimming { 0.25 } else { 0.08 };
    let wave_size = if frame.swimming { 14.0 } else { 4.0 + 6.0 * moving };
    let wave = |phase: f32| (frame.age * wave_speed - phase).sin() * wave_size;
    let legs = |swing: f32, side: f32| {
        if frame.swimming {
            [SWIM_LEGS, 0.0, 0.0]
        } else {
            [swing, 0.0, side * SIT_LEGS * frame.sit]
        }
    };
    match name {
        "front_left" => legs(step, 1.0),
        "hind_right" => legs(step, -1.0),
        "front_right" => legs(-step, -1.0),
        "hind_left" => legs(-step, 1.0),
        "body" => [0.0, wave(0.0) * 0.2, 0.0],
        "tail_1" => [0.0, wave(0.6), 0.0],
        "tail_2" => [0.0, wave(1.2), 0.0],
        "tail_3" => [0.0, wave(1.8), 0.0],
        "tail_4" => [0.0, wave(2.4), 0.0],
        "jaw" => [JAWS_OPEN * frame.jaws, 0.0, 0.0],
        "head" => [
            frame.pitch.clamp(-20.0, 20.0) - 8.0 * frame.jaws,
            -frame.head_yaw.clamp(-30.0, 30.0),
            0.0,
        ],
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

/// Whether each crocodile is in the water, from its server tick, for the drawing (single player).
static SWIMMING: EntityMap<bool> = EntityMap::new();

/// Its own model, posed by `pose` every frame, at one and an eighth of its size (a young one smaller).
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
            swimming: !in_screen && SWIMMING.get_or_default(id),
            jaws: if in_screen {
                0.0
            } else {
                JAWS.at(id, entity.age, life::jaws_open(id))
            },
            sit: if in_screen { 0.0 } else { SIT.sit(id, entity.age) },
            head_yaw: mob.map_or(0.0, |m| m.y_rot),
            pitch: mob.map_or(0.0, |m| m.x_rot),
        };
        draw.push();
        creature::model::living_pose(draw, entity);
        unscale(draw, mob);
        let young = if in_screen { 1.0 } else { age_size(id) };
        draw.scale([DRAWN * young; 3]);
        draw.translate([0.0, -SIT_DROP / 16.0 * frame.sit, 0.0]);
        let pose = |part: &str| pose(part, &frame);
        creature::model::draw_shown(
            draw,
            &model::CROCODILE,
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
struct Crocodile;

#[mod_api::sunrise_mod]
impl Hooks for Crocodile {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        creature::mob::ours(KIND, SIZE);
        creature::mob::scale_client_box_to(KIND, CLIENT_HEIGHT);
        // Its attribute row (a type only its content file declares has none: its `minecraft:scale`, its client box,
        // couldn't be set), with the values its content file sets.
        let _ = r.declare_entity_attributes(
            "crocodile",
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
        creature::meat::register_reptile();
        creature::incubator::register(&INCUBATED);
        creature::bestiary::register_item(&EGG_PAGE);
        creature::whistle::answers(KIND, &creature::whistle::Whistle::DEFAULT);
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(KIND.into(), Arc::new(Draw));
    }

    /// Joining: its client box as tall as it is, and a block in its stride (a bank climbed without a jump).
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind == KIND {
            client_box(host, event.entity);
            if let Some(living) = host.entity(event.entity).and_then(|e| host.living(e)) {
                living.set_attribute_base(host, "minecraft:step_height", STEP);
            }
        }
        Flow::Continue
    }

    /// Right-click (SPECS §3): its friend's raw meat or fish feeds it (the library's `growth::feed`), else its friend's
    /// right-click tells it to sit or follow (the library's); never the trading screen its template would open.
    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        if event.kind != KIND {
            return None;
        }
        let host = match host {
            HostSide::Server(server) => {
                if creature::growth::feed(server, event, &BREEDING, LOVE_FOOD) {
                    return Some(InteractionResult::Success);
                }
                HostSide::Server(server)
            }
            client => client,
        };
        creature::friend::right_click(host, event, KIND, 0.6)
    }

    fn entity_tick_post(&self, host: HostSide, event: &mut EntityTickPostEvent<'_>) {
        creature::mob::each_ticked(host, event, |host, event| {
            if event.kind == KIND {
                tick(host, event.dimension, event.entity);
                if let Some(e) = host.entity(event.entity) {
                    let swimming = e.is_in_water(&*host).unwrap_or(false);
                    SWIMMING.set(event.entity, swimming);
                }
            }
        });
    }

    /// A wild one may drop an egg as it dies (the library's `growth::wild_egg`).
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if event.kind == KIND {
            creature::growth::wild_egg(host, event.entity, &BREEDING);
        }
        Flow::Continue
    }

    /// A young one drops nothing (SPECS §4).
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
    fn swimming_its_legs_fold_back_and_its_tail_drives_it() {
        let swimming = Frame {
            swimming: true,
            age: 3.0,
            ..Frame::default()
        };
        assert_eq!(pose("front_left", &swimming), [SWIM_LEGS, 0.0, 0.0]);
        let on_land = Frame {
            age: 3.0,
            ..Frame::default()
        };
        assert!(pose("tail_4", &swimming)[1].abs() >= pose("tail_4", &on_land)[1].abs());
    }

    #[test]
    fn its_jaws_open_and_sitting_its_legs_splay() {
        let open = Frame {
            jaws: 1.0,
            ..Frame::default()
        };
        assert_eq!(pose("jaw", &open)[0], JAWS_OPEN);
        let sat = Frame {
            sit: 1.0,
            ..Frame::default()
        };
        assert_eq!(pose("front_left", &sat)[2], SIT_LEGS);
        assert_eq!(pose("front_right", &sat)[2], -SIT_LEGS);
    }

    #[test]
    fn a_young_one_is_half_its_size() {
        assert!((age_size(8_300_001) - 1.0).abs() < 1e-6, "an unknown one is grown");
    }
}
