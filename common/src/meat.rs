//! The series' shared meats (SPECS §3.22): one raw and one cooked meat for every bird (`creature:raw_bird`,
//! `creature:cooked_bird`) and for every reptile (`creature:raw_reptile`, `creature:cooked_reptile`), rather than one of
//! each per creature. Like the glass jar, each is active only when a mod of its creatures is installed: such a mod
//! registers itself (`register` for a bird, `register_reptile` for a reptile); without one, the creative tab leaves the
//! meats out (`used`, `reptile_used`), their cooking recipes (conditional on those mods) aren't there, and the guide has
//! no page for them.
use std::sync::atomic::{AtomicBool, Ordering};

use crate::items::{ItemPage, Use};

pub const RAW: &str = "creature:raw_bird";
pub const COOKED: &str = "creature:cooked_bird";
pub const RAW_REPTILE: &str = "creature:raw_reptile";
pub const COOKED_REPTILE: &str = "creature:cooked_reptile";

/// The creatures that drop each (the guide's "Dropped by": those of mods not installed are left out).
const BIRDS: &[&str] = &[
    "auk:auk",
    "blackbirds:blackbird",
    "seagulls:seagull",
    "toucan:toucan",
    "vulture:vulture",
];
const REPTILES: &[&str] = &["gecko:gecko", "crocodile:crocodile"];

/// A shared meat: its two items' pages, and whether a mod of its creatures registered.
struct Meat {
    raw: ItemPage,
    cooked: ItemPage,
    used: AtomicBool,
}

impl Meat {
    fn register(&'static self) {
        if !self.used.swap(true, Ordering::AcqRel) {
            crate::bestiary::register_item(&self.raw);
            crate::bestiary::register_item(&self.cooked);
        }
    }
}

static BIRD: Meat = Meat {
    raw: ItemPage {
        item: RAW,
        dropped_by: BIRDS,
        given_by: &[],
        uses: &[Use {
            icon: "minecraft:chicken",
            key: "bestiary.creature.item.raw_bird.use",
        }],
    },
    cooked: ItemPage {
        item: COOKED,
        dropped_by: &[],
        given_by: &[Use {
            icon: "minecraft:flint_and_steel",
            key: "bestiary.creature.item.cooked_bird.burnt",
        }],
        uses: &[Use {
            icon: "minecraft:cooked_chicken",
            key: "bestiary.creature.item.cooked_bird.use",
        }],
    },
    used: AtomicBool::new(false),
};

static REPTILE: Meat = Meat {
    raw: ItemPage {
        item: RAW_REPTILE,
        dropped_by: REPTILES,
        given_by: &[],
        uses: &[Use {
            icon: "minecraft:chicken",
            key: "bestiary.creature.item.raw_reptile.use",
        }],
    },
    cooked: ItemPage {
        item: COOKED_REPTILE,
        dropped_by: &[],
        given_by: &[Use {
            icon: "minecraft:flint_and_steel",
            key: "bestiary.creature.item.cooked_reptile.burnt",
        }],
        uses: &[Use {
            icon: "minecraft:cooked_chicken",
            key: "bestiary.creature.item.cooked_reptile.use",
        }],
    },
    used: AtomicBool::new(false),
};

/// From a bird's mod's `register`: it drops the birds' meat; its pages join the guide once.
pub fn register() {
    BIRD.register();
}

/// From a reptile's mod's `register` (the Gecko, the Crocodile): it drops the reptiles' meat.
pub fn register_reptile() {
    REPTILE.register();
}

/// Whether a bird's mod is installed: the creative tab shows the birds' meats only then.
pub fn used() -> bool {
    BIRD.used.load(Ordering::Acquire)
}

/// Whether a reptile's mod is installed: the creative tab shows the reptiles' meats only then.
pub fn reptile_used() -> bool {
    REPTILE.used.load(Ordering::Acquire)
}
