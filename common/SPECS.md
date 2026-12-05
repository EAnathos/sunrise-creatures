# Sunrise Creatures: library specification

The mandatory library of the Sunrise Creatures series ([docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)): the systems
several creature mods share, and the series' single creative tab. It adds no creature of its own.

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Everything below works and was tested in game, single player, unless said otherwise.

- **The library itself**: one native package (`creature.smod`: its content and the crate `mod-creature`) that every mod
  reaches as the `creature` crate (`[dependencies] creature = "^0.3"`).
- **Model drawing** (§3.1), **mob sounds** (§3.2), **the creative tab** (§3.3), **monsters sparing our creatures**
  (§3.4), **the small fliers' flight and spawning** (§3.5, by day, at night or at any hour) and **friends** (§6.2, the
  Fairies', the seagulls' and the vulture's owner).
- **The big fliers' flight** (§3.14, `creature::flight`): the vulture's flight and soaring, moved here with the Seagulls;
  the Vulture runs on it (tested in game: soaring, gliding down, ridden flight), and the seagull.
- **The small crawlers' crawl** (§3.6, `creature::crawl`): the worm's ground crawl, now a library goal the next ground
  creatures share; Worms runs on it (tested in game, its behaviour unchanged). **Creeping** (§3.16, `creature::creep`):
  a crawl moved by hand that climbs, for the Ladybugs and the Phasmids, and the Dung Beetles' that doesn't.
- **Glass jar and territories** (§4): catching, releasing, settling on a flower patch or in a garden, the jar on
  display (spared by blasts and pistons), and the tree (the Phasmids) and pasture (the Dung Beetles) rules; a jar
  holding each catchable creature in the creative tab. The jar's absence from the creative tab and recipe when no jar mod is
  installed, and the catch/release/display/name/TNT/piston behavior, are confirmed. The **sand** rule (§4.2, for
  Scorpions) is coded but not yet exercised in game.
- **Colours and patterns** (§5), used by the butterflies.
- **Glowing creatures' lights** (§3.11, `creature::glow`): the fireflies', the fairies' and the storm spirits' lights,
  sharing the game's 8.
- **Fighting back** (§3.12, `creature::anger`): the scorpions and the storm spirits.
- **Water creatures** (§3.10, `creature::aquatic`), **touches** (§3.13, `creature::touch`) and **hunters** (§3.7,
  `creature::prey`, the sea turtles, the dolphins and the seagulls; chickens: the ladybugs and the dung beetles): the jellyfish and
  the flying fish (and the storm spirits' touch). How much water is over a point (`aquatic::water_over`): the
  jellyfish's and the flying fish's depth, the seagull's surface.
- **Food on the ground** (§3.15, `creature::food`): the vulture's meat, the seagull's fish and stolen food.
- **Mob helpers** (`creature::mob`): `ours` (muted, own box, own goals, spared), `resize`, `Muted`, `despawn_far` (small
  wild creatures far from players, as vanilla's ambient mobs), `nearest_player`, `player_of`, `give_effect` (an effect
  on a mob or a player; `give_effect_level` at a level above the first: the ladybugs' Luck II), `is_boat` (a boat or a raft: the jellyfish, the flying fish, the seagull), `nearest` and `nearest_monster` (the nearest
  entity a mod picks within a range: the auk's foxes and wolves, the monsters the toucan and the blackbird flee). Particles:
  `particles::puff` (a puff of particles around a point); friends: `friend::sign` (hearts or smoke after a try to
  befriend: the fairies, the seagull), `friend::try_befriend` (a thrown food eaten, one time in so many: the seagull,
  the toucan, the auk, the blackbird), `friend::right_click` (a friend's right-click tells it to sit or follow, a name
  tag names it, never the trading screen: the seagull, the auk, the blackbird).
- **Body helpers** (`creature::body`): `distance`, `flat_distance` (across, heights left out: the seagull, the dung
  beetle), `turned` and `unit` (a heading turned, made a unit: the flying fish, the dung beetle), `Rand::between` (a
  number of ticks in a range).
- **The item in hand** (`creature::hand`): items whose right-click only the server's hooks handle (the jar, the guide,
  the mods' throwables) skip the off hand's turn, `use_one` uses one up, `stack` makes a stack of an item by its id.
- **Creature guide book and bestiary** (§7).
- **Floating seabirds** (§3.10, `creature::floating`: the seagull's floating, moved here for the Auk) and **perching
  birds** (§3.5, `creature::perch`: the toucan's, moved here for the Blackbirds), seen in game with the Auk and the
  Blackbirds.
- Tried in game: the **wall climber** (§3.16) for the Gecko, **the incubator** (§3.21: its screen, fuel, temperature,
  an egg hatching and one breaking), the **sitting poses** (§3.19), the **special ability key** (§3.20) and the guide's
  **sort** (§7). Coded, not yet tried in game: the hunters that spare a settled prey (§3.7, `Hunter::wild_only`),
  **laying** (§6.3) for the Gecko, **the whistle** (§3.19, the friends' three modes: sitting, wandering, following)
  and the book's **Hide creatures not met** setting (§7).

Limits: single player only (the drawing reads render state from statics, kept on the server's side); the systems of §6
stay in the vulture until a second mod needs them, except friends (§6.2) and the flight (§6.1).

## 1. Role and rules ✅

- Every mod of the series **requires** the library; the library depends on no mod.
- A system belongs here when **two or more mods use it or are specified to use it** (the rule of two), or when it ties
  the series together (the tab). Otherwise it stays in its mod until a second mod needs it.
- The library holds **mechanisms**, the mods hold **species**: no entity type in `creature:`. A mod gives the library its
  species and numbers (registration at start, or parameters).
- A library feature that only makes sense with some mods is **switched on by them** (registration, conditional recipe),
  e.g. the glass jar (§4). The same goes for optional content between mods: a recipe that uses another mod's item when
  it is installed and a vanilla item otherwise is two conditional recipes, never a requirement.
- A system moved here keeps working for the mod it came from, in the same commit.

## 2. Technical context

- **Mod id / namespace**: `creature`. Name: "Sunrise Creatures".
- **Its code**: the crate `mod-creature` (`#[mod_api::sunrise_mod]` on its `Hooks`), which the mods reach as the
  `creature` crate. The game runs its hooks before theirs (dependency order), so a mod registers its species from its
  own `register` hook. It publishes functions, types and statics; shared state is behind `Mutex`es.
- **Its content**: the series' tab, shared blocks and items (`creature:glass_jar`, `creature:guide`, the jar blocks), their recipes
  (conditional when a feature depends on a mod), textures and translations (`en_us`, `fr_fr`).
- **Pinned** to the series' Sunrise revision (docs/SUNRISE-ISSUES.md). Version `0.3.4`; a breaking API change bumps
  the minor version while in `0.x`, and the mods' `[dependencies] creature` with it.

## 3. Systems in place

### 3.1 Model drawing (`creature::model`) ✅

- `Part` / `Cube`: a Blockbench model as data. `cargo creature model <mod> [model]` converts
  `mods/<mod>/assets/models/<model>.bbmodel` into a `pub static <MODEL>: Part` in the mod's crate.
- `draw(host, draw, part, texture, pose)`: draws the tree with the mod's texture; `pose(group)` gives each group's
  animation for the frame. Called from the mod's `mob_submit` hook, which then cancels the template's model.
- `living_pose` (turned, scaled, tipped over as it dies) and `living_pose_upright` (without the tip, for a death pose
  of its own).
- `draw_layer` (every cube grown: a layer drawn over the model), `draw_attached` (a callback after each group, in its
  posed space: what a creature holds follows its hand, the Magma Golem's glob).
- Users: every mob of the series.

### 3.2 Mob sounds (`creature::sounds`) ✅

- Our mobs copy a vanilla mob whose sounds they must not play, and the game prefixes a mob's sounds with `minecraft:`. The mod
  mutes its mob and the library plays the mod's own sounds with `Host::play_sound`.
- `queue(mob, sound, volume, pitch)` from goals; `tick_post(host, event, voice, source)` from the mod's
  `entity_tick_post`: plays the queue, and the `Voice`'s hurt and death sounds by watching the mob's health.
  `play_queued(host, mob, source)` plays only the queue (a mob without a `Voice`).
- Users: every mob of the series.

### 3.3 Creative tab ✅

- One tab, "Sunrise Creatures" (`itemGroup.creature`), generated from the modules' `module.toml`
  (docs/ARCHITECTURE.md §4). Order ✅: every spawn egg first, then the library's items, then each mod's other items;
  mods in alphabetical order, each one's items in its own order.
- Icon ✅: the creature guide book (`creature:guide`, §7).
- The glass jar is **hidden when no mod uses it** ✅ (none of the eight jar mods of §4 installed): not in the tab,
  not craftable. A tab file can't be conditional, so the library's native half takes it out of the tab
  (`build_creative_mode_tab_contents`). With a jar mod, a **jar holding each creature it catches** ✅ follows the empty
  jar in the tab (in its usual look), so a creative player can display them or let them out.

### 3.4 Monsters leave our creatures alone (`creature::mob`) ✅

- Our mobs copy the wandering trader, which zombies, husks and illagers hunt. The library's `living_change_target`
  cancels a mob's change of target onto one of our creatures (and the blow its tick dealt with it): `mob::spared`
  (tested with zombies).
- `mob::ours(mob, width, height, eye)` from the mod's `register_goals`: muted, its own box, its template's goals cleared,
  and spared. Users: every mob of the series.
- `mob::resize(mob, width, height, eye)`: a mod mob's size other than its template's (`ours` calls it), from tiny
  (butterflies, worms) to big (the cyclops).

### 3.5 Small fliers (`creature::flutter`) ✅

The flight of butterflies, moths, fireflies and fairies: short erratic flights and landing (on flowers), resting, out
by day, by night or at any hour but in the rain. A mod gives a `Kind` (its `Hours`, speed, height, flight and rest lengths, drawn to light, landing on
flowers, an optional take-off sound played at each take-off) and calls `register` (size, muted, the flight goal) and
`tick_post` (territory, despawning far from players); what the library keeps of one is dropped when it leaves the
level (`creature::state`). `steer` flies one toward a point (a fairy following its friend).

**Spawning** ✅ (`spawns`): the game's natural spawning adds creatures only every 400 ticks, under a cap the farm animals
fill, so small fliers would only appear with new chunks and be gone once their players left. A mod registers a
`Spawning` (kind, biomes, group size, cap near a player, chance); every 10 s, for each player, one chance in its
`chance` while fewer than its `cap` are within 48 blocks, a group comes out 16 to 40 blocks away over the ground, in one
of its biomes, at its hours. Wild ones far from players despawn, so they come and go as bats do. Users: Butterflies
(butterflies, moths), Fireflies, Fairies, and the **Phasmids** ✅, whose groups are placed **on the top of leaves**
instead of over the ground (`spawns_on_leaves`, mods/phasmids/SPECS.md §3), and the **Dung Beetles** ✅, on grass, dirt
or coarse dirt, or sand next to grass (`spawns_on`, the blocks a mod's function accepts, mods/dung_beetles/SPECS.md §2),
and the **Sporelins** ✅, on their soil in the dark (mods/sporelins/SPECS.md §2), and the **Toucan** ✅, on leaves with two
open blocks over them (`spawns_on`, flying its own way: mods/toucan/SPECS.md §2); **Ladybugs** ✅ (their short flights
and spawning, mods/ladybugs/SPECS.md §3). A kind of given blocks comes out on the highest of them in the column with
air over it, under leaves too: a sporelin on the soil under a dark forest's canopy, a phasmid on the canopy's top.

**Perching birds** ✅ (`creature::perch`): small birds that hop about where they perch and flit between trees, moved
from the Toucan for the Blackbirds. A mod gives a `Perching` (its wings, its rest after a flight, how often and how far
it flits, how far it flees and how near a walking, sneaking or sprinting player frightens a wild one, its hops, which
blocks it likes to perch on) and puts its behaviours among its own: `Flee` (from players, or from what the mod finds:
monsters), `Eat` (food on the ground the mod finds, taken by the mod once reached), `Flit` (a short flight to a perch
it likes, or down when it finds itself falling or in water), `Hop`, and a `Trip` to a spot of its own (the blackbird's
worm); its passive behaviour calls `upkeep` (no fall damage, its rest). Users: the **Toucan** (leaves,
mods/toucan/SPECS.md §2) and the **Blackbirds** (leaves, logs and fences, mods/blackbirds/SPECS.md §2). Both spawn with
`spawns_on` and fly with `creature::flight`.

### 3.6 Small crawlers (`creature::crawl`) ✅

The slow crawl on the ground of worms, scorpions and the other ground creatures: the worm's `Crawl` goal moved here as
`creature::crawl::Crawl`, driven by a `Cfg` (speed, how long a crawl and a pause last, how far a wild one wanders, how
its settled area is found, a pause hook for the worm's dig). A wild one crawls around where it first crawled; a settled
one crawls only over its area (its mod's territory rule). Users: **Worms** (in place), **Scorpions**
(mods/scorpions/SPECS.md §3); the crawl of the **Phasmids**, the **Ladybugs** and the **Dung Beetles** is creeping
(§3.16).

### 3.7 Hunters eat small creatures (`creature::prey`) ✅

A hunter that sees one of its prey within its range goes over and eats it: the creature is gone (no drop), wild or
settled. A mod registers its kinds as prey of a hunter, a vanilla mob or **another mod's** (by its entity id): a hunter
whose mod is not installed is skipped, so neither mod requires the other. Not on creatures in a jar, on display or in a
bucket. A mod can also add its creature as a hunter of another mod's prey (`add_hunter`: the seagull, of the flying
fish) ✅; the prey's fact and its mod's `when_caught` stay for its own hunters. A hunter of the series' mods is not
walked to its prey: it goes for it itself (its flight), asking which one is its own (`quarry`) ✅.

- **Chickens** peck small creatures within 6 blocks, so a player keeps chickens out of a garden or a pasture. Users:
  **Worms**, **Dung Beetles** ✅ (mods/dung_beetles/SPECS.md §2), **Ladybugs** ✅ (mods/ladybugs/SPECS.md §3).
- **Sea turtles** swim to jellyfish within 8 blocks and eat them ✅ (the hunter sent with `MobRef::move_to`). User:
  **Jellyfish** (mods/jellyfish/SPECS.md §3).
- **Dolphins** chase flying fish within 12 blocks and eat them ✅; the fish flee by gliding. User: **Flying Fish**
  (mods/flying_fish/SPECS.md §3).
- After a catch, the prey's mod may do something to the hunter (`prey::when_caught`, given its id) ✅: the flying fish's
  dolphin is fed, as by a player.
- **Seagulls** (a mod's hunter, `add_hunter`) swoop on gliding flying fish within 16 blocks and snatch them in the air,
  when both mods are installed ✅. Users: **Flying Fish** and **Seagulls** (mods/seagulls/SPECS.md §2).
- **Wild only** ✅ (`Hunter::wild_only`): a hunter that spares a settled prey. The **Blackbirds** hunt wild earthworms
  within 8 blocks and spare a garden's (mods/blackbirds/SPECS.md §2), when Worms is installed.
- **Cats and foxes** hunt wild blackbirds, **foxes and wolves** wild auks ✅ (mods/blackbirds/SPECS.md §2,
  mods/auk/SPECS.md §2).

**Our creatures hunting vanilla animals** ✅ (`creature::hunt`, moved from the Crocodile for the Snow Leopard): a wild,
grown creature with no target, hungry, takes the nearest of its prey within its range as its target (`anger`, §3.12:
its mod's behaviour goes for it, the crocodile's bite, the snow leopard's stalk and pounce); a catch keeps it fed a
while (`Hunting::fed_for`), and it hunts again once hungry. Users: **Crocodile**, **Snow Leopard** (coded, not yet tried
in game).

### 3.8 Feathers ✅

Creatures use `minecraft:feather` for their drops. Recipes use vanilla feathers directly; the library needs no feather
items, tags or recipes of its own.

### 3.9 Thrown things (`creature::projectile`) ✅

A projectile is a mob of its mod (a copy of the wandering trader that can't be hurt, its own box and drawing),
launched with a velocity and flown with its own gravity until it reaches its target, lands, hits a wall or flies too
long; the mod reads how it ended and does what its projectile does there. One with no target finds what its box meets
on its own (`hits`). Users: **Cyclops** (its boulder, `cyclops:boulder`, hurled at a target on an arc, which tears up
the blocks where it lands) and **Scorpions** (the thrown scorpion dagger, mods/scorpions/SPECS.md §5); the **Magma
Golem** for its magma glob (mods/magma_golem/SPECS.md §2).

### 3.10 Water creatures (`creature::aquatic`) ✅

The life in water of jellyfish and flying fish, which copy the land-living wandering trader:

- **Breathing**: they never drown (the library's `living_breathe`); they lose the template's Float goal (`mob`), which
  would carry them to the surface.
- **In water** they float (no gravity), their mod's behaviours moving them. **Beached**, they fall, flop now and then
  and dry out after the mod's delay (a point of `minecraft:dry_out` damage a second), dropping as usual.
- **The bucket**: a water bucket used on one catches it into the mod's bucket item (`Bucket`, its look and name kept as
  in the glass jar's item data), which lets it out in water on the block face clicked and gives the empty bucket back (a bucket with no creature in it,
  from the creative tab, lets out one of its mod's kind);
  one let out is tagged `creature.kept` and never despawns (`mob::despawn_far`).
- **Spawning** (`spawns`): groups under the surface of their biomes' water, out of sight of the players, under a cap.

A mod gives its kind, its bucket item and its drying delay (`Aquatic`), and how it spawns (`Spawning`: a kind with looks
spawns in groups of one look, rolled once for the group's biome). Users:
**Jellyfish** (mods/jellyfish/SPECS.md §3, §5) and **Flying Fish** (mods/flying_fish/SPECS.md §3, §5).

- **Floating seabirds** ✅ (`creature::floating`): air-breathing birds that sit on the water, the seagull
  ([seagulls/SPECS.md](../mods/seagulls/SPECS.md) §2, its own code until the Auk) and the
  [auk](../mods/auk/SPECS.md) §2. The library holds a bird at the surface (no sinking, `hold`), bobs it with the waves,
  lets it drift and turn now and then (the `Float` behaviour) and paddles it where its mod's behaviour means to go
  (`paddle`); a mod gives how deep it sits, the bob's height and pace, its drift and turns and its paddling speed
  (`Floating`), and draws its own pose on the water. It gives no breathing, bucket or drying out: a bird that leaves the
  water walks on land. The seagull's look and coasts are unchanged (its values are the defaults).
  **Between land and water** ✅ (the auk's, moved here for the Crocodile, which never left the water): one that lives
  on both counts its time on the water every tick (`keep`, which also gives it its weight back on land), makes for the
  nearest shore after its stay or when its mod says (the `Ashore` behaviour: paddling there, a hop up onto the bank),
  and now and then walks back into water deep enough (`ToWater`); `find` picks a place around it, on land (`land`) or
  on open water (`water`, `deep`). The auk goes ashore at night or after its while at sea, and to sea by day; the
  crocodile goes ashore to bask after 1 to 3 minutes in the water, and back in now and then (coded, not yet tried in
  game).

### 3.11 Lights of glowing creatures (`creature::glow`) ✅

A soft coloured light around a glowing creature, seen only (it lights nothing in the world). The game draws at most 8
such lights from every mod together, within 32 blocks of the player: the library hands them out, to the creatures
nearest a player. A mod gives each creature's light (colour, reach, strength, height, whether it shines now) from its
server tick. Users: **Fireflies** (the lit lanterns), **Fairies** (their night light, wider around one following its
friend), **Storm Spirits** and **Jellyfish** (the glow jelly).

### 3.12 Fighting back (`creature::anger`) ✅

A creature of a kind that fights back, hit, takes whoever hit it as its target (the library's damage hook notes them),
until it lets them go: dead, gone from its level, a creative player or out of the mod's reach. The mod's own behaviour
does the fighting, from `pursued`. Users: **Scorpions** (a pinch or a sting) and **Storm Spirits** (a dash and a
shock).

### 3.13 Touches (`creature::touch`) ✅

What touches a creature is hurt by it, at most once every so many ticks each while it stays in touch (`due`), the mod
doing its own harm: **Storm Spirits** (a zap) and **Jellyfish** (its kind's sting).

### 3.14 Big fliers (`creature::flight`) ✅

The flight of the vulture and the seagull, moved from the vulture with the Seagulls (§6.1). `Flight` is flown like a
plane: always along its heading, turning toward the wanted one (banking), nosing up or down toward the wanted pitch,
trading speed for height like a glider, hovering on beating wings for a strike or a snatch (`hover`); it is steered each
tick by `Controls` (a rider's keys, or the creature's own behaviour), or flown to a place (`fly_to`: heading for it,
climbing or diving to its height, beating its wings when below it or slow; the seagull's, moved here for the
Aether-Maw). What differs between fliers is their `Wings`
(cruising and diving speeds, wing-beat and take-off sounds, their own pace). `Follow` follows its friend (the
library's friends, §6.2) as a `Following` says: flying to them past some distance, landing near them (on the water for
one that floats), coming to them when far, when the mod lets it. `Soar` is soaring on its own, as a
`Soaring` says: a take-off now and then, a climb (given up after 10 s held down, under leaves say), circling (its
circle drifting along a random way for a roaming flier, the seagull: `Soar::roaming`; toward water for one that
floats), then a glide down onto a high perch near it, one of those within a block of the highest at random
(`landing_spot`, its `perch` rule; over a flat sea, any way); one that floats lands only on the water or within 4
blocks of it when there is water around, so a seagull keeps to the coast.
`Ridden` is the ridden flight (§6.1), moved from the vulture for the Aether-Maw.
Users: **Vulture**, **Seagulls**, **Toucan** (its short flights between the trees on
`hover` alone, and `Follow`: mods/toucan/SPECS.md §2, §3), **Aether-Maw** (always in the air: its own gliding on
`Flight`, `hover` and `fly_to` to eat, graze and fight, and the ridden flight: mods/aether_maw/SPECS.md §2, §3).

### 3.15 Food on the ground (`creature::food`) ✅

A creature's tick looks for the nearest item it wants lying near it (`nearest`: its entity, where it is, its id and
who threw it, for a thrown food that may befriend), its behaviour goes to it, and its tick eats one of the stack
(`take_one`). Users: **Vulture** (raw meat, a thrown raw chicken may tame it), **Seagulls** (fish and food, a thrown
raw fish may befriend it), **Toucan** (a melon slice, a thrown one may tame it).

### 3.16 Creeping (`creature::creep`) ✅

A small creature crawling by hand over the tops of blocks and up their sides, as a beetle or a stick insect does. Unlike
the small crawlers' goal (§3.6, walked by the engine's path finding), it moves itself, so it climbs, and it runs among a
creature's behaviours (a small flier's crawl between its flights). A mod gives a `Creeping` (speeds on a top and up a
side, crawl and pause lengths, how far around it creeps with no area, its area of block tops, when it may, a sound it now and then makes as it moves) and adds
`Creep::new(&HOW)` to its behaviours. A crawl picks a top of its area (or a point around it), creeps straight toward it,
and climbs while its target is above: up the block in its way, or, under its target, up any side next to it (a trunk),
through leaves as an insect goes through foliage; a solid ceiling ends the crawl. While it pauses it claims nothing.
A creature that doesn't climb (a `climb` of 0) gives up at a wall. `too_tall` says a block is taller than a step (a
fence, a wall, a gate): the dung beetle's roll and the sporelin's run turn aside at it. `passable` (`open_block`) lets a creature
through what has no collision or is a sliver on the ground (grass, flowers, leaf litter, carpets, petals, a snow layer,
saplings, buttons, rails): walked over, never climbed.

A **tree climber** (`Creep::climber`, the Phasmids) holds on to the bark it is on (a log, leaves), with nothing solid
under its feet, when it pauses or keeps still, its belly to the bark and its middle 0.3 block from it, instead of dropping; under a target more than a block and
a half above it with nothing to climb beside it, it first goes to the nearest log within 4 blocks. While it clings its
renderer draws it upright, head up (`creep::clinging`); broken bark lets it fall. Users: **Ladybugs** (between
flowers), **Phasmids** (over the canopy and up the trunks, clinging), **Dung Beetles** (about their pasture, no
climbing).

A **wall climber** (`Creep::wall_climber`, the [Gecko](../mods/gecko/SPECS.md), its gap from the wall given): holds on
to **any solid side** (stone, wood, sandstone; not a liquid), not only bark, and goes **under ceilings** upside down: one
crawl in three goes up a wall to a spot on it, one in three up into the corner of a wall and a ceiling and on across the
ceiling (up to 4 blocks out). A block in its way it climbs and steps onto, as a phasmid does; it climbs only the wall
straight ahead, and that same one up to its top, its feet level with it, before it steps onto it; it keeps still on a
wall only where the wall reaches up its whole body (about twice its gap), its crawl ending near a wall's top stepping
it onto it; never rising into the air. `clinging`, `side` and `on_ceiling` tell its renderer how to turn it; `let_go_body` takes
it down for a behaviour that walks it. Coded, not yet tried in game.

### 3.17 Where the crosshair finds a creature (`creature::pick`) ✅

A creature whose parts reach out of its box (the Magma Golem's arms and fists) is hit where it is drawn. A mod gives its
outline (`Outline`: how far it reaches to its sides, before and behind it, how high) from its `register`
(`pick::outline`); the library's `client_pick` tries the outline, turned with the creature, along the player's look,
and picks the creature where the look meets it first within the player's reach, unless a block or another entity is
nearer. A client knows only the template's box, scaled (sunrise-org/sunrise#1134); with that fixed, a box is still as
wide before a creature as to its sides. The server checks the blow against its box with vanilla's 3 blocks of leeway,
so an outline stays within 3 blocks of the box. Users: the Magma Golem.

The creature the player rides is never picked, by its outline or by the game: the rider's eyes are in its box (the
template's, as the client knows it), so the game would pick it and a right-click would go to it (the vulture taking it
for "get on" or "sit") rather than to the item in hand; the block behind it is picked instead (coded, not yet tried in game).

### 3.18 A creature's own stats (`creature::stats`) ✅

Each creature of a kind with stats rolls its maximum health and its pace (a share of its kind's speed) within its
kind's ranges (`Ranges`) the first time it is seen, keeps them all its life, saved on it (`creature:stats`), hidden
from players; a baby's are each the average of both parents' and a fresh roll's (`inherit`), as a horse's. A mod calls
`stats::tick` from its creature's tick: the first time, its stats are read, or taken from an older save of the mod's
(`legacy`), or rolled, then applied: its maximum health, and its walking speed for a kind whose pace sets it (`walk`).
Users: the Vulture (its pace is its flight speed's; its stats were in `vulture:state` before, moved over once), the
Elephant (its walking speed's).

### 3.19 The whistle (`creature::whistle`) ✅

After Ark's whistle: a key (`key.creature.whistle`, G by default, §3.20) that tells the
player's friends (§6.2) what to do. Each friend is **sitting** (it stays put), **wandering** (it goes about as a wild one
of its kind would, unafraid of players; a walker within some blocks of where it was told) or **following** its friend.

- **A tap** whistles at the friend the player looks at (the nearest to their look within 32 blocks, a block off it
  and a little more far away, walls ignored): it goes on to the next of what its kind answers (sitting, wandering,
  following, and round again).
- **Held** a quarter of a second, it opens a wheel (the library's screen): six slices, sit / wander / follow for the
  friend looked at ("One", on the right) and for every friend of the player's within 32 blocks ("All", on the left),
  following at the top. Letting go of the key, or a click, gives the slice under the cursor; the middle, or Escape,
  gives nothing. A slice the creature looked at can't do is left out.
- The order goes to the server (`creature:whistle` payload), which checks each friend is the player's and of a kind
  that answers, tells it, plays a flute note and puts a note over each one that heard, and says over the hotbar what
  it does now ("Toucan follows you", "3 of your creatures sit and stay", "None of your creatures in sight").
- Each mod says what its kind answers from its `register` (`whistle::answers(kind, &Whistle)`): `Whistle::DEFAULT`
  answers all three; a kind that can't follow leaves `Mode::Following` out. A mod that keeps the mode in a state of its
  own too (the vulture's sitting) gives `told`, called before the friend is told.
- The friend's mode is saved with it (`creature:friend`, `Wandering` beside `Staying`). Wandering is staying to a mod
  built before it (`Friend::staying`): such a creature sits rather than wander, and answers nothing (it isn't
  registered).
- Users: the Fairies, the Vulture, the Seagulls, the Sporelins, the Elephant, the Toucan. Coded, not yet tried in game.
- **A sitting pose** ✅ (the series' rule): every creature that can be befriended and told to sit is drawn sitting
  while it sits, eased into it and out of it, not merely standing still. Only a creature that can't sit is spared (a
  butterfly; a creature always in the air). A flier that can land does: the Fairies, told to stay, float down and sit
  on the ground. Done and tried in game: the Vulture, the Toucan, the Blackbirds, the Elephant (on its
  haunches, tilted back about its hips), the Auk and the Seagulls (on their bellies, legs folded under; on the water
  they float), the Gecko (its front raised), the Sporelins and the Fairies (sitting on the ground, legs out in
  front). The easing is the library's (`creature::model::Ease`, its `sit`; `friend::sits`).

### 3.20 The series' keys (`creature::keys`) ✅

Controls lists a native mod's keys under the mod's own title (Sunrise's, with its version: "Sunrise Creatures 0.4.5"),
then under each category the mod gives. So that the series' keys show together, the library registers them all, with
no category: the whistle (G, §3.19) always, and **Special ability** (R) when a mod with a ridden ability is loaded (the
Vulture, the Elephant: `RegistrationContext::mods`). A key moved there loses the player's binding from before (back to
its default). Sunrise's title can't be left out.

**Special ability** ✅ (`creature::ride`): one key for what the creature a player rides does on demand, in place of a
key per mod (the Vulture's "Talons" key before). The library hears it on the client, sends it to the server (the
`creature:ability` payload) and keeps each player's last press for half a second; the ridden creature's behaviour takes
it (`ride::ability(player)`), so a press moves only the sender's own mount. Users: the **Vulture** (its talons catch
and release, mods/vulture/SPECS.md §6.4), the **Elephant** (its charge forward, mods/elephant/SPECS.md §3). Coded, not
yet tried in game.

### 3.21 Eggs and the incubator (`creature::incubator`)

Creatures that lay eggs (the library's laying, `growth`, §6.3): the **Gecko** ✅, and the series' birds, the **Toucan**,
the **Seagulls**, the **Auk**, the **Blackbirds** and the **Vulture**, the **Crocodile** and the **Aether-Maw** (each
spec's Breeding section; coded, not yet tried in game). A bird's breeding names its egg item (`Breeding::egg`): the pair drops it beside the mother, carrying its owner
and its chick's stats (`growth::egg_stack`), and a wild one drops one as it dies, one time in 20 (`growth::wild_egg`);
its friend feeds it its love food on a right-click (`growth::feed`); its chick hatches at half size and grows up. A
kind of two sexes says which two may pair (`Breeding::pairs`: the blackbird's male and female). Their eggs hatch only in the
**incubator**, a machine the player runs: its temperature set, fuel burnt, each egg hatching fastest at its own
temperature and breaking if left too long at a wrong one.

**Eggs** ✅

- **Who lays**: only two **befriended** creatures of a kind, fed their food by their friend, breed: one lays an egg ✅.
  Two wild ones never do ✅. A **wild** one has a low chance to drop an egg when it dies ✅ (1 in 20 ❓, none from a
  young one).
- **The egg** ✅: an item of its mod (`<mod>:<creature>_egg`), carrying in its item data (`minecraft:custom_data`, as
  the glass jar's) its owner, if it has one (the parents' friend for a laid egg; none for a wild one's), and the stats
  its chick inherits. A laid egg drops beside the mother as an item ❓ (the Gecko's egg entity on the ground goes:
  mods/gecko/SPECS.md §3). It never hatches outside an incubator ✅.
- **Its temperature** ✅: each kind's egg has its own (its mod gives it, `Egg::warmth`, 0 to 150), and its time to
  hatch at that warmth (`Egg::hatch`). Proposed ❓: gecko 30, auk 25, seagull 40, vulture 45, crocodile 45, blackbird
  50, toucan 60, Aether-Maw 90 ✅; 10 minutes (12 000 ticks) each.
- A mod registers its egg (`incubator::register(&Egg { item, breeding, warmth, hatch, fact })`, from its `register`):
  its item, its creature's breeding (the young one it hatches into), its warmth, its time and the bestiary fact a
  hatching teaches. Done: the Gecko's (30 degrees, 10 minutes).

**The incubator** (`creature:incubator`) ✅

- **A machine**: a block with a block entity (its state saved on it), opened with a right-click into its screen.
  **Active only when a mod lays eggs**, like the glass jar (§4): with no egg registered, the creative tab leaves it out,
  and its recipe (conditional, `mod_loaded` gecko, toucan, seagulls, auk or blackbirds) isn't there. Broken, it drops
  itself, its egg and its fuel (the game spills a container's slots). Coded: the block (copying smooth stone, mined
  with a pickaxe, unmoved by pistons), its item, model, recipe, loot (itself), its place in the tab, its block entity
  (`creature:incubator`, its state saved in it), its menu and screen, heat and hatching. Tried in game: its
  screen, its slots, the fuel burning, an egg hatching and one breaking.
- **Its look** ✅ (its model done): a grey cabinet of smooth stone (9/16 of a block) whose front is a machine's: a
  dark control panel with a glowing heating window, a small green temperature display over it, a dial and a red
  light; on top, an iron rim and a rectangular cover of light blue glass (15/16 of a block in all) over the hay, where
  the egg in it is seen standing (drawn by its block entity: a small rounded egg coloured as its item). Turned to face
  the player who places it ❓ (its front is north for now). Lit while it burns (the heating window glowing brighter, a
  little smoke) ❓. The game's own textures for now (its own ❓).
- **Recipe** ✅ (done): glass over iron, a hay bale and a furnace (`GGG / IHI / IFI`).
- **Temperature** ✅: set from **0 to 150** in its screen, where a **gauge** ✅ shows it as marks from blue (cold) to
  red (hot), lit up to its real temperature, the setting marked on it. Its real temperature climbs toward the setting while it
  burns fuel, and falls back toward its surroundings' (20 ❓) when the fuel is out or the setting is under it: 1 degree
  a second ❓ each way. A new incubator is set to 0 (off).
- **Fuel** ✅: the furnace's (coal, charcoal, wood, a lava bucket, blaze rods...: each lasting what it lasts in a
  furnace). **The hotter, the faster it burns** ✅: at setting `T`, a fuel lasts its furnace time × 100 / `T` ❓ (as long
  as in a furnace at 100, half as long at 200, never burnt at or under the surroundings' 20). A lava bucket leaves its
  empty bucket.
- **Hatching** ✅: an egg in it grows toward hatching each tick at a rate set by how near its real temperature is to the
  egg's own: full speed at it, **slower the farther** ✅, none at 25 degrees or more away ❓ (`rate = 1 - |T - warmth| /
  25`). Hatched, the chick comes out beside it, a young one of its kind befriended to the egg's owner, or, for an egg
  with none (a wild one's), to the player who last set its temperature, else the nearest player within 16 blocks ❓; the players near learn the mod's hatching fact.
- **A wrong temperature breaks it** ✅: more than 15 degrees ❓ from its warmth, the egg suffers; after 2 minutes ❓ of
  that (counted back down, at the same pace, while it is nearer), it **breaks**: gone, with a crack and a few shell
  particles.
- **Its screen** ✅ (the menu `creature:incubator`, laid out and drawn by the library, 196 by 186, opened with a
  right-click): on the left, the egg's slot (one registered egg) and the fuel's slot under it (anything but an egg; what a furnace
  doesn't burn just waits there), a bar beside it filling with the fuel left; on the right, a **hatching bar** ✅
  filling up, with its share; the real temperature and the setting; the **gauge** of 25 marks from blue to red
  lit up to the real temperature, the setting a white line through it; four buttons (-10, -1, +1, +10 ❓) round the
  setting; the egg's state (no egg, just right, hatching slowly, too cold, too hot, about to break) at the top right.
  Tooltips over the gauge and the bars say them in words. The egg's own warmth is never shown ✅: the player finds it
  from its state.
- One egg at a time ❓. Hoppers ❓ (not in v1).

### 3.22 The shared meats (`creature::meat`) ✅

One raw and one cooked **bird meat** (`creature:raw_bird`, `creature:cooked_bird`) for every bird of the series, the
Auk, the Blackbirds, the Seagulls, the Toucan and the Vulture, and one raw and one cooked **reptile meat**
(`creature:raw_reptile`, `creature:cooked_reptile`) for the Gecko and the Crocodile, rather than one of each per creature
(too many meats). As raw and cooked chicken (the raw one may make you hungry); a creature drops it raw, cooked when it
burns or is killed with a smelting weapon. Cooked in a furnace, a smoker or on a campfire. Like the glass jar, each is
active only when one of its creatures' mods is installed: such a mod registers itself (`meat::register`,
`meat::register_reptile`); without one the creative tab leaves its meats out, their recipes (conditional on those mods)
aren't there and the guide has no page for them. Their pages list the creatures that drop them, those of mods not
installed left out. The bird meat's pictures are the Toucan's former ones, the reptile meat's the Gecko's lizard meat
(a tail-shaped piece, its cut end showing). Coded, not yet tried in game.

## 4. Glass jar and territories ✅

Catching small creatures and settling them in a place they won't leave. Users, the eight current jar mods: **Butterflies**
✅, **Worms** ✅, **Fireflies** ✅, **Fairies** ✅, **Ladybugs** ✅, **Phasmids** ✅ (the tree rule), **Scorpions** ✅ (the
sand rule), **Dung Beetles** ✅ (the pasture rule). The jar is the library's ✅ and is **active only if one of them is
installed** ✅ (hidden otherwise, §3.3).

### 4.1 The jar

- Item `creature:glass_jar`. Recipe ✅ conditional (`neoforge:conditions`, `mod_loaded` butterflies **or** worms **or**
  fireflies **or** fairies **or** ladybugs **or** phasmids **or** dung_beetles **or** scorpions): 3 glass in a U + 1 oak
  slab lid (gives 2 ✅).
- **Catch** ✅: right-click a catchable creature with an empty jar → a **filled jar** holding it (its colours, pattern and
  name are kept).
- **One jar for every creature** ✅: a filled jar is the same `creature:glass_jar`, carrying the creature it holds as
  item data (`minecraft:custom_data`, its `creature` compound): its kind, colours, pattern and name. No mod
  has a jar item of its own. Its name says what is inside ("Glass Jar of Butterfly" ✅), and its icon shows the
  creature behind the glass: the mod registers the icon of a jar holding it ✅. Filled jars don't stack ✅.
- Catching and releasing are the library's. A mod registers its catchable kinds:

  ```rust
  creature::jar::register(Catchable { kind: "worms:worm", icon: "worms:item/worm_in_jar", territory: Some(GARDEN) });
  ```

- **Release** ✅: right-click a block with a filled jar → the creature comes out there and the jar is empty again. If the
  creature has a territory rule (§4.2) it **settles** there. A jar whose creature's mod is no longer installed releases
  nothing and stays full.
- **Display** ✅: sneak + right-click places the filled jar as a small block (a creature visibly inside, glowing faintly
  for a firefly or a fairy), broken back into the item. Decorative.
- **Befriended and named creatures** ✅: a befriended one (§6.2) is only caught by its friend, and the jar keeps its
  friend ("Befriended" under its name): let out, it is still theirs. A named one keeps its name ("Name: ..." under the
  jar's), restored when released.

### 4.2 Territories ✅

A settled creature **stays in an area** around one or several blocks, and never despawns ✅. The area is computed from
the block it was released on, by the mod's rule:

| Rule | User | Area |
|---|---|---|
| **Garden** ✅ | Worms | The farmland connected to the release block (4 directions, same level ±1); **at least 10 blocks** ✅, otherwise the worm won't settle |
| **Flower patch** ✅ | Butterflies, Fireflies ✅ | Released on a flower (its anchor): the flowers **within 8 blocks** of the anchor, plus 2 blocks around them and 4 blocks up. The 8-block cap keeps it to at most ~20 × 20 blocks, even in a meadow or a flower forest where every flower touches the next; in a sparse garden it is just the flower beds |
| **Tree** ✅ | Phasmids | Released on leaves or a log: the leaves and logs connected to it within 8 blocks (a trunk counts straight up); **at least 10 leaves** ✅, otherwise it won't settle (mods/phasmids/SPECS.md §5) |
| **Sand** ✅ (rule in place, its mod to come) | Scorpions | Released on sand, red sand, sandstone or terracotta: those blocks connected to it within 8 blocks; **at least 10** ✅, otherwise it won't settle (mods/scorpions/SPECS.md §6) |
| **Pasture** ✅ | Dung Beetles | Released with **at least 3 grazing animals** (cows, mooshrooms, sheep, horses, donkeys, mules, goats, camels, llamas: `territory::GRAZERS`) **within 8 blocks** of where it comes out: 8 blocks around that block; fewer than 3 animals left around and the creature is unsettled (mods/dung_beetles/SPECS.md §4) |

- The creature remembers its anchor (saved on the entity); every few seconds ✅ it checks the area still holds (the
  garden is still ≥ 10 farmland, the flowers are still there). If not, it becomes unsettled (wanders, may despawn ✅).

## 5. Colours and patterns ✅

One species with **several colours and patterns** ✅. Users: **Butterflies**, the **Flying Fish** and the **Jellyfish**
(their kinds as patterns with textures of their own), the **Ladybugs** (their kinds as patterns, drawn by the mod: a
tinted shell and its spots, mods/ladybugs/SPECS.md §1).

- A creature rolls a **base colour**, a **pattern** and a **pattern colour** at spawn (from lists the mod gives, each
  weighted, per biome ✅). Saved on the entity, kept in jars.
- Drawn as two layers: a base texture tinted by the base colour, then the pattern texture tinted by the pattern colour
  (`draw_cube` takes a colour), like vanilla's tropical fish. So 8 colours × 6 patterns × 8 colours need only 7
  textures.

## 6. Systems that could move from the vulture

Each moves here when a second mod needs it. Until then it stays in the vulture.

| # | System | Today |
|---|---|---|
| 6.1 | **Riding and flight**: mount by right-click, **dynamic ridden flight** (steered by the look, banking into arc turns like a plane, vulture/SPECS.md §6.2), dismount, mount hearts (vanilla's), a saddle | the flight itself (glide, soaring, landing) moved here with the Seagulls ✅ (`creature::flight`, §3.14); the rider and their keys ✅ in the library (`creature::ride`, moved for the Elephant, which walks ridden); the **ridden flight** ✅ moved here for the Aether-Maw (`creature::flight::Ridden`, as a `Riding` says: walking on the ground, climbing, descending, steering, backing up in the air once stopped (`air_back`, the Aether-Maw's; none for the vulture), the special ability key; the vulture's talons through its hooks), with the vulture's seat kept in the air (`creature::ride::keep_seated`); **a saddle** ✅ (`creature::saddle`: fitted by its friend, saved, dropped at death), made for the Aether-Maw (the Vulture and the Elephant keep their own gear, to move here with the Zebra, planned); the wing poses stay in the mods; coded, not yet tried in game |
| 6.2 | **Taming and ownership**: owner on the entity, sit / follow, defend the owner, healing food, only the owner rides | following in flight ✅ in the library (`creature::flight::Follow`, §3.14: the vulture and the seagull); **friends** ✅ in the library (`creature::friend`: the friend's UUID and its mode, sitting, wandering or following, saved on the creature as `creature:friend`, kept in the glass jar; told by a right-click or the whistle, §3.19), used by the **Fairies**, the **Seagulls** (befriended with a fish), the **Sporelins** (with a mushroom), the **Elephant** (with thrown sugar
cane), the **Toucan** (with a thrown melon slice); **following on foot** ✅ in the library (`creature::friend::Follow`, moved from the Sporelins for the Elephant) and the **Vulture** (its owner and sitting; a save from before, which held them in `vulture:state`, is moved over once, tested in game); defending comes with the Living Flowers (planned); riding is in `creature::ride` (§6.1) |
| 6.3 | **Babies and growth**: smaller model, growth time, faster when fed; breeding; inherited stats | ✅ in the library (`creature::growth`: the age, love, `Mate`, births; `creature::stats`, §3.18), moved for the Elephant; the young's models and poses stay in the mods. A flier that never lands breeds in flight (`Mate::flying`: flying to its partner and hovering beside it, the Aether-Maw's; coded, not yet tried in game). **Laying** (`Breeding::lays`, `hatch`, the [Gecko](../mods/gecko/SPECS.md) §3): a kind may lay its mod's egg entity instead of bearing a baby (its owner and age saved on it), `lay` puts one from the mod's item, `hatch` turns a due egg into a young one, befriended and with inherited stats; coded, not yet tried in game |
| 6.4 | **Ridden special attack**: a key that makes the mount attack (the vulture's talons) | the key in the library (`creature::ride::ability`, §3.20), taken by the ridden flight (`Riding::ability`); what it does in the mods: the vulture's talons, the Aether-Maw's roar |
| 6.5 | **Packs and the equipment screen**: storage carried, saved on the creature; the owner's screen (sneak + right-click), every chest click | ✅ in the library (`creature::pack`, moved for the Elephant: the vulture's one page, the elephant's gear page and a 54-slot page per side) |

## 7. Creature guide book ✅

A book about the series' creatures, given to every player.

- **Item** `creature:guide` ("Creature Guide" ✅), unstackable, with **its own texture** ✅ (a worn leather field guide,
  a creature's footprint on the cover ✅).
- **Given at a player's first spawn** in a world ✅ (once per player, remembered on the player; `native_player_logged_in`
  ✅). Craftable again ✅ to replace a lost one: a book, a feather and leather (shapeless).
- **The bestiary** ✅: right-click opens it. On the right, every installed species as its spawn egg, with how many
  were met of how many ("Species met: 12 / 99"); one not met yet is a grey shadow of its egg, with none of its
  colours. A player's setting (Options > Mods > Sunrise Creatures, **Hide creatures not met**, off by default) leaves
  the species not met out of the list instead, and the count shows only how many were met (coded, not yet tried in
  game). Picking one opens its page on the left: met, the creature turning in 3D (as Create's Ponder), the biomes it
  was met in, what was found out (how it is tamed, what makes it breed, a jar catches it, it settles on a flower...)
  and, for a species with looks, the morphs met; not met yet, only its name, its rarity and a question mark of blocks
  turning where the creature would.
- Each mod registers its species and the facts a player can learn about them (`creature::bestiary::register`); the
  library draws the book. A page opens when a player first meets a wild one, and each fact when they find it out.
- **For Minecraft's own creatures** ✅ (the Vanilla Bestiary, mods/vanilla_bestiary/SPECS.md): a species with no model
  of ours draws its icon, large and turning (`bestiary::draw_icon`); a species' biomes may be a whole dimension
  (`@minecraft:the_nether`); a fact with no word is a drop, its item alone, on its own lines below the other facts under
  the heading "Drops", and the facts wrap onto as many lines as they need; `bestiary::players_near` gives the players
  who saw something happen. The right page lists the series' species, then, below a line, Minecraft's own
  (`minecraft:` ids), and the wheel scrolls it when they don't fit. A **Sort** toggle, a ribbon above the right page at
  its far end (the tabs' are above the left one), orders each group as registered, by name (translated) or by rarity (the commonest first, then by name),
  the species picked staying picked; the order is kept while the game runs.
  A vanilla creature is framed about 1.4 blocks tall; one given a size (`bestiary::view_size`) is framed by it,
  larger for a big one (a ghast) and smaller, so shown larger, for a small one (a fish, a tadpole).
- **Operators' commands** ✅ (level 2), to check the pages: `/bestiary unlock <species>` (its id, or the part after the
  colon when one species has it: `cow`) writes down everything about it for the player who runs it: every biome it
  spawns in, every fact, every look its varieties can roll; `/bestiary unlock all` does it for every species;
  `/bestiary reset` forgets everything. The chat completes the species' ids.
- **Fixed** (was: after `/bestiary unlock all` the Creature Guide no longer opened): the book's data (every species,
  biome, fact and morph the player has met) is one custom payload, which overflowed the then payload limit (32767 bytes; Sunrise's is 4096 per string)
  once all 92 species were unlocked and was silently dropped, so the book never opened. It is now sent in chunks under
  the limit, split on species boundaries, and the client opens on the last chunk (`book.rs`, `send_chunked`). Tested in
  game: `/bestiary unlock all` then the guide opens, and `/bestiary reset` then it opens.

- **Morphs** ✅: the morphs are the looks of the library's colours and patterns (§5), each shown at the bottom of the
  page by a swatch and drawn by the species when picked. A **kind with a model of its own** is a pattern its species
  draws with that model: the Sporelins' red and brown caps ✅ (and the Phasmids' stick and leaf kinds, each a texture).
  Planned with the Living Flowers ✅: a kind shown by its item rather than a swatch (the poppy, the dandelion, the
  cornflower).

### 7.1 Tabs ✅

The book has **tabs**, as ribbons above its left page ✅ (the open one in the paper's colour): **Creatures** (the
bestiary above) and **Items**. The book opens on the tab last read (while the game runs).

- **Creatures**: the series' creatures, then, below a line, the vanilla ones when the Vanilla Bestiary is installed
  (mods/vanilla_bestiary/SPECS.md).
- **Items** (§7.2).
- **Scrolling** ✅: the wheel scrolls the list it is over, a row at a time, with a thin scrollbar when there is more than
  shown: the right page's icons, a species' morph swatches, and the left page's details (a species' biomes, facts and
  drops; an item's recipes and uses), so a long page (a butterfly met in many biomes) is read whole. A species with
  looks has a shorter 3D view, for its details to have room above its swatches.

### 7.2 The Items tab ✅

What each item of the series is for, so a player knows how to make it and what to do with it.

- **One page per item** of the series (spawn eggs left out) ✅: on the right page the items, as icons; on the left
  the one picked: the item turning in the 3D view, with its name; **how to get it**: its recipes on a 3 × 3 grid of
  item icons (crafting, smelting, smoking, campfire cooking, brewing; the stations drawn beside it, one grid for the
  same recipe in several stations, a slot that takes several items, a tag's, showing each in turn), what drops it (a
  creature's icon: "Dropped by a cyclops"), or what gives it (a befriended fairy's dust); **its uses**, a few lines
  each with an icon ("Held: the farm animals within 12 blocks follow you"); and what it is **used to make** (the
  results of the recipes it goes into: a feather makes the guide).
- **Every item shown from the start** ✅ (unlike the creatures): the tab is a reference to plan a craft, so a player can
  look up the shepherd's crook before meeting a cyclops. Only the items of installed mods are listed.
- Each mod registers its items' pages (`creature::bestiary::register_item`, `creature::items::ItemPage`) ✅: the item,
  the creatures that drop it, what else gives it and its uses, as language keys with icons. The glass jar's page shows
  only with a mod that uses the jar.
- **The recipes are the modules' own files** ✅: `cargo creature tab` reads every module's `data/<id>/recipe/` into the
  library's `recipes.rs` (the series' tags expanded, Minecraft's drawn by an item of theirs), and `cargo creature check`
  fails when it is out of date. A page
  can't show a recipe the game doesn't have.
- Users: the library (the glass jar, the guide), Vulture (feather, raw and cooked meat), Butterflies (dust, confetti),
  Cyclops (eye, club, shepherd's crook), Fairies (fairy dust), Dung Beetles (dung ball), Toucan (raw and cooked meat).

## 8. Out of scope for v1

- Multiplayer (LAN, dedicated server): v2, for the whole series. Server logic is kept apart from rendering.
- A configuration file.
- Compatibility with mods outside the series.

## 9. Testing in game

Creative, a test world; `cargo creature install` first.

- The creative tab "Sunrise Creatures": every installed mod's items, spawn eggs first; the glass jar only with a jar mod, then a filled jar per catchable creature.
- `/bestiary unlock all`: every installed species' page, full; then open the Creature Guide (regression for the known
  bug in §7). `/bestiary reset` empties the book and it still opens. The wheel scrolls a long page (a butterfly's) and
  the icons; the Items tab lists every installed mod's items, each with its recipe.
- A new world: the creature guide given once; its bestiary pages turn in 3D, list the biomes met, the facts and the
  rarity; a craft of the guide with a vanilla feather.
- Monsters (a zombie, a skeleton) ignore a butterfly, a worm, a vulture.
- The glass jar, confirmed: it is hidden when no jar mod is installed; catch, release, display and break it; names are
  kept; TNT and pistons leave placed jars alone; flower settling works. Scorpions' sand settling rule still needs an
  in-game check.
- The recipe book lists the series' recipes once one ingredient is held.
- Small fliers come out near a player within a minute or two, in their biomes and hours.

## 10. Open questions

- ❓ Q13: Should a wandering friend be kept near where it was told (§3.19)? The walkers stay within a few blocks of it;
  the fliers' wild flight (a seagull's soaring, a vulture's) can carry them off as far as a wild one goes.

- ~~Q12: The Items tab's pages: found little by little, or all shown?~~ All shown from the start (§7.2).

- ~~Q8: Filled jars: one item per creature mod, or one `creature:glass_jar` holding anything?~~ One jar for every
  creature (§4.1).
- ~~Q9: Can a filled jar be placed as a decorative block?~~ Yes, sneak + right-click (§4.1).
- ~~Q10: The jar when no mod uses it?~~ Hidden: not in the tab, not craftable (§3.3).
- ~~Q11: Can a lost guide be crafted again?~~ Yes: a book, a feather and leather (§7).
- ~~Q5: The tab's order?~~ Spawn eggs first, then the library's items, then each mod's, mods in alphabetical order (§3.3).
