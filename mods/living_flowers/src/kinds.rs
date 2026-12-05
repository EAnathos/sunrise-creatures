//! The living flowers' kinds (SPECS §2.1): each its model and texture, its vanilla flower, its size, its attack. A kind is
//! the creature's look (the library's `colours`: each kind a pattern of its own, its swatch in the guide), rolled by its
//! biome (`VARIETIES`) and saved on it.
use creature::colours::{Colour, Pattern, Scheme, Variety};
use creature::model::Part;

use crate::{
    model_allium, model_azure_bluet, model_blue_orchid, model_cornflower, model_dandelion, model_eyeblossom,
    model_lilac, model_lily_of_the_valley, model_oxeye_daisy, model_peony, model_pitcher_plant, model_poppy,
    model_rose_bush, model_sunflower, model_torchflower, model_tulip, model_wither_rose,
};

/// How a kind attacks (SPECS §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Attack {
    /// It bites (or nips) whoever it reaches.
    Bite,
    /// It blows a puff of seeds from afar (the dandelions).
    Seeds,
    /// It lashes with its stem, pushing hard (the cornflower).
    Lash,
    /// It spits a jet of swamp water, pushing and putting out fire (the blue orchid).
    Spit,
    /// It lobs a ball of florets that bursts where it lands (the allium).
    Lob,
    /// It rings its bells: a scent around it that poisons (the lily of the valley).
    Scent,
    /// It snaps its pitcher shut and pulls its prey close (the pitcher plant).
    Pull,
    /// By day it flashes a glare from afar; at night it bites (the sunflower).
    Glare,
    /// It shakes its blossom: a perfume cloud around it (the lilac).
    Perfume,
    /// It slams its heavy bloom, pushing hard (the peony).
    Slam,
}

impl Attack {
    /// How near it strikes from, and how far it keeps (blocks): a ranged kind backs off from one closer than that. Both between their middles: a bite reaches about as far as touching.
    pub(crate) fn reach(self, daylight: bool) -> (f64, f64) {
        match self {
            Attack::Seeds => (8.0, 3.0),
            Attack::Lash => (2.2, 0.0),
            Attack::Spit => (5.0, 2.0),
            Attack::Lob => (9.0, 4.0),
            Attack::Scent => (1.6, 0.0),
            Attack::Pull => (2.0, 0.0),
            Attack::Glare if daylight => (8.0, 3.0),
            Attack::Perfume => (2.5, 0.0),
            Attack::Slam => (1.2, 0.0),
            Attack::Glare | Attack::Bite => (0.9, 0.0),
        }
    }
}

/// How a model's petals close over its face while it hides (SPECS §2): most radiate flat from the face and fold
/// forward, by `closed` degrees (wide ones well over it, narrow ones less, or they would stick out as spikes); a
/// tulip's stand round its face as a cup (`cup`), its side petals leaning in and its back one over the face.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Petals {
    pub closed: f32,
    pub cup: bool,
}

impl Petals {
    pub(crate) const WIDE: Petals = Petals {
        closed: 75.0,
        cup: false,
    };
    pub(crate) const FLAT: Petals = Petals {
        closed: 45.0,
        cup: false,
    };
    pub(crate) const NARROW: Petals = Petals {
        closed: 25.0,
        cup: false,
    };
    pub(crate) const CUP: Petals = Petals {
        closed: 15.0,
        cup: true,
    };
}

/// A living flower's kind (SPECS §2.1): its model and texture, the vanilla flower it is (its drop, the one that
/// befriends it), the model of its potted item (`pot`), whether it is a tall one, how its petals close, and its attack: how, its damage, the
/// ticks between two, the effect it gives (an effect's id and its ticks). Its saved id and its swatch in the guide are
/// its pattern's (`PATTERNS`).
pub(crate) struct Kind {
    pub model: &'static Part,
    pub texture: &'static str,
    pub flower: &'static str,
    pub potted: &'static str,
    pub tall: bool,
    pub petals: Petals,
    pub attack: Attack,
    pub damage: f32,
    pub every: i32,
    pub effect: Option<(&'static str, i32)>,
}

macro_rules! kinds {
    ($($id:literal $model:path, $texture:literal, $flower:literal, $swatch:literal, tall: $tall:literal,
        petals: $petals:ident, $attack:ident $damage:literal every $every:literal
        $(, $effect:literal for $ticks:literal)?;)*) => {
        /// Every kind, by its index in the scheme (`PATTERNS`, the same order).
        pub(crate) static KINDS: [Kind; 21] = [$(Kind {
            model: &$model,
            texture: concat!("living_flowers:entity/living_flower/", $texture),
            flower: $flower,
            potted: concat!("living_flowers:potted_", $id),
            tall: $tall,
            petals: Petals::$petals,
            attack: Attack::$attack,
            damage: $damage,
            every: $every,
            effect: kinds!(@effect $($effect, $ticks)?),
        }),*];
        pub(crate) static PATTERNS: [Pattern; 21] = [$(Pattern {
            id: $id,
            texture: Some(concat!("living_flowers:entity/living_flower/", $texture)),
            swatch: Some($swatch),
        }),*];
    };
    (@effect) => { None };
    (@effect $effect:literal, $ticks:literal) => { Some(($effect, $ticks)) };
}

kinds! {
    "poppy" model_poppy::POPPY, "poppy", "minecraft:poppy", 0xC8281E, tall: false, petals: WIDE, Bite 3.0 every 20;
    "dandelion" model_dandelion::DANDELION, "dandelion", "minecraft:dandelion", 0xF2D02B, tall: false, petals: WIDE,
        Seeds 2.0 every 60, "minecraft:slowness" for 40;
    "golden_dandelion" model_dandelion::DANDELION, "golden_dandelion", "minecraft:golden_dandelion", 0xE8B020,
        tall: false, petals: WIDE, Seeds 3.0 every 60, "minecraft:slowness" for 40;
    "cornflower" model_cornflower::CORNFLOWER, "cornflower", "minecraft:cornflower", 0x4060D0, tall: false, petals: NARROW,
        Lash 3.0 every 30;
    "blue_orchid" model_blue_orchid::BLUE_ORCHID, "blue_orchid", "minecraft:blue_orchid", 0x2AA8D8, tall: false, petals: FLAT,
        Spit 2.0 every 40;
    "allium" model_allium::ALLIUM, "allium", "minecraft:allium", 0xB060D8, tall: false, petals: FLAT, Lob 3.0 every 50;
    "azure_bluet" model_azure_bluet::AZURE_BLUET, "azure_bluet", "minecraft:azure_bluet", 0xD8E0F0, tall: false, petals: FLAT,
        Bite 2.0 every 15, "minecraft:blindness" for 40;
    "red_tulip" model_tulip::TULIP, "tulip_red", "minecraft:red_tulip", 0xD03020, tall: false, petals: CUP, Bite 3.0 every 20,
        "minecraft:weakness" for 80;
    "orange_tulip" model_tulip::TULIP, "tulip_orange", "minecraft:orange_tulip", 0xF08020, tall: false, petals: CUP,
        Bite 3.0 every 20, "minecraft:weakness" for 80;
    "white_tulip" model_tulip::TULIP, "tulip_white", "minecraft:white_tulip", 0xF0F0F0, tall: false, petals: CUP,
        Bite 3.0 every 20, "minecraft:weakness" for 80;
    "pink_tulip" model_tulip::TULIP, "tulip_pink", "minecraft:pink_tulip", 0xF0A0C0, tall: false, petals: CUP, Bite 3.0 every 20,
        "minecraft:weakness" for 80;
    "oxeye_daisy" model_oxeye_daisy::OXEYE_DAISY, "oxeye_daisy", "minecraft:oxeye_daisy", 0xF0F0E0, tall: false, petals: NARROW,
        Bite 2.0 every 20;
    "lily_of_the_valley" model_lily_of_the_valley::LILY_OF_THE_VALLEY, "lily_of_the_valley",
        "minecraft:lily_of_the_valley", 0xF8F8F8, tall: false, petals: NARROW, Scent 0.0 every 30, "minecraft:poison" for 60;
    "wither_rose" model_wither_rose::WITHER_ROSE, "wither_rose", "minecraft:wither_rose", 0x302820, tall: false, petals: WIDE,
        Bite 3.0 every 20, "minecraft:wither" for 60;
    "torchflower" model_torchflower::TORCHFLOWER, "torchflower", "minecraft:torchflower", 0xF08030, tall: false, petals: NARROW,
        Bite 3.0 every 20;
    "pitcher_plant" model_pitcher_plant::PITCHER_PLANT, "pitcher_plant", "minecraft:pitcher_plant", 0x60A0C0,
        tall: true, petals: FLAT, Pull 4.0 every 30;
    "eyeblossom" model_eyeblossom::EYEBLOSSOM, "eyeblossom", "minecraft:open_eyeblossom", 0xF08A30, tall: false, petals: FLAT,
        Bite 3.0 every 20, "minecraft:nausea" for 80;
    "sunflower" model_sunflower::SUNFLOWER, "sunflower", "minecraft:sunflower", 0xF8D030, tall: true, petals: FLAT,
        Glare 3.0 every 60, "minecraft:blindness" for 40;
    "lilac" model_lilac::LILAC, "lilac", "minecraft:lilac", 0xC8A0D8, tall: true, petals: FLAT, Perfume 2.0 every 80,
        "minecraft:nausea" for 80;
    "peony" model_peony::PEONY, "peony", "minecraft:peony", 0xF0B0D0, tall: true, petals: WIDE, Slam 4.0 every 30;
    "rose_bush" model_rose_bush::ROSE_BUSH, "rose_bush", "minecraft:rose_bush", 0xC02028, tall: true, petals: FLAT,
        Bite 4.0 every 25;
}

/// The kinds a rule singles out, by their index.
pub(crate) const GOLDEN_DANDELION: usize = 2;
pub(crate) const CORNFLOWER: usize = 3;
pub(crate) const ALLIUM: usize = 5;
pub(crate) const AZURE_BLUET: usize = 6;
pub(crate) const OXEYE_DAISY: usize = 11;
pub(crate) const TORCHFLOWER: usize = 14;
pub(crate) const EYEBLOSSOM: usize = 16;
pub(crate) const LILAC: usize = 18;
pub(crate) const PEONY: usize = 19;
pub(crate) const ROSE_BUSH: usize = 20;

/// How large kind `index` is drawn in the guide's view against its model: the tallest ones smaller, to fit it (in the
/// world and in a pot, at their full size).
pub(crate) fn drawn(index: usize) -> f32 {
    match index {
        LILAC => 0.68,
        PEONY => 0.75,
        ROSE_BUSH => 0.8,
        CORNFLOWER | ALLIUM => 0.9,
        _ => 1.0,
    }
}

/// Kind `index`, a poppy for one out of range (an old save's).
pub(crate) fn kind(index: usize) -> &'static Kind {
    KINDS.get(index).unwrap_or(&KINDS[0])
}

/// The index of the kind saved as `id` (`poppy`), if there is one.
pub(crate) fn index_of(id: &str) -> Option<usize> {
    PATTERNS.iter().position(|p| p.id == id)
}

/// Living flower `id`'s kind's index (rolled at its first tick: a poppy until then).
pub(crate) fn index(id: u32) -> usize {
    creature::colours::look(id)
        .map_or(0, |l| l.pattern)
        .min(KINDS.len() - 1)
}

/// Living flower `id`'s kind.
pub(crate) fn of(id: u32) -> &'static Kind {
    kind(index(id))
}

static PLAIN: [Colour; 1] = [Colour {
    id: "plain",
    rgb: 0xFFFFFF,
}];

/// Where each kind grows (SPECS §2.1): a variety per biome, its kinds weighted (a tall one rarer, the golden dandelion
/// 1 in 50 dandelions). The torchflower and the pitcher plant are never wild.
pub(crate) static VARIETIES: [Variety; 9] = [
    Variety {
        biomes: &["minecraft:plains"],
        base: &[(0, 1)],
        patterns: &[
            (0, 50),
            (1, 49),
            (2, 1),
            (3, 50),
            (6, 50),
            (7, 12),
            (8, 12),
            (9, 12),
            (10, 12),
            (11, 50),
        ],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:sunflower_plains"],
        base: &[(0, 1)],
        patterns: &[(0, 50), (6, 50), (17, 40)],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:meadow"],
        base: &[(0, 1)],
        patterns: &[(0, 50), (1, 49), (2, 1), (3, 50), (6, 50), (11, 50)],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:flower_forest"],
        base: &[(0, 1)],
        patterns: &[
            (0, 40),
            (3, 40),
            (5, 40),
            (6, 40),
            (7, 10),
            (8, 10),
            (9, 10),
            (10, 10),
            (11, 40),
            (12, 40),
            (18, 15),
            (19, 15),
            (20, 15),
        ],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:forest"],
        base: &[(0, 1)],
        patterns: &[(1, 49), (2, 1), (18, 20), (19, 20), (20, 20)],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:swamp"],
        base: &[(0, 1)],
        patterns: &[(4, 1)],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:soul_sand_valley"],
        base: &[(0, 1)],
        patterns: &[(13, 1)],
        pattern_colours: &[(0, 1)],
    },
    Variety {
        biomes: &["minecraft:pale_garden"],
        base: &[(0, 1)],
        patterns: &[(16, 1)],
        pattern_colours: &[(0, 1)],
    },
    // Anywhere else (a spawn egg's): a poppy.
    Variety {
        biomes: &[],
        base: &[(0, 1)],
        patterns: &[(0, 1)],
        pattern_colours: &[(0, 1)],
    },
];
pub(crate) static SCHEME: Scheme = Scheme {
    colours: &PLAIN,
    patterns: &PATTERNS,
    base_texture: KINDS[0].texture,
    varieties: &VARIETIES,
};

/// A look of kind `index`, as the library saves one (`colours::restore`): its pattern by id, plain.
pub(crate) fn look(index: usize) -> mod_api::Compound {
    let text = |s: &str| mod_api::Tag::String(s.into());
    [
        ("Base".into(), text("plain")),
        ("Pattern".into(), text(PATTERNS[index.min(KINDS.len() - 1)].id)),
        ("PatternColour".into(), text("plain")),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_kinds_and_their_patterns_agree() {
        for (k, p) in KINDS.iter().zip(PATTERNS.iter()) {
            assert_eq!(Some(k.texture), p.texture);
            assert!(k.potted.ends_with(p.id));
        }
        let tall: Vec<&str> = KINDS
            .iter()
            .zip(PATTERNS.iter())
            .filter(|(k, _)| k.tall)
            .map(|(_, p)| p.id)
            .collect();
        assert_eq!(tall, ["pitcher_plant", "sunflower", "lilac", "peony", "rose_bush"]);
        assert_eq!(PATTERNS[GOLDEN_DANDELION].id, "golden_dandelion");
        assert_eq!(PATTERNS[OXEYE_DAISY].id, "oxeye_daisy");
        assert_eq!(PATTERNS[TORCHFLOWER].id, "torchflower");
        assert_eq!(PATTERNS[EYEBLOSSOM].id, "eyeblossom");
        assert_eq!(PATTERNS[ROSE_BUSH].id, "rose_bush");
    }

    #[test]
    fn every_variety_names_kinds_that_exist_and_none_wild_for_the_sniffers_flowers() {
        for v in &VARIETIES {
            for (i, _) in v.patterns {
                assert!(*i < KINDS.len());
                assert!(
                    !matches!(PATTERNS[*i].id, "torchflower" | "pitcher_plant"),
                    "never wild"
                );
            }
        }
    }

    #[test]
    fn a_ranged_kind_keeps_its_distance_and_the_sunflower_glares_by_day_only() {
        assert_eq!(Attack::Seeds.reach(true), (8.0, 3.0));
        assert_eq!(Attack::Glare.reach(true).0, 8.0);
        assert_eq!(Attack::Glare.reach(false), Attack::Bite.reach(false));
        assert_eq!(kind(99).flower, "minecraft:poppy");
        assert_eq!(index_of("rose_bush"), Some(ROSE_BUSH));
    }
}
