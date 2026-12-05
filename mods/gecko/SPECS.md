# Gecko: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): a small green gecko of warm lands that
comes out at night, climbs walls and ceilings, hunts insects and licks its eye. A thrown
spider eye can make one your friend, and a pair of friends lays eggs that hatch.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

In progress: the mod is coded (`ported = true`) and builds and passes its checks. Tried in game: its model, its box (hit
through its client box) and its crawl over tops, up walls and across ceilings, letting go cleanly (§5's first and third
points), sitting where told, and its egg hatching in the incubator. The rest of §5 (spawning, hunting, the lick,
breeding) is not yet tried.

- **The gecko model** (`sources/models/gecko.bbmodel`; [front](../../docs/models/gecko-gecko-front.png) and
  [back](../../docs/models/gecko-gecko-back.png) previews): a low-bodied lizard with a slender neck, an elongated,
  stepped torso, a broad wedge-shaped head and a tapered snout with nostrils, a separate cream lower jaw and a dark
  mouth line, large golden eyes with vertical dark pupils and white glints, four splayed legs ending in climbing pads
  with four fanned toes each, and a chubby four-segment tail curving gently upward. It faces `+z`. Its main groups:
  `body` (`belly`), `head` (`eye_left`, `eye_right`, `jaw`, `tongue` with `tongue_tip`), `tail` (`tail_seg2` to
  `tail_seg4`), `front_left`, `front_right`, `hind_left`, `hind_right` (with upper-leg, pad and toe subgroups). Its
  64 × 64 texture: a bright lime-green coat with mossy spots and warm golden-amber bands across the back and tail, a
  pale cream underside (also used by `EGG_MODEL`), pale climbing toes, and a pink patch for the tongue. The tongue
  (base and tip) stays folded back into the mouth at rest and turns out over the snout's tip and back to the eye's
  front for the lick (`src/lib.rs`, `TONGUE`, `TONGUE_TIP`).
- **Coded** (`src/lib.rs`, `src/life.rs`): the gecko and its egg (an entity drawn as a small pale egg), their items,
  drops and recipes; spawning at night on rock, logs and sand in the warm biomes; its crawl over tops, up walls and
  across ceilings, drawn turned onto them (the library's wall climber); day and night; hunting the series'
  insects and worms, sparing settled ones, and cats and ocelots hunting wild ones; the eye-lick; befriending with a
  thrown spider eye, sitting, following, the whistle; breeding with spider eyes, the laid egg, the egg item placed,
  hatching after a day into a young one at half size, growing up (faster fed a spider eye), dropping nothing young;
  the guide's page and its four facts. Its sounds: a chirp (a tokay's call higher, barking geckos' clicks), hurt and
  death (a tiny crocodile's chirps), from CC0 recordings.
- **Its items' pictures** are its own: its spawn egg and its egg (its former lizard meat's, a tail-shaped piece, are now
  the library's reptile meat's).

Next: try it in game (§5).

## 1. Technical context

- **Mod id**: `gecko` ✅. Entity `gecko:gecko` ✅, its egg `gecko:gecko_egg` (an entity, §3) ✅, spawn egg
  `gecko:gecko_spawn_egg` ✅, items `gecko:raw_gecko`, `gecko:cooked_gecko` and `gecko:gecko_egg` (the egg to place) ✅.
  Ids are permanent once a test world uses them.
- **Dependency**: the series' library `creature`; no other mod. Prey of other mods are named by entity id
  (`creature::prey::add_hunter`), skipped when their mod is absent.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: Blockbench free-format cube model, facing `+z`, converted with `cargo creature model gecko` into
  `src/model.rs`; drawn at **0.4** of its size (§2).
- **From the library**: model drawing (§3.1), sounds (§3.2), spawning of small creatures on given blocks, at their
  hours (§3.5, `creature::flutter::spawns_on`), creeping and climbing (§3.16, `creature::creep`), hunters and prey
  (§3.7), food on the ground and friends (§3.15, §6.2), the whistle (§3.19), growth and breeding (§6.3), the
  bestiary (§7).
- **The library's side** (rule of two: these extend shared systems rather than live in the mod; done):
  - **Climbing walls and ceilings** (`creature::creep`, common/SPECS.md §3.16): the wall climber
    (`Creep::wall_climber`) holds on to **any solid side**, not only bark, and creeps **under ceilings**, upside down;
    `clinging`, `side` and `on_ceiling` tell its renderer how to turn it.
  - **Laying eggs** (`creature::growth`, common/SPECS.md §6.3): a kind's `Breeding` may **lay** instead of bearing a
    baby: the mother leaves the mod's egg entity where she is, and the mod hatches it (a young one, befriended to the
    egg's owner, its stats inherited as a baby's).
- **Other mods' side** (done): Butterflies (butterflies and moths), Fireflies and Phasmids (stick and leaf insects)
  register their creatures as prey (`creature::prey`, with no hunter of their own), so the Gecko adds itself as their
  hunter.

## 2. The gecko ✅

- **Look**: one natural look, the approved green model (V1). A generic gecko, no named species.
- **Its box on the client** (sunrise-org/sunrise#1134): a client keeps it at its template's box, 2 blocks tall; its
  `minecraft:scale` brings that box down (`creature::mob::scale_client_box_to`) to 0.78 blocks tall and 0.24 wide, its
  egg's to 0.5 by 0.15. Down to its own 0.2, the box (the template's width scaled as much, 0.06) could no longer be hit
  in game. Its outline (`creature::pick`, 0.4 wide and 0.7 long) is where the crosshair picks it; its drawing divides
  that scale out. Once a pinned Sunrise has the fix, its own box everywhere.
- **Size**: drawn at 0.4 of the model: about **0.65 blocks long**, 0.27 wide and 0.15 tall. **Hitbox** 0.4 × 0.2
  (width × height). A young one (§3) is drawn and boxed at half that, growing to full size.
- **Health**: 8 (4 hearts). Peaceful: never attacks.
- **Spawning**: rare, alone or in pairs, at night, on the walls and tops of logs, stone, sandstone, terracotta and sand
  in warm biomes: jungle, sparse jungle, bamboo jungle, savanna, savanna plateau, badlands, wooded badlands and desert.
  Up to 2 within 48 blocks of a player. Wild ones despawn far from players (`creature::mob::despawn_far`).
- **Climbing**: a block in its way it climbs, its feet up to its top, then walks on across it; it climbs only the wall
  straight ahead, and that same one to its top (never turning about to one beside it). It keeps still on a wall only
  where the wall reaches up its whole body (its crawl ending near a wall's top, it steps onto it rather than hang off
  its edge), never rises into the air, and crosses ceilings from a wall's corner.
- **Hours**: it comes out at night (spawning), and creeps about day and night: over tops, up walls and across
  ceilings, pausing now and then.
- **Hunting**: it creeps to wild prey within 8 blocks and eats them, when their mods are installed: ladybugs
  (`ladybugs:ladybug`), dung beetles (`dung_beetles:dung_beetle`), earthworms (`worms:worm`), butterflies and moths
  (`butterflies:butterfly`, `butterflies:moth`), fireflies (`fireflies:firefly`), stick and leaf insects
  (`phasmids:stick_insect`, `phasmids:leaf_insect`). A flier only once it has landed. It spares settled ones (a
  garden's, a pasture's, a tree's: `Hunter::wild_only`).
- **Players**: it doesn't flee them; it carries on, or keeps still.
- **Predators**: cats and ocelots hunt wild geckos (`creature::prey`).
- **The eye-lick**: while it keeps still, about every 10 seconds (8 to 14), it opens its jaw, its tongue sweeps up over
  one eye (either, at random), then goes back in and the jaw closes: about a second in all, never left half open.
- **On a wall or ceiling**: drawn turned onto the side it clings to, its belly to it (90° on a wall, upside down under a
  ceiling), its head where it goes.
- **Sounds**: a soft chirp now and then at night, hurt and death; from CC0 recordings (`sources/sounds.toml`, Q10).

## 3. Player interactions and drops ✅

- **Befriending**: drop a spider eye near a wild gecko (`creature::food`): it goes to it and eats it; each eye has a 1
  in 4 chance to befriend the player who dropped it (hearts or smoke). A befriended gecko follows on foot, sits on
  right-click (drawn as a basking lizard sits, its front raised on straight front legs: common/SPECS.md §3.19's
  sitting pose), answers the whistle (sit, wander, follow), keeps its name with a name tag and never despawns.
- **Breeding**: a grown befriended gecko fed a spider eye by its friend falls in love (`creature::growth`); two in love
  go to each other, and one lays an **egg** (§1, laying) where it is, then both wait (5 minutes).
- **The egg** (`gecko:gecko_egg`), coded: a small pale egg on the ground (an entity, drawn with its own model). It
  hatches after one Minecraft day (24 000 ticks) into a young gecko, befriended to the player who owns the egg: the
  parents' friend for a laid egg, the player who placed it for one placed from the item. A hit breaks it into the
  item. The item places an egg on the block face clicked (top of sand, dirt, grass or moss), owned by that player.
- **In the incubator** ✅ (the library's, common/SPECS.md §3.21; tried in game): the egg item hatches
  there too, fastest at its warmth (**30** ❓, out of 0 to 150), in 10 minutes ❓ there, slower the farther from it,
  breaking if left too long far from it. To come: the egg an item only, carrying its owner and its chick's stats,
  dropped beside the mother when laid ❓, hatching only in an incubator ✅; the egg on the ground (its entity, its
  placing) goes then.
- **Young**: half size, growing to full size over 20 minutes (24 000 ticks); a spider eye from its friend speeds it up.
- **Drops**: 0 to 1 raw reptile meat (`creature:raw_reptile`, the library's, shared with the Crocodile: 2 hunger, as raw chicken;
  cooked reptile meat, `creature:cooked_reptile`, when it burns or with a smelting weapon, 6
  hunger), increased by Looting; a 1 in 8 chance of a gecko egg (wild ones, and grown friends; to come: wild ones
  only, 1 in 20 ❓, the library's rule). A young one drops nothing. Raw reptile meat cooks in a furnace, a smoker or on a campfire.
- No glass jar: it is too big for one.

## 4. Bestiary ✅

Its page in the library's bestiary (§7): the biomes where a wild one was met, its rarity (**rare**), and its facts:

- `Climb`: saw one on a wall or a ceiling.
- `Hunt`: saw one catch an insect or a worm.
- `Friend`: befriended one with a spider eye.
- `Hatch`: saw an egg hatch.

**Items tab**: the gecko egg (the reptile meat's pages are the library's).

## 5. In-game validation

After implementation, test with the library and Gecko enabled (then with Ladybugs, Dung Beetles and Worms):

- The model's size (0.65 blocks long), facing and 0.4 × 0.2 hitbox from every side; a young one at half size.
- Spawning at night in the warm biomes, rare, alone or in pairs; despawning far away; creeping about day and night.
- Creeping over tops, up stone and wood walls and across ceilings, drawn turned onto them; letting go cleanly.
- Cats and ocelots hunting it; it doesn't flee players.
- Hunting wild ladybugs, dung beetles, worms, butterflies and moths, fireflies, stick and leaf insects (fliers once
  landed), sparing settled ones; with those mods absent, nothing breaks.
- The eye-lick from the front and sides: the tongue reaches the eye without clipping, nothing stays stuck open.
- Befriending with spider eyes, sitting, following, the whistle; breeding, the laid egg, its hatching after a day, the
  placed egg, a broken egg; drops (meat, cooked when burning, the 1 in 8 egg, Looting); the bestiary's facts.

## 6. Open questions

- ~~Q1: Generic or a named species?~~ Generic (§2).
- ~~Q2: Biomes?~~ Warm biomes, nocturnal: jungle, sparse and bamboo jungle, savanna, savanna plateau, badlands, wooded
  badlands, desert (§2).
- ~~Q3: Which insects?~~ Ladybugs, dung beetles and earthworms, wild only (§2).
- ~~Q4: Taming and breeding item?~~ The spider eye, for both (§3).
- ~~Q5: Do eggs do something?~~ They hatch into a young gecko after a day (§3).
- ~~Q6: Is the 0.4 × 0.2 hitbox easy enough to click?~~ Yes, to check in game.
- ~~Q7: Should it go to lights at night?~~ No.
- ~~Q8: Fleeing, predators, glass jar?~~ It doesn't flee players; cats and ocelots hunt it; no glass jar (too big).
- ~~Q9: Should Butterflies, Fireflies and Phasmids register as prey?~~ Yes (§1, §2).
- ~~Q10: Which CC0 recordings for its chirp, hurt and death?~~ A tokay's call and barking geckos' clicks for its chirp,
  a tiny crocodile's chirps for hurt and death (§0).
