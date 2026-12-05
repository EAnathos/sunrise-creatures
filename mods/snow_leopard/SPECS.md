# Snow Leopard: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): the elusive snow leopard of the snowy
peaks and mountain slopes, with a thick spotted coat and a long ringed tail. It keeps its distance from players, stalks
goats and rabbits crouched low and pounces; a patient player with raw mutton can win its trust.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

In progress: coded (`ported = true`), not yet tried in game.

- **The model** (`sources/models/snow_leopard.bbmodel`, after the author's concept art;
  [front](../../docs/models/snow_leopard-snow_leopard-front.png) and
  [back](../../docs/models/snow_leopard-snow_leopard-back.png) previews), facing `+z`: a long spotted body with a cream
  underside, a big head with pale blue eyes, a cream muzzle, a dark nose and whiskers, square ears (`ear_left`,
  `ear_right`), four legs (`front_left`, `front_right`, `hind_left`, `hind_right`) and a thick tail in four parts
  (`tail_1` to `tail_4`) curling up at its dark tip. Its 64 × 64 texture.
- **Coded**: everything in §2 to §5.
- **Sounds**: the game's for now (§2), until CC0 recordings are picked (`sources/sounds.toml`).
- **Not yet made**: a cub model (a cub is the adult's at half size).

## 1. Technical context

- **Mod id**: `snow_leopard` ✅. Entity `snow_leopard:snow_leopard` ✅, spawn egg `snow_leopard:snow_leopard_spawn_egg`
  ✅. No items of its own. Ids are permanent once a test world uses them.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)). No other mod is required.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: Blockbench free-format cube model (`sources/models/snow_leopard.bbmodel`), facing `+z`, converted with
  `cargo creature model snow_leopard` into `src/model.rs`.
- **From the library**: model drawing (§3.1), sounds (§3.2), monsters sparing our creatures (§3.4), mob helpers
  (`creature::mob`), the crosshair picking it by its outline (`creature::pick`), hunting vanilla animals (§3.7,
  `creature::hunt`, moved from the Crocodile for it), fighting back (§3.12, `creature::anger`), friends and following
  on foot (§6.2), the whistle and sitting (§3.19), growth and breeding (§6.3) and the bestiary (§7).
- It copies the wandering trader (goals only, as the series' creatures).

## 2. The snow leopard ✅

- **Size** ❓: drawn at 0.6 of its model: about **2 blocks long** with its tail, 0.85 blocks tall to its ears. **Box**:
  `0.8 × 0.8`, its client box as tall, the crosshair picking it along its length (its head and tail reach out of its
  box). It steps up a block without a jump.
- **Health** ❓: **22 HP** (11 hearts), no armour.
- **Spawning** ✅: rare (weight 2 ❓, alone or in pairs) on `minecraft:snowy_slopes`, `minecraft:jagged_peaks`,
  `minecraft:frozen_peaks` and `minecraft:grove`. A wild one despawns far from players (`creature::mob::despawn_far`);
  a befriended one never does.
- **Shy** ✅: a wild one slinks away from a player within 8 blocks ❓ (14 when they sprint ❓), 10 blocks off, low and
  quick; it never attacks a player first. Not a player in creative or a spectator.
- **Hunting** ✅ (the library's `hunt`): hungry, a wild grown one takes the nearest goat, rabbit, sheep, fox or chicken
  within 14 blocks ❓ as its prey. It runs towards it, then from 10 blocks ❓ stalks it **crouched**, low, its head
  down, its ears flat and the tip of its tail twitching; within 5 blocks ❓ it crouches still a second, then **pounces**:
  a long leap at it with a snarl, front legs reaching forward and hind legs back. It bites (5 damage ❓, every second)
  within reach, pouncing again every 3 seconds ❓ if its prey gets away, and gives up past 20 blocks ❓. A catch keeps
  it fed 5 to 10 minutes ❓. The players near learn that it pounces.
- **Fighting back** ✅: hit, it turns on whoever hit it (the library's `anger`), stalking and pouncing the same way; it
  never fights its friend.
- **Poses** ✅: walking, its legs step in diagonal pairs and its long tail sways low, curling up at its tip; crouched,
  leaping and sitting as above and in §3.
- **Sounds** ❓: the game's for now: a cat's hiss, low, as it pounces; a fox's bite; a cat's eating and purring; an
  ocelot's hurt and death. Its own from CC0 recordings later.

## 3. Trust and friendship ✅

- **Drawn in** ✅: a wild grown one sees a player holding **raw mutton or raw rabbit**, sneaking, within 12 blocks ❓: it
  stops shying away and comes to them crouched, watching them, and waits 2 blocks off.
- **Fed from the hand** ✅: a right-click with the food on a wild grown one within 3 blocks: it eats one (not in
  creative), and becomes the player's friend one time in 3 ❓ (hearts, or smoke), who learns "Trust".
- **A friend** ✅: it follows its friend on foot (past 6 blocks ❓), sits on their right-click (sitting up on its
  haunches, its hind legs folded under it, its tail curled round it, purring now and then), answers the whistle (sit,
  wander, follow), keeps its name with a name tag and never despawns. It isn't ridden ✅.

## 4. Cubs ✅

- **Breeding** ✅ (the library's `growth`): its friend's raw mutton or rabbit (right-click) puts a grown, rested
  befriended one in love; two in love go to each other and have a **cub**, befriended to their friend, who learns
  "Cub"; both rest 5 minutes ❓.
- **The cub** ✅: half size, growing up in 20 minutes ❓, faster fed mutton or rabbit; it isn't drawn in nor hunts, and
  drops nothing.

## 5. Drops and bestiary

- **Drops** ✅: nothing (no meat, no pelt).
- **Bestiary** (`creature::bestiary`, common/SPECS.md §7): its page, the biomes it was met in, its rarity (**rare**);
  facts `pounce` (seen it pounce), `trust` (befriended), `cub` (a cub born).

## Open questions

- **Size, health, bite and ranges** (§2): to balance in game.
- **A cub model** of its own (bigger head and paws), or the adult's at half size.
- **Sounds**: pick CC0 recordings from freesound.org into `sources/sounds.toml`.
