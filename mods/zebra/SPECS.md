# Zebra: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): the plains zebra (*Equus quagga*), a
striped grazing horse of the savanna. It is tameable, rideable and breedable like a vanilla horse, but it lives in the
savanna, runs faster and jumps less high.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Planned: the approved design and the first model. No mod implementation yet.

- **The zebra model** (`sources/models/zebra.bbmodel`; [front](../../docs/models/zebra-zebra-front.png) and
  [back](../../docs/models/zebra-zebra-back.png) previews): the exact horse model from Armourers' Workshop's template
  (see §1 for the source and licence), repainted with a black-and-white zebra coat. Its root group is turned 180 degrees
  on Y so the head faces +z like the series' other mobs. It has 16 cubes and 13 groups: `Root` with `Chest`, `Neck`,
  `Head`, the legs and the tail beneath it. The 64 × 64 texture has vertical stripes on the flanks, diagonal stripes on
  the neck, fine stripes on the head with black eyes, horizontal bands on the legs, black hooves, a dark muzzle and a
  black mane and tail.
- The model and its texture are approved. A foal model is still to be made for breeding (§5).

Next: implement Zebra on Sunrise, including its CC0 sounds in `sources/sounds.toml`.

## 1. Technical context

- **Mod id**: `zebra` ✅. Entity `zebra:zebra` ✅, spawn egg `zebra:zebra_spawn_egg` ✅. Items `zebra:raw_zebra` and
  `zebra:cooked_zebra` ✅. Ids are permanent once a test world uses them.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)). No other mod is required.
- **Artwork provenance** ✅: `sources/models/zebra.bbmodel` is the `horse.bbmodel` template from
  [Armourers' Workshop](https://github.com/Armourers-Workshop/Armourers-Workshop/blob/develop/web/doc/template/horse.bbmodel),
  under that repository's CC BY-NC-SA 3.0 licence. It is used for this mod only, on the author's explicit instruction,
  as an exception to the project's original-artwork rule. The zebra paint and the 180-degree root turn are new. The only
  structural edit was copying the template's inline outliner groups into the top-level `groups` array that this
  repository's model tool needs.
- **Rule of two** (`docs/ARCHITECTURE.md` §3): Zebra uses the library's variable stats (`creature::stats`, §3.18),
  friendship and following (`creature::friend`, common/SPECS.md §6.2), the whistle (`creature::whistle`, §3.19) and
  breeding and growth (`creature::growth`, §6.3), all moved there for earlier mods. It is the series' second walking
  mount with a saddle, so fitting and taking the saddle, mounting by right-click and dismounting move into
  `creature::ride` as part of this mod's implementation (common/SPECS.md §6.1); steering and jump numbers stay here.
  Leads are a thin wrapper over vanilla, but the Vulture's handler moves to the library too if Zebra uses them. Horse
  armour and ridden jumping stay in this mod for v1; a second armoured or jumping mount would move those systems.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: the `.bbmodel` is converted with `cargo creature model zebra` into `src/model.rs`. The game texture lives
  in `assets/zebra/textures/entity/zebra.png` once implemented.

## 2. The zebra ✅

- **Appearance** ✅: the natural plains zebra look, black and white stripes over the whole body, a black mane and tail,
  a dark muzzle and dark hooves. The head carries black eyes with white sclera. It has the horse's upright build and
  long neck, but the coat reads as a zebra from every side.
- **Size** ✅: the horse model's own size, about 1.8 blocks tall to the ear tips, 1.2 blocks wide and 3 blocks long from
  muzzle to tail. **Hitbox** ❓: the vanilla horse's 1.4 × 1.6 blocks, to be checked against the rotated model.
- **Health** ✅: 15 to 30 HP, the vanilla horse's range, rolled once per zebra through `creature::stats` (§3.18).
- **Spawning** ✅: in the savanna family only, `minecraft:savanna`, `minecraft:savanna_plateau`,
  `minecraft:eroded_savanna` and `minecraft:windswept_savanna` ❓ (exact ids to check against Sunrise's registry).
  Uncommon, weight 2, groups of 2 to 5, on open, mostly flat savanna grass, never in water. This is deliberately not
  the horse's plains and forest range. Wild ones despawn far from players (`creature::mob::despawn_far`).
- **Behaviour** ✅: peaceful. Wild zebras are skittish and walk away from close players as horses do; they graze and
  wander in herds, sleep standing up at night and do not attack. Vanilla predators may hunt wild ones ❓.
- **Sounds** ❓: a neigh, a snort, footfalls, a hurt cry and a death call, cut from CC0 freesound recordings into
  `sources/sounds.toml` (the exact recordings are the last open choice).

## 3. Taming and friendship ✅

- **Feeding** ✅: feed `minecraft:wheat` to a wild zebra by hand. As with a vanilla horse, each feeding raises its
  temper until it is tamed for that player; it does not need thrown food. The exact temper increase and threshold are
  ❓ and will be balanced in game.
- **Tamed life** ✅: a tamed zebra follows its owner, can be led with a `minecraft:lead`, and never despawns. It answers
  the series' whistle for follow and wander; sitting is left out, as a horse does not sit ❓. Feeding it wheat or an
  apple heals it ❓, with the exact amounts to balance.
- **Ownership** ✅: the owner is saved with the creature through `creature::friend` (common/SPECS.md §6.2). Only the
  owner can fit a saddle or armour; any player may ride once it is saddled, as on the Elephant.

## 4. Riding and equipment ✅

- **Saddle** ✅: a tamed zebra accepts a vanilla `minecraft:saddle` and can then be mounted with right-click, using the
  library's `creature::ride`. It is steered with the player's movement keys and jumps with Space. The saddle drops when
  it dies.
- **Horse armour** ✅: a tamed zebra accepts vanilla horse armour, drawn over its body. It protects its wearer and
  drops on death like a horse's. It is specific to this mod; no other series mob uses it.
- **Speed** ✅: each zebra rolls a running speed of **0.5 to 0.7 blocks per tick** while sprinting, above the
  vanilla horse's 0.1125 to 0.3375. Under a rider it walks at the same speed and gallops at **0.5 to 0.7 blocks per
  tick** while sprinting, above the vanilla horse's 0.1125 to 0.3375. Backward and sideways are vanilla's 0.25 and 0.5
  of the forward speed. Its first five ridden footfalls use the horse's step sound, then every third is a gallop. The
  roll is saved on the creature with `creature::stats` and inherited by foals (§5). These are starting values, to balance
  in game.
- **Jump** ✅: each zebra rolls a jump strength of **0.5 to 1.0**, below the vanilla horse's 0.4 to 1.0. In vanilla
  terms that is roughly 1.0 to 5.0 blocks instead of about 0.7 to 3.5. It can clear a full block when ridden.
  The value is saved with the creature and inherited by foals through the same pace roll. A rider charges the leap by
  holding Space: the bar rises a tenth a tick for ten ticks and a tap gives the horse's 0.4 minimum; releasing writes
  the pending charge into the upward velocity on the next grounded tick, with the horse's 0.4 forward push, so a full
  bar gives exactly the zebra's saved strength. These are starting values, to balance in game.
- **Ridden controls** ✅: the rider's keys come from the server `player_input` hook as in the library's other mounts;
  dismounting is handled the same way. No ridden special attack in v1.

## 5. Breeding and growth ✅

- **Breeding** ✅: feeding wheat to two tamed, rested zebras puts them in love; golden apples and golden carrots do the
  same in vanilla and can be added if Sunrise exposes them ❓. Two in love produce a foal, born tamed to the owner, with
  the parents waiting 5 minutes before breeding again.
- **Inheritance** ✅: each foal stat is the average of both parents' values and a fresh roll from the species' ranges,
  divided by three, exactly as on a vanilla horse and the series' Vulture and Elephant (`creature::stats` §3.18).
- **Foal** ✅: born small with a proportionally large head and short legs, grows to an adult in 20 minutes, faster when
  fed wheat. It cannot be ridden, saddled or armoured until grown. A foal model is to be drafted before implementation;
  the adult model is not simply scaled down. Uses the library's `creature::growth` (common/SPECS.md §6.3).
- **Young drops** ✅: a foal drops nothing when killed.

## 6. Drops and items ✅

- **Leather**: drops 0 to 2 `minecraft:leather`, increased by Looting, like a vanilla horse.
- **Meat** (`zebra:raw_zebra`, `zebra:cooked_zebra`): drops 1 raw zebra, replaced by cooked zebra if burned or killed
  with a smelting weapon, increased by Looting, with the series' ordinary meat values. Food values ❓ to balance.
- **Equipment**: the saddle and the horse armour drop with the zebra when it dies.
- **Items tab**: lists the raw and cooked zebra meat.

## 7. Bestiary ❓

Uses `creature::bestiary` (common/SPECS.md §7):

- Records the savanna-family biome where a wild zebra was met and its rarity (`uncommon`).
- Proposed facts: `Tamed` (fed wheat until it trusted the player), `Saddled`, `Rode`, `Armoured`, `Bred` and `Raised`
  (a foal grown up). Confirm which of these to keep.
- Items tab: `zebra:raw_zebra` and `zebra:cooked_zebra`.

## 8. Out of scope for v1

- Other equines: donkeys, mules, zombie horses and skeleton horses.
- A ridden special attack, extra riders, chests or packs (the Elephant already fills that role).
- Foal riding, horse breeding across mods, and named coat variants beyond the natural zebra look.

## 9. In-game validation

Once implemented, test in a survival world with `creature` and `zebra` enabled:

- Find groups of 2 to 5 in each of the four savanna biomes, none in plains, forests or water; check that the model faces
  +z and that the hitbox matches the rotated body.
- Watch wild zebras graze and walk away from a close player; confirm the neigh, snort and footfall sounds.
- Feed wheat by hand and confirm temper rises until the zebra is tamed; check following, the lead, healing food and
  that it never despawns.
- Fit a saddle and horse armour, ride and jump, and compare side by side with a vanilla horse: the zebra must be faster
  and clear a lower jump. Check that the saddle and armour drop on death.
- Breed two tamed zebras with wheat; confirm the 5-minute cooldown, the tamed foal, inherited stats, its smaller model,
  20-minute growth and faster growth when fed. Confirm foals cannot be ridden or equipped and drop nothing.
- Check leather and raw/cooked meat drops, the Items tab and the bestiary facts.

## 10. Open questions

- ~~Q1: Which animal?~~ The plains zebra, a horse of the savanna (§0).
- ~~Q2: What makes it different from the horse?~~ Same taming, riding, equipment and breeding, but savanna spawning,
  higher speed and lower jumps (§2, §4).
- ~~Q3: Where does it spawn?~~ The savanna family, not the horse's plains and forest (§2).
- ~~Q4: How is it tamed?~~ Fed wheat by hand, raising temper as on a vanilla horse (§3).
- ~~Q5: What does it drop?~~ Leather and raw/cooked zebra meat (§6).
- ~~Q6: How much faster and how much lower does it jump?~~ Speed 0.36 to 0.45 blocks per tick, jump strength 0.3 to 0.7,
  both starting values (§4).
- Q7: Are the four savanna biome ids in §2 the right ones on the pinned Sunrise version?
- Q8: Does a tamed zebra answer the whistle for wander but never sit (§3)?
- Q9: Which foods heal it, and by how much (§3)?
- Q10: Are golden apples and golden carrots valid breeding items here (§5)?
- Q11: Which bestiary facts in §7 should be kept?
- Q12: Which CC0 recordings should the neigh, snort, footfalls, hurt and death sounds use (§2)?
