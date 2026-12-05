# Crocodile: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): a heavy, armored semi-aquatic
crocodile of swamps, riverbanks and warm jungles. It floats low in the water with only its eyes, nostrils and dorsal
scutes breaking the surface, ambushes prey with a snapping bite, and lays eggs that can hatch in the incubator.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

In progress: coded (`ported = true`), not yet tried in game.

- **The model** (`sources/models/crocodile.bbmodel`; [front](../../docs/models/crocodile-crocodile-front.png) and
  [back](../../docs/models/crocodile-crocodile-back.png) previews), facing `+z`: a low, broad crocodile with a mottled
  olive back, twin rows of dorsal scutes, a pale belly and jaw, golden slit-pupilled eyes, a jaw that opens
  (`jaw`), four sprawled legs with clawed feet and a four-part tail (`tail_1` to `tail_4`). Its 64 × 64 texture.
- **Coded**: the entity (`crocodile:crocodile`, its spawn egg), drawn at 1.125 of its model (4 blocks long), a young
  one at half that, growing; its box 2.1 × 1.05, its client box as tall and the crosshair picking it by its outline
  (its snout and tail out of its box); 26 health, 4 armour, a block stepped up without a jump. Spawning (weight 3, 1 or
  2) in swamps, mangrove swamps, rivers, jungles and sparse jungles; a wild one despawns far from players. In the water
  it floats low (the library's `floating`), paddling, its legs folded back and its tail driving it in a broad S; on
  land it basks, now and then crawling a few blocks, its legs stepping in diagonal pairs. Its warning (§2), its
  hunting (§2), fighting back (the library's `anger`), its bite (5, its jaws opening as it closes in), its breeding,
  egg and chicks (§4), following, sitting (flat on its belly, its legs splayed: common/SPECS.md §3.19) and the
  whistle (§3), its drops (§5) and its page (§6).
- **Sounds**: the game's for now (a cat's hiss, low; a fox's bite; a turtle's hurt, death and steps), until CC0
  recordings are picked (`sources/sounds.toml`).
- **Not yet made**: a hatchling model (a young one is the adult's at half size).

## 1. Technical context

- **Mod id**: `crocodile` ✅. Entity `crocodile:crocodile` ✅, spawn egg `crocodile:crocodile_spawn_egg` ✅.
  Items: `crocodile:crocodile_egg` ✅; its meat is the library's reptile meat (`creature:raw_reptile`,
  `creature:cooked_reptile`, shared with the Gecko, common/SPECS.md §3.22) ✅; its hide vanilla leather ✅. Ids are
  permanent once a test world uses them.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)). No other mod is required.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: Blockbench free-format cube model (`sources/models/crocodile.bbmodel`), facing `+z`, converted with
  `cargo creature model crocodile` into `src/model.rs`.
- **From the library**: model drawing (§3.1), sounds (§3.2), monsters sparing our creatures (§3.4), mob helpers
  (`creature::mob`), anger / fighting back (§3.12, `creature::anger`), hunters and prey (§3.7, `creature::prey`),
  food on the ground and friends (§3.15, §6.2), the whistle (§3.19), growth and egg laying (§6.3), the incubator
  (§3.21), and the bestiary (§7).

## 2. The crocodile ❓

- **Appearance** ✅: an armored swampy crocodile with mottled olive-green scales, twin rows of dorsal osteoderms,
  raised golden-amber eyes, prominent ivory teeth visible along the snout even when closed, sandy-cream jaw undersides
  and belly, and a segmented, laterally flattened swimming tail.
- **Size** ❓: drawn at **1.125** of the model (half again its first size, the author's): roughly **4 blocks long**,
  **1.65 blocks wide** across the splayed feet, and **1 block tall** to the brow ridges. **Hitbox** ✅: `2.1 × 1.05` (width × height), with a client
  pick/hit outline matching the snout and tail (`creature::pick`).
- **Health and armor** ❓: **26 HP** (13 hearts) and **4 armor points** (tough scaly hide).
- **Spawning** ❓: uncommon, alone or in pairs, in `minecraft:swamp`, `minecraft:mangrove_swamp`, `minecraft:river`,
  and `minecraft:jungle` / `minecraft:sparse_jungle` along water edges or in shallow water. Wild ones despawn far from
  players (`creature::mob::despawn_far`).
- **Movement and poses** ❓ (guided by the four key poses on the concept sheet):
  - **Idling / Floating in water**: floats low at the surface (`aquatic::water_over`), eyes, nostrils and dorsal scutes
    above water, tail swaying gently.
  - **Swimming**: faster in water than on land, propelling itself with a broad S-wave tail undulation (`tail_1` to
    `tail_4`) and legs angled back along its flanks.
  - **Walking on land**: deliberate, low-slung sprawling gait on riverbanks; pauses to bask on sunlit mud, sand or
    grass.
  - **In and out of the water** ✅: after 1 to 3 minutes in the water a wild one (or a friend's told to wander)
    paddles to the nearest bank within 16 blocks and climbs out to bask; basking, now and then it crawls back into
    water within 12 blocks (the library's `floating`, [common/SPECS.md](../../common/SPECS.md) §3.10).
  - **Jaws Open / Snap Attack**: opens its lower jaw wide before snapping shut on a bite, lunging forward briefly.
- **Behaviour** ❓:
  - Semi-aquatic ambush predator: hunts fish, frogs, chickens, pigs and sheep (and optional small creatures from other
    mods ❓) when hungry or near the water's edge.
  - Territorial ✅: a wild one hisses with its jaws open at a player who comes within 3 blocks (on land or in the
    water; not in creative), and bites one still within 3 blocks 2 seconds later (5 damage, every 1.25 s), until they
    are 14 blocks away; one who backs off past 5 blocks is forgotten. Hit, it fights back (`creature::anger`).
  - Hunting ✅: hungry, a wild grown one goes for the nearest fish, frog, chicken, pig, sheep or rabbit within 10 blocks;
    a catch keeps it fed 4 to 8 minutes (the guide's "Hunts").
- **Sounds** ❓: low guttural bellows/growls, a warning hiss, sharp jaw snaps, water splashes, hurt and death calls,
  and tiny chirps for hatchlings, cut from CC0 recordings in `sources/sounds.toml`.

## 3. Player interactions and befriending ❓

- **Befriending** ✅: a wild crocodile can't be tamed; only **a chick hatched from an egg** in the incubator is a
  friend: the egg's owner's (laid by their crocodiles), or, for a wild one's egg, whoever last set the incubator, else
  the nearest player (common/SPECS.md §3.21).
- **Sitting and whistle** ❓: a befriended crocodile answers the whistle (sit, wander, follow) and sits on right-click,
  resting flat on its belly with its tail curled slightly to one side and jaws closed (common/SPECS.md §3.19). It keeps
  its name with a name tag and never despawns.

## 4. Breeding, eggs and growth ❓

- **Breeding** ❓: feeding raw meat or raw fish to two grown, rested befriended crocodiles puts them in love
  (`creature::growth`). One lays a **crocodile egg** (`crocodile:crocodile_egg`) near water; parents wait 5 minutes.
- **Incubator** ❓: `crocodile:crocodile_egg` hatches in the library's incubator (common/SPECS.md §3.21), fastest at
  warm temperature (around **45** out of 0 to 150, in 10 minutes ❓).
- **Hatchling** ❓: half size (or dedicated baby proportions with larger eyes and shorter snout), grows to adult over
  20 minutes (`creature::growth`), sped up with raw fish or raw meat; drops nothing when young.

## 5. Drops and items ❓

- **Meat** ✅: 1 to 3 raw reptile meat (the library's, as raw chicken; cooked when it burns), increased by Looting.
- **Leather** ✅: 0 to 2 vanilla leather, increased by Looting (a scute item of its own only if a second reptile needs
  one: the rule of two). A young one drops nothing.
- **Egg**: wild crocodiles have a rare chance (1 in 20 ❓) to drop a `crocodile:crocodile_egg` (the library's rule).

## 6. Bestiary ❓

Uses `creature::bestiary` (common/SPECS.md §7):

- **Entries**: Crocodile (and its egg / scute if separate).
- **Facts** (proposal ❓): where it lurks (swamps and warm rivers), its ambush float & jaw snap, how to hatch its egg
  in the incubator, and its territorial warning hiss.

## Open questions

- **Size & hitbox (§2)**: confirm the 1.125 draw scale (~4 blocks long) and `2.1 × 1.05` hitbox in game.
- ~~**Scute drop (§5)**~~: vanilla leather ✅. ~~**Aggression & taming**~~: it warns, then bites; tamed only by
  hatching ✅. ~~Its meat~~: the library's reptile meat ✅.
- **Hatchling model (§4)**: dedicated baby model vs. scaled adult model with head/eye proportions adjusted?
- **Sounds (§2)**: pick CC0 recordings from freesound.org into `sources/sounds.toml`.
