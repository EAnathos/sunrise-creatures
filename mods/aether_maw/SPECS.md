# Aether-Maw: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): a great serpent of the End that never
lands, gliding between the outer islands on two pairs of ribbon fins and feeding on the chorus fruit. Its head splits
into three fanged jaws, and a forked pink lure glows at its tail's end. It leaves players alone, but one who strikes it
meets the three jaws; one who throws it chorus fruit may win a friend to ride.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

In progress: coded (`ported = true`), not yet tried in game.

- **The model** (`sources/models/aether_maw.bbmodel`, after the author's concept art;
  [front](../../docs/models/aether_maw-aether_maw-front.png) and [back](../../docs/models/aether_maw-aether_maw-back.png)
  previews), facing `+z`: a big chest block, a neck and a skull with two glowing eyes on each side; three jaws (the
  upper one `jaw_upper`, the two lower ones `jaw_left` and `jaw_right`, splitting down and apart), fanged and pink
  inside; the body stepping down from the hips (`hips`, `seg_1` to `seg_4`, `tail`) to the forked lure (`lure`); two
  legs from the hips (`leg_left`, `leg_right`, each a thigh, `shin_*` and `foot_*` with four clawed toes); two pairs of
  ribbon fins from the top of the chest (`fin_front_*`, `fin_hind_*`, each in lengths `_2` to `_6` that wave). Its
  128 × 128 texture: dark navy, teal chevrons and spots, the lower sides and the belly lavender with a sharp border.
- **Coded**: everything in §2 to §6.
- **Sounds**: the game's for now (§2), until CC0 recordings are picked (`sources/sounds.toml`).
- **Not yet made**: a young one's model (a young one is the adult's at half size).

## 1. Technical context

- **Mod id**: `aether_maw` ✅. Entity `aether_maw:aether_maw` ✅, spawn egg `aether_maw:aether_maw_spawn_egg` ✅, its egg
  `aether_maw:aether_maw_egg` ✅. Ids are permanent once a test world uses them.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)). No other mod is required.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: Blockbench free-format cube model (`sources/models/aether_maw.bbmodel`), facing `+z`, converted with
  `cargo creature model aether_maw` into `src/model.rs`.
- **From the library**: model drawing (§3.1), sounds (§3.2), monsters sparing our creatures (§3.4), mob helpers
  (`creature::mob`: its box, despawning far), the crosshair picking it by its outline (`creature::pick`), the flight
  (§3.14, `creature::flight`: `Flight`, `hover`, `fly_to`, and the ridden flight `Ridden`, moved from the vulture for
  it), fighting back (§3.12, `creature::anger`), food on the ground and friends (§3.15, §6.2), the whistle (§3.19),
  riders and the saddle (§6.1, `creature::ride`, `creature::saddle`, made for it), growth and eggs (§6.3, breeding in
  flight: `Mate::flying`, made for it), the incubator (§3.21) and the bestiary (§7).
- It copies the wandering trader (goals only, as the series' creatures); its rider's seat is declared in its entity
  type (`passenger_attachments`, 1.55 blocks up ❓).

## 2. The Aether-Maw ✅

- **Size** ✅ big: drawn at its model's size, about **5.7 blocks long** from the jaws to the lure and **4.5 blocks
  across** its front fins. **Box** ❓: `2.4 × 1.6` (width × height), its client box as tall (`minecraft:scale`), the
  crosshair picking it along its length (its outline: its head and tail reach well out of its box).
- **Health and armour** ❓: **60 HP** (30 hearts), **4 armour points**. No fall damage (it flies).
- **Spawning** ✅ anywhere in the End, over its islands and over the void, always in the air, away from the dragon's
  island (160 blocks from the centre ❓); rare (`src/spawn.rs`, its only way in: its content declares no spawns): every
  minute, one chance in 4 ❓ for each player there that one comes out 40 to 72 blocks from them, 14 blocks over the
  ground (at height 72 at least over the void), unless another is within 128 blocks ❓. A wild one despawns far from
  players (`creature::mob::despawn_far`); a befriended one never does.
- **Always flying** ✅: it never lands nor perches. It wanders, not in circles ✅: from one point to the next, each picked
  at random 16 to 40 blocks off ❓ and 6 to 22 blocks over the ground there ❓, over land rather than the void when
  there is land around. Over the void it keeps to height 70 ❓, and below height 40 it climbs back, whatever it was
  doing. Its fins ripple slowly as it glides, fast as it beats them (climbing, hovering); its tail waves up and down
  joint by joint, further at each one ✅, its body swaying a little; its legs paddle the air, thigh, shin and foot one
  after the other ✅.
- **Eating chorus fruit** ✅:
  - **Grazing**: hungry every one to three minutes ❓, it flies to the nearest chorus plant within 16 blocks, hovers by
    its top, its jaws working, and eats its fruit (the plant left as it is), healing 2 ❓.
  - **On the ground**: a chorus fruit lying within 12 blocks draws it: it glides to it, hovers over it and eats it,
    healing 4 ❓ (`creature::food`). Thrown by a player, it may befriend it (§3).
  - The players near learn that it eats chorus fruit.
- **Neutral** ✅: it never attacks first. **Hit**, it turns on whoever hit it (a player or a mob, `creature::anger`):
  it flies at them, hovers before them, opens its three jaws wide (the **three-jaw bloom**, with a roar) and bites (7
  damage ❓, every 1.5 seconds ❓); out of reach but near, now and then it breathes the dragon's breath at them, until
  they are dead or 24 blocks away ❓. It never fights its friend. Others of its
  kind near never join a fight ✅. The players near learn of its bloom.
- **The dragon's breath** ✅: its three jaws open and for **3 seconds** ✅ a cone of purple breath goes out **4.5 blocks**
  ✅ ahead of them, spreading 1.5 blocks ❓ to each side at its end, turning with it; twice a second ❓ every living
  thing in it but its rider and its friend takes 2 ❓ (dragon's breath damage). Then it rests 2 seconds ❓ before the
  next. The players near learn of it.
- **Glow** ✅: its eyes and the tips of its lure are full-bright (an emissive overlay).
- **Sounds** ❓: the game's for now: a phantom's calls and wing beats, lower; the ender dragon's growl, high and quiet,
  for its roar; the generic eating sound; its hurt and death a phantom's. Its own from CC0 recordings later.

## 3. Befriending and riding ✅

- **Befriending** ✅: a chorus fruit thrown near a wild one, which it eats, befriends it one time in 5 ❓ (hearts, or
  smoke), and teaches its friend "Befriend" (`creature::friend`).
- **A friend** ✅: following, it flies to its friend past 14 blocks ❓, and nearer hovers by them, 5 blocks off on its own
  side and 3.5 above ❓, coming to them at once past 48 blocks ❓; told to stay (right-click, or the whistle), it hovers where it was told, never landing; told to wander, it lives as
  a wild one there. It answers the whistle (common/SPECS.md §3.19). A name tag names it.
- **Riding** ✅ (as the vulture, the library's ridden flight): its friend fits a **saddle** (vanilla's) with a right-
  click on a grown one (`creature::saddle`; drawn on its back: a leather seat, a pommel, a strap and buckle round its
  chest; dropped when it dies), then a right-click (not sneaking) gets on; never without a saddle ✅. The rider's look
  turns it; W beats its fins up to cruising speed (twice its own ridden), S brakes, A and D steer to a side, Space
  climbs, sneak descends (getting off only near the ground); on the ground it walks. **Backing up** ✅: S slows it
  down, then, stopped, backs it up in the air, a little faster at each tick up to 0.12 blocks a tick ❓, level and
  facing the look (Space and sneak still lift and lower it); on the ground S backs it up as the vulture's. The special
  ability key (R) makes it breathe the dragon's breath ✅ (§2). The rider learns "Ride".

## 4. Breeding and eggs ✅

- **In love** ✅: its friend's chorus fruit (right-click) puts a grown, rested befriended one in love; two in love fly
  to each other and hover side by side (`Mate::flying`), and one lays an **egg** (`aether_maw:aether_maw_egg`), dropped
  beside it; both then rest 5 minutes ❓. A young one fed chorus fruit grows faster.
- **The incubator** ✅: the egg hatches in the library's incubator (common/SPECS.md §3.21), best hot, at **90** ✅ (out
  of 0 to 150), in 10 minutes ❓ there; its chick is the egg's owner's friend (or whoever hatched a wild one's).
- **A wild one's egg**: a wild one may drop one as it dies (the library's, 1 in 20).
- **The young** ✅: half size, growing up in 20 minutes ❓; it can't be saddled nor ridden and drops nothing.

## 5. Drops ❓

- **Chorus fruit** ❓: 1 to 3 `minecraft:chorus_fruit`, increased by Looting.
- **Ender pearl** ❓: 0 to 1 `minecraft:ender_pearl`, increased by Looting.
- **Its saddle**, when it wore one ✅; rarely its egg (§4).
- **No item of its own** for now ✅ (proposals in the open questions).

## 6. Bestiary

Uses `creature::bestiary` (common/SPECS.md §7):

- Its page: the biomes it was met in, its rarity (**rare**), drawn in the guide at a size that fits ❓; its egg's
  page (it hatches in the incubator).
- **Facts**: `chorus` (seen it eat chorus fruit), `bloom` (its three jaws opened: it fights back), `breath` (its
  dragon's breath), `befriend`, `ride`, `hatch`.

## Open questions

- **An item of its own** (none for now ✅): proposals, for later:
  - **Ribbon fin** (dropped, 0 to 1): with phantom membranes, crafts **ribbon wings**, a chestplate that slows a fall
    and lets its wearer glide a little (not an elytra: no rockets), or repairs an elytra.
  - **Glowing lure** (its lure's tip, rare drop): a light that hangs like a lantern, or bait that draws a wild one to
    whoever holds it (an easier befriending).
  - **Maw fang** (dropped, 1 to 2): crafts a short dagger that bites deeper into End creatures (endermen, shulkers).
  - **Aether scale** (shed now and then by a befriended one): crafts a saddle of its own that lets it carry a second
    rider.
- **Size, health, bite, speeds** (§2): to balance in game; the rider's seat's height.
- **Sounds**: pick CC0 recordings from freesound.org into `sources/sounds.toml`.
