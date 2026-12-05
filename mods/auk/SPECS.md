# Auk: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): the great auk (*Pinguinus
impennis*), the large flightless seabird of the North Atlantic. It stands upright on cold rocky shores, paddles out to
sea and dives for fish. A thrown fish can make one your friend.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Playable, released (0.1.0): seen in game on a frozen ocean (its page's picture); the rest of §8 to go through.

- **The auk model** (`sources/models/auk.bbmodel`; [front](../../docs/models/auk-auk-front.png) and
  [back](../../docs/models/auk-auk-back.png) previews): an upright, plump bird with a black back, head and folded
  wings, a white breast and belly that fades up the flanks, a tall pale-and-dark bill, small white patches on the
  sides of the head, and short dark webbed feet. Its groups are `body`, `neck`, `head`, `bill`, `wing_left`,
  `wing_right`, `tail`, `leg_left` and `leg_right`. The model uses a 64 × 64 pixel texture
  (`assets/auk/textures/entity/auk.png`, the model's own).
- **Coded** (`src/lib.rs`, `src/shore.rs`): the entity, its items, drops and recipes, spawning (§2), walking and
  waddling, going to sea by day and back ashore at night or after a while at sea, floating with the library's
  `creature::floating` (moved there from the Seagulls, [common/SPECS.md](../../common/SPECS.md) §3.10), diving for a
  fish of its own, fleeing players, foxes and wolves (each at its own angle, so a group scatters), roaming across the
  water, resting at night, foxes and wolves hunting wild ones (the library's `prey`), befriending with a thrown fish,
  following, staying and the whistle (§3), and the guide's page (§5). Each picks its own spot among the nearer ones
  when it makes for the sea or the shore, and its own first dive. Its poses: upright and waddling, lying forward on
  the water with its head level, pointing down in a dive.
- **Sounds** (`sources/sounds.toml`, CC0 freesound recordings): the great auk is extinct, so its croak, quiet call,
  hurt and death are penguins' (a colony's brays and soft pips, its drone of wind and sea cut out, and a squeak), its
  splashes the seagull's.
- **Stand-ins**: its raw and cooked bird meat icons are the seagull's, to be drawn (the spawn egg is its own: black above,
  its white breast curving up, two white patches).

Next: the rest of §8 in game, then its meat icons.

Coded, not yet tried in game: breeding, laying eggs that hatch in the library's incubator (§6).

## 1. Technical context

- **Mod id**: `auk` ✅. Entity `auk:auk` ✅, spawn egg `auk:auk_spawn_egg` ✅, items `creature:raw_bird` (the library's bird meat) and
  `creature:cooked_bird` ✅. As in the rest of the series, ids are permanent once a test world uses them.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)). Auk needs no other mod.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: Blockbench free-format cube model, facing `+z`, converted with `cargo creature model auk` into
  `src/model.rs` when implementation begins.
- **From the library**: model drawing (§3.1), sounds (§3.2), monsters sparing it and hitbox size (§3.4), feathers
  (§3.8), food on the ground and thrown food (§3.15), friends and their whistle (§7.2, §3.19), and the creature
  guide's pages and facts (§8).
- **Rule of two** ([ARCHITECTURE.md](../../docs/ARCHITECTURE.md) §3):
  - **Floating on water** is already part of the Seagulls ([seagulls/SPECS.md](../seagulls/SPECS.md) §2). Auk floats
    too, so its implementation moves that shared behaviour into the library (as `creature::aquatic`, §3.10, or a new
    small system there) instead of copying the seagull's code. The library's side of the work goes in
    [common/SPECS.md](../../common/SPECS.md) before the mod's side.
  - **Diving for fish for its own food** is species behaviour and stays here. If a befriended auk later brings fish
    to its friend as the seagull does, that shared system moves to the library first.
  - **Walking friends** use the library's `creature::friend::Follow` (§7.2), already shared with the Elephant and the
    Sporelins. Auk adds no riding and no new general system in v1.

## 2. The auk ✅

- **Appearance** ✅: one natural look, the great auk: glossy black head, back and small folded wings, a white breast
  and belly whose white fades up the lower flanks, a tall black bill with pale grooves, dark eyes with a small pale
  patch and two small white patches on the sides of the head behind the eyes, and dark webbed feet. It stands upright,
  unlike the other birds of the series.
- **Visible size** ✅: about 1 block tall, 0.45 blocks wide with its wings folded and 0.7 blocks long from bill tip to
  tail. **Hitbox** ✅: 0.5 × 1 blocks (width × height), following the upright body.
- **Health** ✅: 10 HP (5 hearts). Never attacks.
- **Spawning** ✅: uncommon groups of 2 to 5 (weight 2) on gravel, stone, sand and snow along stony shores, snowy
  beaches and frozen coasts. Wild ones despawn far from players (`creature::mob::despawn_far`).
- **Life on the shore and at sea** ✅: it walks upright among the rocks, enters the water, floats and paddles with its
  wings held close, then **dives for fish**: a short plunge, a moment underwater, and it surfaces with a raw cod or
  salmon and swallows it. It returns to the shore to rest, and at night it rests on rocks. It calls now and then with
  a short croak, louder when it takes to the water. It flees from players who come within 6 blocks.
- **Sounds** ✅: a croak, a splash on entering and leaving the water, and a quiet call while resting, from freesound
  (CC0, listed in `sources/sounds.toml`): penguins' calls (the great auk was never recorded) and the seagull's splashes.
- **Predators** ✅: vanilla foxes and wolves stalk wild auks; no new predator system is needed.

## 3. Player interactions ✅

- **Befriending**: drop a raw cod or salmon near a wild auk (`creature::food`): it swims or walks over and eats it.
  Each fish has a 1 in 4 chance to befriend the player who dropped it (`creature::friend`, §7.2).
- A befriended auk follows on foot or stays on right-click, keeps its name with a name tag and never despawns. The
  whistle (§3.19) tells it to sit, wander or follow. Sitting on land, it settles onto its belly, its legs folded under
  it (common/SPECS.md §3.19's sitting pose); on the water it floats as ever. It does not bring fish to its friend in v1 and cannot be ridden.

## 4. Drops and items ✅

- **Feathers**: drops 0 to 2 `minecraft:feather`, increased by Looting (§3.8).
- **Meat** (`creature:raw_bird`, `creature:cooked_bird`): drops 1 raw bird meat (2 hunger with a chance of Hunger), replaced by cooked
  auk (6 hunger) if it burns or is killed with a smelting weapon, increased by Looting, matching the other birds of
  the series. Cooked in a furnace, a smoker or on a campfire.

## 5. Bestiary ✅

Uses `creature::bestiary` (§8):

- Records the biomes where a wild auk was met and its rarity (`uncommon`).
- **Items tab**: lists `creature:raw_bird` and `creature:cooked_bird`.
- **Facts**: `Dive` (saw one dive for a fish), `Fish` (befriended one with a fish) and `Float` (saw one floating on
  the water).

## 6. Breeding ✅ (coded, not yet tried in game)

Great auks breed as the series' egg layers do, laying an egg that hatches in the library's **incubator**
([common/SPECS.md](../../common/SPECS.md) §3.21):

- **In love** ✅: only two **befriended** auks, fed a raw fish (cod or salmon) by their friend (right-click), fall in
  love, go to each other, and one lays an **egg**; both then wait 5 minutes. Two wild ones never breed ✅.
- **A wild one's egg** ✅: a wild auk has a low chance to drop an egg when it dies (the library's, 1 in 20 ❓).
- **The egg** ✅ (`auk:auk_egg`): an item carrying its owner (the parents' friend; none for a wild one's) and the stats
  its chick inherits; dropped beside the mother when laid ❓. It hatches only in an incubator ✅, fastest at its warmth
  (**25** ❓, out of the incubator's 0 to 150), in 10 minutes ❓ there, slower the farther from it, and breaks if left too
  long far from it (the library's rules). Its look: large, pale with dark scrawls, as the great auk's ❓.
- **The chick** ❓: hatched beside the incubator, a young auk befriended to the egg's owner (or to whoever put a wild
  one's egg in), half size, growing up in 20 minutes. Its look: the adult model at half size, or a chick model of its
  own (the author's to make) ❓.

## 7. Out of scope for v1

- Flying: the great auk is flightless, so it uses none of the fliers' systems.
- Bringing caught fish to its friend, riding, nests.
- Other auk species (razorbill, little auk) and a second texture variant.
- Catching in `creature:glass_jar` (birds in the series are not jarred).

## 8. In-game validation

Once implemented, test in a survival world with `creature` and `auk` enabled:

- Find groups of 2 to 5 on gravel, stone, sand or snow at stony shores, snowy beaches and frozen coasts; confirm that
  wild ones despawn far away.
- Check the upright look against the model preview, the 0.5 × 1-block hitbox and the 10 HP.
- Watch it walk on the shore, enter the water, float, dive and surface with a fish; confirm that it flees within 6
  blocks, rests at night and calls with its own sounds.
- Drop raw cod near one, confirm the 1 in 4 befriending, and check stay, follow and the whistle; confirm that it never
  brings fish to you and cannot be ridden.
- Check foxes and wolves hunting wild auks, the feather and meat drops (raw, cooked when burned, Looting), and the
  guide's page, biomes and three facts.
- Check that Auk still loads and behaves normally with every other mod disabled, and that moving the shared floating
  behaviour to the library did not change the seagull.

## 9. Open questions

- ~~Q1: Which auk?~~ The great auk (*Pinguinus impennis*), the large flightless North Atlantic species (§0, §2).
- ~~Q2: Mod and entity id?~~ `auk`, with `auk:auk`, `auk:auk_spawn_egg`, `creature:raw_bird` and `creature:cooked_bird` (§1).
- ~~Q3: What does v1 include?~~ A wild bird that walks, swims, dives for fish and flees players, plus befriending with
  a fish for simple stay/follow. No fish-delivery trick, riding or breeding (§2, §3).
- ~~Q4: One look or several?~~ One natural look; a second one is out of scope for v1 (§2, §7).
- ~~Q5: Are the size, hitbox, health, biomes, group size and weight in §2 right?~~ Yes, keep them as written: 1 block
  tall, a 0.5 × 1-block hitbox, 10 HP, groups of 2 to 5 (weight 2) on stony shores, snowy beaches and frozen coasts.
- ~~Q6: Should foxes and wolves hunt wild auks, as §2 says, or should only foxes do it?~~ Foxes and wolves both hunt
  wild auks (§2).
- ~~Q7: Is 1 in 4 the right chance for befriending with a raw fish (§3)?~~ Yes, 1 in 4.
- ~~Q8: Should a befriended auk ever bring back a fish, or stay a walking companion in v1 (§3, §7)?~~ Stay a walking
  companion in v1; no fish delivery.
- ~~Q9: Are the drops and food values in §4 right?~~ Yes: 0 to 2 feathers, 1 raw bird meat (cooked when burned), increased by
  Looting, with the series' ordinary meat values.
- ~~Q10: Are the three bestiary facts in §5 the ones worth recording?~~ Yes: `Dive`, `Fish` and `Float`.
- ~~Q11: Which CC0 recordings should the croak, the splashes and the quiet resting call use?~~ A penguin colony's brays
  and pips and a penguin's squeak (al.barbosa, Breviceps), the seagull's splashes (paulprit) (§0).
