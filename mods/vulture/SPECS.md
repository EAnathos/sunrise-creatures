# Vulture: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (a Rust reimplementation of Minecraft Java 26.3).
It adds a wild vulture that you tame by throwing raw chicken at it, ride, fit with chests, that catches creatures in its
talons and breeds.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)). Systems the
library shares are described there; this spec gives the vulture's own rules and numbers.

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Done and tested in game (single player). What waits for v2 is in §9.

- **The vulture** `vulture:vulture` (a copy of the wandering trader with its own goals), its own 1.2 × 1.0 box, drawn by
  the mod from `assets/models/vulture.bbmodel` (§7.1); a chick model for babies (`baby.bbmodel`). Red when hurt,
  tipping over when dying. Its own sounds from CC0 freesound recordings (§7, `assets/sounds.toml`), English and French
  subtitles.
- **Wild** (§4): spawns in deserts, badlands and savannas; soars in circles and lands on high ground; walks about and
  looks at players. Neutral: it fights back from the air (it hovers over its target's head, striking, then pulls
  away), and nearby vultures join in. Drops ordinary `minecraft:feather` items and meat (raw, or cooked when it burns).
- **Stats** (§2): each rolls its max health and flight speed once.
- **Taming** (§5): it walks to raw meat thrown on the ground and eats it; a raw chicken tames it one time in four.
- **Tamed** (§6): sits or follows, flies to its owner and lands near them, defends them. Its owner fits it with a plain
  **saddle** (drawn as a seat and a breast strap) and up to two **chests**; sneak + right-click opens its screen
  (saddle, sit / follow, the chests' slots). Leads work, wild or tamed.
- **Riding and flight** (§6.2): right-click to mount; it flies like a plane, steered by the look and A / D, Space climbs, sneak
  descends, getting off only on the ground; only the hearts it has are shown. **Talons** (§6.4): R (the library's
  "Special ability" key) catches a small creature below and carries it.
- **Breeding** (§8): rotten flesh puts two tamed vultures in love; one lays an egg, which hatches in the library's
  incubator into a chick averaging their stats, growing from a chick to a juvenile to an adult in 20 minutes, faster
  when fed raw meat. A chick doesn't follow its owner, a juvenile does.
- **Bestiary page**: the biomes a wild one was met in, "Feed" (raw chicken) and "Breeding" (rotten flesh).

On Sunrise: all of it ported and tried in game (riding and flight, talons, the screen, taming, breeding). The
screen's slots work as a chest's, with every click vanilla's chests take: pick up, put down, half and one with a
right-click, swap, shift-click, number keys and the off hand's key, the drop key (one, or the stack with control),
double-click to gather, dragging (evenly, one each, a full stack each in creative), the creative middle-click, a
throw outside the window. The screen closes when the vulture dies.

Left: tuning (flight numbers, taming odds, speeds, the dive attack) as players report.

---

## 1. Technical context

- **Format**: a Sunrise native mod (`sunrise-mod.toml`): content (items, recipes, loot, textures, sounds, the entity type
  in JSON) and Rust code built into the game by the launcher, on `sunrise-mod-api`. Tools: `cargo sunrise-mod`, the
  series' `cargo creature`.
- **Toolchain**: the Rust the pinned Sunrise SDK names (`target/sunrise-sdk/sdk.json`).
- **Target**: game 26.3, on the series' pinned Sunrise revision (docs/SUNRISE-ISSUES.md).
- **Mod id**: `vulture` (ids kept from before the series, so test worlds still load).
- **Dependency** ✅: the library `creature` (`[dependencies] creature = "^0.3"` in `sunrise-mod.toml`). Entity
  `vulture:vulture`, items `creature:raw_bird` (the library's bird meat), `creature:cooked_bird` (the saddle is vanilla's).
- **Multiplayer** ✅: v1 = single player. LAN and the dedicated server come in v2 (for a LAN guest, their own client
  moves the mount, which needs its own work), but server logic is kept apart from rendering from the start.
- **Languages** ✅: everything in the repository is in English; the game text is translated (`en_us`, `fr_fr`).

### 1.1 How Sunrise's API gives it what it needs

| Need | How |
|---|---|
| New living entity type | Only by copying a **zombie, villager or wandering trader**: `vulture:vulture` copies the wandering trader (`/summon`, egg, saving). |
| Its behaviour | The library takes the trader's goals off when it joins; the vulture is moved by hand from `entity_tick_post` (the library's `body`: flight, sitting, the dive, eating, mating). |
| Its model and texture | Its own `EntityRenderer`, drawing its cubes with the library's `model` and `vulture:entity/...` textures. |
| Per-entity saved data | Attachments on `Holder::Entity(id)`: the owner and sitting in the library's `creature:friend`, the stats, harness, chests and age in `vulture:state`, the chests' contents in `vulture:chests`. |
| Right-click on it | `entity_interact`, answered on both sides (or the trader's screen opens). |
| Taming | Its own: raw chicken thrown near it (`tame.rs`), the items around read with `LevelRef::entities_in`. |
| Its sounds | `assets/vulture/sounds.json` and `.ogg` files, the hurt and death in its entity type, the rest played by the library's `sounds`. |
| Its screen | A chest menu opened from code (`open_menu`), whose clicks the mod makes (`screen.rs`), the cursor through `MenuRef::cursor`. |
| Natural spawning | A biome modifier (`data/vulture/neoforge/biome_modifier/`). |
| **Riding it and flying it** | Right-click mounts its owner (`EntityRef::start_riding`, as `/ride` does); the rider's keys come from the server's `player_input` hook, the rider is the mount's first passenger, and `entity_mount` keeps a dismount from happening mid-air. |
| Carrying a creature (talons) | Teleported under the vulture every tick (`talons.rs`). |

---

## 2. Variable stats ✅ (like horses)

> The vulture's own system for now (a candidate for the library: common/SPECS.md §6). Its ranges and rules below.

Each vulture rolls its stats when born or spawned:

| Stat | Range | Effect |
|---|---|---|
| Max health | 16 – 30 | |
| Flight speed | 0.6 – 1.2 × base speed | Cruising and diving speed (§6.2) |

- **Breeding**: as with vanilla horses, each stat of the baby is the average of both parents and a random value. Good
  bloodlines improve over time without passing the caps.
- Stats are never shown in game ✅, as in vanilla.

## 3. Skin variants (v2) ✅

**Not in v1** ✅: v1 has one look, the tawny vulture. The variants come in v2 (§9). Inspired by real species, each with
its own texture:

| Variant | Inspiration | Spawning |
|---|---|---|
| Tawny (`tawny`, FR fauve) | Griffon vulture (beige, white ruff) | Common, all biomes |
| Dark (`dark`, FR sombre) | Cinereous vulture (very dark brown) | Common, badlands |
| White (`white`, FR blanc) | Egyptian vulture (white, yellow face) | Common, desert |
| Bearded (`bearded`, FR barbu) | Bearded vulture (orange breast, black "beard") | Uncommon, savanna plateau / nearby mountains |
| King (`king`, FR royal) | King vulture (multicoloured head) | Rare (~3 %), everywhere |

Variant names are simple colour names ✅, so players need not know the species.

- A baby takes the variant of one of its parents (50/50), with a ~5 % chance of mutating to a random variant ✅.
- Secondary markings (spots, darker wings) could multiply the combinations, as for horses: later still ✅.

## 4. Wild vulture

| Property | Value |
|---|---|
| Size (hitbox) | ~1.2 × 1.0 blocks; visual wingspan ~4.5 blocks in flight (§7.1). The library gives it its own box on the server (`creature::mob::ours`); a client keeps the trader's 0.6 × 1.95 (sunrise-org/sunrise#1134) ✅ |
| Behaviour ✅ | **Neutral and retaliates**: attacks whoever hits it (3 damage), and nearby vultures join in, like wolves/llamas |
| Biomes ✅ | Desert, badlands, savanna; groups of 1–3 |
| Wild flight | Slow circles high up, lands on high points |
| Scavenger | Drawn to meat on the ground and recently dead mobs (~16 blocks) |
| Drops ✅ | 0–2 **`minecraft:feather`** + 1–2 **raw bird meat** (cookable, ordinary meat ✅) |

## 5. Taming ✅

> Ownership and sit/follow are the library's friends (common/SPECS.md §6.2: its owner and sitting are saved as
> `creature:friend`); defending the owner and taming by thrown chicken are the vulture's own.

1. The player **throws** a raw chicken (Q key) near a wild vulture. Handing it over does not work.
2. The vulture spots the item (~16 blocks), lands on it and eats it (animation + particles).
3. **1 chance in 4** per chicken: hearts on success, smoke otherwise.
4. The owner is the player who threw the chicken.
5. Other raw meats are eaten with no effect; cooked chicken is ignored.

## 6. Tamed vulture ✅ (like the wolf)

- **Sit / follow**: when following, it flies above its owner and teleports if too far away. The library's whistle
  (common/SPECS.md §3.19) also tells it to wander: it soars about as a wild one does; its screen's button shows it and
  makes it sit (coded, not yet tried in game).
- Defends its owner and attacks what the owner hits, like the wolf.
- It cannot be ridden into water: entering water ejects its passengers, and it swims upward toward the nearest shore.
- Can be named with a name tag. No fall damage. Healing: raw meat (+4 HP).
- **Controls** ✅:
  - right-click = mount if it is saddled and you are its owner (only the owner rides it ✅), otherwise sit/follow;
  - sneak + right-click = the vulture's screen (which also has a sit/follow button);
  - riding it, a right-click doesn't reach it (the library never picks a creature its rider looks at, common/SPECS.md
    §3.17): the item in hand is used as on foot (the guide opens);
  - right-click with rotten flesh = breeding mode (§8).

### 6.1 Saddle ✅

- A plain **saddle** (vanilla's `minecraft:saddle`) ✅, drawn as a seat and a breast strap (the code and the saves call
  it the harness).
- Needed to ride it **and** to carry chests ✅. Goes in a slot of the vulture's screen, and shows on the model.

### 6.2 Dynamic flight ✅

> The flight itself (gliding, soaring, landing) is the library's since the Seagulls (`creature::flight`,
> common/SPECS.md §3.14), with the vulture's numbers (its `WINGS`, `wild::SOARING`); riding stays the vulture's. The vulture's keys and numbers below. **No
> stamina** ✅: the vulture flies as long as the rider wants.

Flown like a plane, not like a flying camera: the vulture always moves forward along its heading, the rider turns it
by **looking** where it should go ✅ and sets its height with **Space and sneak** ✅.

| Rider | Vulture |
|---|---|
| Looks **right / left** | **Banks** to that side and **turns in an arc** ✅, like a plane: the further the look is from its heading, the steeper the bank (up to ~50°) and the tighter the turn (up to ~5° a tick); it levels out as its heading reaches the look |
| A / D (Q / D on AZERTY) | Steers to that side ✅: its wanted heading is 45° from the look while held, so it banks and turns the same way |
| W (Z on AZERTY) | Flaps: speeds up to its cruising speed (wing beats, flap sound) |
| (nothing) | Glides: keeps its speed slowly falling off, sinks gently when level |
| S | Air brake ✅: slows down, much faster than a glide (and so sinks more, down to a stall) |
| Space (held) | Noses up and **climbs** with strong flaps ✅ (loses speed); on the ground, **takes off** |
| Sneak (held) | Noses down and **descends** ✅ (gains speed, up to the dive speed); Ctrl does the same |
| (neither) | Flies level |
| Sneak on the ground | Get off ✅: **only on the ground**, never in the air |
| Water | Ejects its rider and climbs/swims toward the nearest shore |
| "Special ability" key ✅ (R, the library's, rebindable in Controls) | Talons: catch / release (§6.4) |

- **Speed and pitch** trade like a glider's ✅: diving builds speed, climbing spends it. Too slow while climbing, it
  stalls and noses down by itself ✅, so it can't hang in the air.
- The **body follows the flight**: pitched with the climb or dive, rolled with the bank, the wings spread wide in a
  glide, beating when it flaps, swept back in a steep dive ✅.
- The pitch and the turn rate follow the look smoothly (no snapping), so the flight reads as momentum.
- The look's pitch does nothing (the camera is free): height is Space and sneak.
- On the ground: a slow walk (W, A, D), **S backs it up** at less than half that pace ✅ (like a big flier stepping
  back), Space takes off, sneak gets off.
- Sneak would get a rider off: in the air the dismount is cancelled (`entity_mount`, the library's `creature::ride::keep_seated`), so it
  descends instead.
- ✅ Chests **do not weigh** on its flight. ✅ **No thermals.**
- Starting numbers ✅, to balance in game (blocks per tick): cruise 0.55 × its speed stat (× 2 ridden), dive up to 1.0 (× 2 ridden), slowest 0.18 before a stall,
  glide sink 0.04 when level, take-off climb 0.4, descent at least 0.2.

### 6.3 Chests ✅

- Up to **2 chests**, one on each side, visible on the model. Added by right-clicking with a chest (saddle required).
- **15 slots per chest**, so 30 in all.
- **Vulture screen**: saddle slot, "remove left / right chest" buttons ✅ (the chest and its contents go back to the owner), a grid of 15
  or 30 slots, sit/follow button.
- On death it drops its chests, their contents and its saddle.

### 6.4 Talons ✅

- In flight, ridden, with the library's "Special ability" key (common/SPECS.md §3.20): catches the nearest creature below (up to 4 blocks down, 2.5 around ✅,
  1.5 was too tight). The legs thrust down on every try, caught or missed ✅.
- It can catch:
  - **small enough mobs** (hitbox ≤ 1 block wide and ≤ 1 block high ✅: chicken, rabbit, pig, sheep, fox, cat, wolf,
    babies…);
  - **allies** ✅: a player sneaking under the vulture (sneaking means consent), or a tamed animal.
- What it carries **does not weigh** on its flight ✅, like the chests (§6.3).
- The key is a mod key, R by default, registered by the library with the Vulture loaded (common/SPECS.md §3.20), so it
  is changed with the series' other keys, under the library's title in Controls (its binding from before the move is
  lost: back to R); a sneaking player under it can't be
  caught in single player (the only player is its rider), so allies are tamed animals for now.
- It lets go on the key, when the vulture dies or when the rider gets off. The fall deals normal damage.
- A wild or unridden vulture catches nothing ✅.

## 7. Graphics and audio

- The **model is drawn by code** (`native_mob_submit`) from cubes. Its source is a `.bbmodel` file (Blockbench),
  converted to Rust data by a script in the repository: we edit visually, the game gets cubes, pivots and UVs.
- Animated parts: head, neck, body, 2 wings in three segments (arm, forearm, hand with its primaries), tail, 2 legs with
  talons, saddle, 2 chests.
- Code animations: flap, glide (wings spread, still), banking turn, dive (wings swept back), walk, peck/eat, sit,
  attack, closed talons.
- Sounds: call, wing flap, eat, hurt, death. CC0 sounds (freesound.org, licence checked; CC0 requires no credit, the
  sources are listed in `tools/src/sounds.rs`), edited.
- English and French translations.

### 7.1 Model ✅ (redesign)

**More worked and imposing** ✅, after photos of griffon and Rüppell's vultures (landing with wings spread, perched,
wings open on a post), and **lean, not stocky** ✅ (a first version looked like a turkey): the profile of a hunched
vulture.

- **Silhouette** ✅: a long, narrow, low body (8 × 7 × 16 texels) whose back **slopes down to the tail** on the ground,
  a cream **ruff** at the shoulders, the neck **reaching forward** from it at shoulder height (not upright), a small bald
  head held low with a **heavy hooked beak**, short legs with feathered thighs, grey feet and dark talons, a short square
  tail. No breast bulge.
- **Wings spread** ✅, the impressive part: long and broad (span **~4.5 blocks**), three segments (arm, forearm, hand)
  so they fold along the flanks on the ground and open fully in flight. The hand ends in **separate primary feathers,
  the "fingers"** ✅ (5 per wing). Two-tone like the photos: scaly, mottled brown-and-cream **coverts** on top, then a
  pale band, then **dark brown flight feathers**.
- **Folded** on the ground, the wings cover the flanks, coverts on top, and their primaries reach past the tail.
- **Colours** (tawny, v1): mottled brown and cream body, cream ruff, grey-pink bare head and neck, a horn-coloured beak
  with a dark tip, dark eyes.
- Texture **128 × 128** ✅ for the detail.
- **In flight** the neck stays forward, the legs are tucked.

### 7.2 Spawn egg ✅ (redesign)

- In the style of the **latest vanilla spawn eggs** ✅ (since 1.21.5, each egg is drawn for its mob instead of two
  colours with spots): an egg shape with a dark outline and shading, painted with the mob's look.
- The vulture's: a mottled brown egg with dark flight-feather streaks on its sides, a cream ruff collar around its top
  third, and the bald grey-pink head with its hooked beak peeking from the top ✅. 16 × 16, readable at a glance next to
  vanilla eggs.

## 8. Breeding ✅ (v1)

> The library's breeding (common/SPECS.md §6.3) and eggs (§3.21). The vulture lays an egg, as the series' other birds
> do ✅ (it bore a live baby until 2026-12-04; coded, not yet tried in game).

- Two tamed vultures fed **rotten flesh** ✅ (scavengers…) go into breeding mode.
- One lays an **egg** (`vulture:vulture_egg`: cream, blotched rust), dropped beside it, carrying its owner and the
  chick's stats (§2: the parents' mix); it hatches only in the incubator, best at **45** degrees ❓, in 10 minutes ❓
  there. A wild vulture drops one as it dies, one time in 20 (the library's). The chick hatches tamed, with the same
  owner, and inherits the stats (and its variant once there are variants, §3).
- The chick is smaller, with a big head and a downy crown. It grows up in 20 min (faster when fed, with hearts), and can
  only be ridden once grown. It is seen growing: a chick for the first half, then a juvenile (the adult's shape, smaller)
  growing to full size ✅.
- 5 min cooldown before the parents can breed again.

## 9. v2 (later, kept out of the v1 to-do list) ✅

- Multiplayer: LAN and dedicated server. For a LAN guest it is their own client that moves the mount.
- The skin variants (§3): dark, white, bearded and king, their textures and their spawning by biome; then secondary
  markings.
- Vulture armour.
- User configuration.

## 10. Testing in game

Creative, a desert; `cargo creature install vulture` first.

- Wild: it soars and lands; hit it, it fights back from the air with others; it drops feathers and meat.
- Raw chicken thrown near it: eaten, hearts one time in 4; tamed, it follows, sits on right-click.
- A saddle, then ride: take off, steer with the look, bank, land, dismount; the talons (R) catch a small creature.
- Two chests, the screen (sneak + right-click); killed, it drops its saddle, chests and their contents.
- Rotten flesh to two tamed vultures: a baby, born tamed, which grows.
- Its sounds: calls, wings, hurt, death.

## 11. Remaining open questions

- ❓ Q29: Sunrise lets a living type copy the tameable `minecraft:wolf`, `cat` or `parrot` (taming, sitting, following,
  owner saved): move the vulture there, its own taming code shrinking, or keep the trader?
- ~~Q27: The flight's numbers, the bank and turn limits, and what A / D and S do in the air?~~ The numbers as built, to
  balance in game; A / D steer, S brakes in the air and backs up on the ground (§6.2).
- ~~Q28: What a passenger in its talons does to its flight?~~ Nothing: no weight (§6.4).
