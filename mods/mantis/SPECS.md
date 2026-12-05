# Praying Mantis: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): the praying mantis, its raptorial
arms folded as in prayer, swaying on its thin legs in the grass, then snapping up the insects that come within reach;
and its jungle cousin, the **orchid mantis**, white and pink, its legs widened into petals so that it passes for a
flower. Harmless to players; caught in the glass jar, it guards a garden, and it can be befriended.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Planned: its models and textures are made, its design below; no code yet.

- **The green mantis** (`sources/models/mantis.bbmodel`, after the author's concept art;
  [front](../../docs/models/mantis-mantis-front.png) and [back](../../docs/models/mantis-mantis-back.png) previews),
  facing `+z`: a triangular head (`head`) with big pale eyes and two antennae in two lengths each
  (`antenna_*`, `antenna_*_tip`); a long raised prothorax (`prothorax`); two raptorial arms folded in prayer (`arm_*`:
  the coxa, `femur_*` spined beneath, `tibia_*` spined, hooked); a short thorax (`body`) carrying four walking legs
  (`leg_mid_*`, `leg_hind_*`, each with its `shin_*` and `foot_*`); a long segmented abdomen (`abdomen`) under two
  layers of wings (`wing_*`). Its 64 × 64 texture: lime green, a pale banded belly, brown feet and antennae.
- **The orchid mantis** (`sources/models/orchid_mantis.bbmodel`; [front](../../docs/models/mantis-orchid_mantis-front.png)
  and [back](../../docs/models/mantis-orchid_mantis-back.png) previews), facing `+z`, the same parts: a white head with
  a crest and pink eyes, pink antennae in five curving segments; its arms' femurs broad serrated blades; its walking
  legs' femurs widened into petals (`lobe_*`, their thin edges clear); a wide petal-shaped abdomen rising to its tip,
  white to deep pink, under short pink-rimmed wings. Lime joints. Its own 64 × 64 texture, its fringes cut out.

## 1. Technical context

- **Mod id**: `mantis` ✅. Entities `mantis:mantis` and `mantis:orchid_mantis` ✅ (two kinds, two models), their spawn
  eggs ✅. No items of their own ✅ (the library's glass jar holds them). Ids are permanent once a test world uses them.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)). No other mod is required:
  the insects it eats are other mods' (Butterflies, Fireflies, Ladybugs, Phasmids), hunted only when installed (the
  library's `prey::add_hunter`).
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Models**: Blockbench free-format cube models, facing `+z`, converted with `cargo creature model mantis` (into
  `src/model.rs`) and `cargo creature model mantis orchid_mantis` (into `src/model_orchid_mantis.rs`).
- **From the library**: model drawing (§3.1), sounds (§3.2), monsters sparing our creatures (§3.4), mob helpers
  (despawning far), small ground creatures' walk (`creature::crawl`, §3.6), hunters and prey (§3.7: as a hunter of the
  series' insects, `prey::add_hunter`; vanilla's small animals, `creature::hunt`), the glass jar and territories (§4.1,
  §4.2), friends and the whistle (§6.2, §3.19) and the bestiary (§7).
- It copies the wandering trader (goals only, as the series' creatures).

## 2. The mantis ✅

- **Two kinds** ✅, the same behaviour:
  - **Green mantis** (`mantis:mantis`): common ❓ in `minecraft:plains`, `minecraft:sunflower_plains`,
    `minecraft:meadow`, `minecraft:forest`, `minecraft:flower_forest`, `minecraft:savanna` ❓, alone, on grass.
  - **Orchid mantis** (`mantis:orchid_mantis`): rare ❓ in `minecraft:jungle`, `minecraft:sparse_jungle`,
    `minecraft:bamboo_jungle` ❓ and `minecraft:flower_forest` ❓, alone, on grass beside flowers when there are some.
- **Size** ✅ small: about **half a block tall** ❓ (drawn at a fifth ❓ of its model), its box `0.4 × 0.5` ❓; the
  crosshair picking it by its outline (its arms and abdomen reach out of its box).
- **Health** ❓: 6 HP (3 hearts). A wild one despawns far from players (`creature::mob::despawn_far`).
- **Harmless** ✅: it never hurts a player nor any creature but its prey; hit, it backs away, arms raised, and stays
  out of reach ❓.
- **Movement and poses** ❓ (the concept's four poses):
  - **Idle / swaying**: still most of the time, rocking gently from side to side as a leaf in the wind; the orchid
    mantis sways more slowly (**flower mimic**: it stays still among flowers).
  - **Walking / crawling**: now and then it walks a few blocks, slowly, its legs in alternate threes, pausing.
  - **Grooming the antennae**: now and then, still, it draws an antenna down to its mouth with an arm.
  - **Strike / snap attack**: §2, hunting.
- **Hunting** ✅: it hunts small insects: the series' **butterflies, moths, fireflies, ladybugs and phasmids** (when
  their mods are installed, `prey::add_hunter`, wild ones only ❓: never a settled garden's, as the blackbird spares
  worms) and vanilla's **bees and silverfish** ❓ (`creature::hunt`). Its prey within 6 blocks ❓: it turns to it, its
  head following it; when it comes within 1.5 blocks ❓ it **strikes**: its arms shoot out and snap shut on it in a
  blink, and it eats it (the prey is gone, as the library's hunters eat theirs). Then it is fed 2 to 4 minutes ❓. It
  doesn't chase far: it creeps nearer, at most 4 blocks ❓, and waits. The players near learn it strikes.
- **Sounds** ❓: hardly any: a dry rustle of its wings, a click as it strikes, the game's for now (CC0 recordings
  later, `sources/sounds.toml`).

## 3. The glass jar and friends ✅

- **The glass jar** ✅ (the library's, common/SPECS.md §4.1): an empty jar catches a mantis of either kind (its kind
  and name kept), the jar's icon showing it. The jar's recipe gains `mod_loaded` mantis.
- **Released, it settles** ✅ (common/SPECS.md §4.2): released in a garden, it stays there and never despawns ❓; the
  rule ❓: **Garden** (the worms': farmland, at least 10 blocks), or **Flower patch** (the butterflies'), the flowers
  within 8 blocks of where it was released; the orchid mantis on a flower patch, the green one on either ❓. There it
  hunts the insects that come (wild ones) and spares the settled ones of the same garden ❓.
- **Befriending** ✅: right-clicked by a player holding a **spider eye** ❓ (the gecko's food) or a **glass jar holding
  an insect** ❓ (the jar emptied: it eats the insect), a mantis eats it from their hand and becomes their friend one
  time in 3 ❓ (hearts, or smoke; "Befriend" learnt). A friend follows them on foot (slowly; past 24 blocks it comes to
  them at once), stays where told, its arms folded (its sit), answers the whistle, keeps its name with a name tag and
  never despawns. A friend still hunts insects near it.

## 4. Drops ✅

Nothing.

## 5. Bestiary

Uses `creature::bestiary` (common/SPECS.md §7), a page for each kind, the orchid mantis rare ❓:

- **Facts** ❓: `strike` (seen it strike an insect), `befriend`, and for the orchid mantis `mimic` (seen it among
  flowers, still: within 3 blocks of it on a flower patch without its moving for 10 seconds ❓).

## Open questions

- **Its prey**: the series' insects only, or vanilla's bees and silverfish too; wild ones only, or a garden's as well?
- **Its garden**: farmland, a flower patch, or both? Does a settled mantis protect crops (the library's garden, as the
  ladybugs eat aphids)?
- **Befriending**: a spider eye, a jarred insect, or both?
- **Breeding**: an ootheca (an egg case) hatching into nymphs, later?
- **Size, health and ranges**: to balance in game.
- **Sounds**: pick CC0 recordings from freesound.org into `sources/sounds.toml`.
