# Seagulls: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): noisy gulls of beaches and
harbours that glide along the coast, bob on the waves, follow boats, and snatch food from careless hands. Fed fish,
one becomes a fishing companion that dives for fish and shows you where to cast.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Playable (0.1.0), played in game: the seagull on its coasts (soaring with the library's flight, landing on the shore or
the water, floating, walking, its calls), the food thief, following boats, snatching gliding flying fish (with the
Flying Fish), befriending with a raw fish, the friend's following, staying, plunge-dives and lucky spot, the feather and
the meat, the guide's page and facts, its own sounds.

- **The model** (`sources/models/seagull.bbmodel`, pictures in docs/models/): a white gull with a pale grey back and
  wings, black wing tips with white spots, a yellow hooked beak with a red spot, pale eyes and pink webbed feet. Its
  parts are named as the vulture's (`body`, `tail`, `neck`, `head`, `wing_*`, `wing_*_mid`, `wing_*_tip`, `leg_*`);
  built with its wings spread, folded along its back by the pose on the ground and the water, the black tips crossed
  over the tail.
- The library's side came with it: the vulture's flight (without riding) moved to the library (`creature::flight`,
  common/SPECS.md §6.1); a mod can add its creature as a hunter of another
  mod's prey (§3.7).
- Sunrise gives no hold on a player's fishing bobber (it is no entity a mod finds): its place is guessed from the
  cast (`player_fish`), about 6 blocks ahead along the player's look on the water (sunrise-org/sunrise#6100,
  docs/SUNRISE-ISSUES.md).

Coded, not yet tried in game: breeding, laying eggs that hatch in the library's incubator (§6).

## 1. Technical context

- **Mod id**: `seagulls` ✅. Entity `seagulls:seagull`, spawn egg `seagulls:seagull_spawn_egg`, items
  `creature:raw_bird` (the library's bird meat), `creature:cooked_bird` ✅ (§5).
- Uses from the library: model drawing and sounds (§3.1, §3.2), hitbox size (§3.4), monsters sparing it (§3.4), the
  creature guide's pages (§8), and, moved from the vulture with this mod (rule of two): **flight** (the glide, soaring
  in circles, landing; not riding, §7.1) and **taming and ownership** (§7.2, with the Sporelins).
- It copies the wandering trader (goals only), with a box of 0.6 × 0.6 blocks ✅. Its own sounds (the gull's cry,
  a laughing call) from freesound, CC0, cut by `cargo creature sounds`.

## 2. The seagull ✅

- A herring gull, about two thirds of a block long, wings about 2.5 blocks across. 8 health. Neutral: it never attacks.
- **Spawning** ✅: beaches, stony shores and snowy beaches, in flocks of 2 to 6. Wild ones despawn far from players.
  The coasts of oceans and rivers' mouths beyond the beaches ❓ (a biome modifier can't tell a coast from open water).
- **Life on the coast** ✅: it glides along the shore and soars in circles above it, the circle drifting along toward water each
  flight (the library's flight, so it keeps to the coast), lands on the water or its shore, on the sand, rocks, posts
  and roofs, walks about, and **floats on water**, bobbing on the waves (the library's floating seabirds,
  [common/SPECS.md](../../common/SPECS.md) §3.10). It calls often (a cry, a laughing call), louder when it takes off.
  At night the flock rests on the shore.
- **A food thief** ✅, its signature: a player holding food in their main hand within 12 blocks of a wild seagull
  tempts it; now and then (about one chance in 4 a minute) it swoops down and **snatches one** of it (cooked fish
  and bread above all) and flies off with it. Hit it and it drops the food. It also steals food lying on the ground,
  and a fish a fishing player just caught. A sneaking player, or food in the off hand, is left alone.
- **Follows boats** ✅: it follows a player in a boat at sea for a while, hovering behind them, waiting for a fish.
- **Hunts flying fish** ✅, when the Flying Fish mod is installed (no requirement either way): over the sea it swoops on a
  gliding flying fish within 16 blocks and snatches it in the air (the library's prey, common/SPECS.md §3.7;
  mods/flying_fish/SPECS.md §3).
- **Drops** ✅: 0 to 2 `minecraft:feather` and 1 raw bird meat (cooked when it burns), §5.

## 3. Befriending ✅

- **With fish** ✅: thrown raw cod or salmon (dropped near it, as the vulture's chicken), it eats; one chance in 4 it
  befriends the player who threw it (hearts).
- **Befriended** (the library's friends, common/SPECS.md §6.2): it follows its friend, flying above and landing near
  them, never steals from them, and stays or follows on right-click. The library's whistle (common/SPECS.md §3.19) tells it to sit, wander or follow: wandering, it soars
  along the coast as a wild one does (coded, not yet tried in game). Sitting on the ground, it settles onto its belly,
  its legs folded under it (common/SPECS.md §3.19's sitting pose); on the water it floats
  as ever. Named with a name tag. It never despawns.
- **It fishes for its friend** ✅: only while its friend is **fishing** (their bobber in the water) and it is following
  them (not told to stay), about **once a minute** it flies out over the water and **plunge-dives** like a real gull: a
  steep dive with its wings folded back, a splash, a moment under, then it climbs out with a fish in its beak and
  **drops it at its friend's feet** (a raw cod, rarely a salmon, more rarely a tropical fish; in the flying
  fish's oceans, sometimes a raw flying fish when the Flying Fish are installed). It never misses.
- **Circles over a lucky spot** ✅: when its friend is in a boat or fishing, it flies ahead and **circles over a spot
  of water** within 16 blocks, calling: fishing there (the bobber within 4 blocks under it) is luckier, as one level
  of Luck of the Sea: what fishing brings up there is never junk (a junk catch is a cod instead, through the
  `item_fished` hook, which can't change the luck itself). It moves to a new spot every 3 to 5 minutes.

## 4. Bestiary page ✅

The biomes met in, and the facts: "Thief" (had food stolen by one), "Fish" (befriended with fish), "Catch" (brought a
fish), "Spot" (fished over its lucky spot), "Boat" (followed your boat).

## 5. Items ✅

- **Raw seagull** and **cooked bird meat** (`creature:raw_bird`, `creature:cooked_bird`): ordinary meat like the
  vulture's, as a chicken's (their item templates: raw 2 hunger with a chance of Hunger, cooked 6), cooked in a furnace, a smoker or on a campfire.

## 6. Breeding ✅ (coded, not yet tried in game)

Seagulls breed as the series' egg layers do, laying an egg that hatches in the library's **incubator**
([common/SPECS.md](../../common/SPECS.md) §3.21):

- **In love** ✅: only two **befriended** seagulls, fed a raw fish (cod or salmon) by their friend (right-click), fall in
  love, go to each other, and one lays an **egg**; both then wait 5 minutes. Two wild ones never breed ✅.
- **A wild one's egg** ✅: a wild seagull has a low chance to drop an egg when it dies (the library's, 1 in 20 ❓).
- **The egg** ✅ (`seagulls:seagull_egg`): an item carrying its owner (the parents' friend; none for a wild one's) and
  the stats its chick inherits; dropped beside the mother when laid ❓. It hatches only in an incubator ✅, fastest at its
  warmth (**40** ❓, out of the incubator's 0 to 150), in 10 minutes ❓ there, slower the farther from it, and breaks if
  left too long far from it (the library's rules). Its look: olive, speckled dark ❓.
- **The chick** ❓: hatched beside the incubator, a young seagull befriended to the egg's owner (or to whoever put a wild
  one's egg in), half size, growing up in 20 minutes. Its look: the adult model at half size, or a chick model of its
  own (the author's to make) ❓.

## 7. Out of scope for v1

- Riding (too small), nests on cliffs, other gulls (black-headed gull, albatross).

## 8. Open questions

- ~~Q1: The food thief?~~ One chance in 4 a minute, one item, sneaking players left alone (§2).
- ~~Q2: Befriending?~~ Thrown raw fish, one chance in 4 (§3).
- ~~Q3: What a befriended one does?~~ It plunge-dives for fish and brings them back, and circles over a lucky fishing
  spot (§3).
- ~~Q4: Its drops?~~ Seagull feathers and seagull meat (§5).
