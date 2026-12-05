# Living Flowers: specification

A mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3): flowers that are not quite
flowers. They stand among the others in a meadow until you come close, then pull up their roots and go for you.
Befriended with a flower of their kind, one follows you and guards you, and in a flower pot it becomes a living
decoration that sways and looks at you. **Every small and tall vanilla flower** has its living kind ✅, each with its
own look and its own attack; the other flowering blocks (pink petals, wildflowers, cactus flower...) have none.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

In progress: coded in four steps (`ported = true`), none yet tried in game.

- **Step 1, the creature**: the entity (`living_flowers:living_flower`, its spawn egg), its kind rolled by biome (the
  library's looks: each kind a pattern with its texture and swatch; the golden dandelion 1 in 50 dandelions; the
  torchflower and the pitcher plant never wild), drawn with its kind's model (`model_*.rs`, their textures taken from
  the models into `assets/`); a small flower's box 0.4 × 0.85, a tall one's 1.75 times as large with 20 health; its
  client box as tall as it is and the crosshair picking it by its outline; spawning on a flower's ground with a vanilla
  flower within 3 blocks, 1 or 2 together, day and night (not in the rain: the library's small creatures); rooted, its
  petals closed over its face and swaying, until a player comes within 4 blocks (6 sprinting, 2 sneaking; not in
  creative): it wakes with a rustle (the guide's "Ambush"), opens its petals and goes for them, letting them go past 16
  blocks and rooting again where it is; hit, it fights back (the library's `anger`). It drops its flower. Monsters
  leave it alone. The guide's page shows the kinds met as swatches of their colour ❓ (the spec's flower icons would
  need the library's swatches to draw an item).
- **Tried in game** (first round): the kinds, spawning, hiding and waking, the pots. Fixed after it: a flower strikes
  and wakes only at what it sees (never through a wall); a bite reaches as far as touching (0.9 blocks between their
  middles); each model's petals close as far as suits them (`kinds::Petals`: wide ones well over the face, narrow ones
  a little, the tulips' as a cup); faces that overlapped exactly in the models (the pink tulip's flicker) moved apart;
  the guide shows the kind picked; in its pot, a flower stands on the soil. Second round: in the guide's view, the tallest
  kinds are drawn smaller to fit it (`kinds::drawn`: the lilac at 0.68, the peony 0.75, the rose bush 0.8, the
  cornflower and the allium 0.9).
- **Step 2, the attacks** (`kinds::Attack`, `strike`): each kind's of §2.1. The ranged ones keep their distance and
  back off from a player too close (the dandelions' seeds from 3 to 8 blocks, the blue orchid's water up to 5, the
  allium's florets from 4 to 9, landing 0.7 s later; the sunflower's glare up to 8 by day, a bite at night); the
  cornflower lashes from 2.2, the lilac's perfume from 2.5, the lily of the valley's scent within 1.6 (Poison, no damage), the
  pitcher plant pulls from 2, the peony slams; the oxeye daisy, awake, makes the living flowers within 6 blocks
  regenerate; the rose bush's thorns hurt whoever hits it (1); the golden dandelion shimmers; the eyeblossom wakes only
  at night, staring (Nausea) as it does.
- **Step 3, befriending** (SPECS §3): a player holding its flower calms it (it watches the flower, lets them go);
  given its flower, one chance in 3 it befriends them (the library's `try_befriend`), else it
  stays calm 10 s; a befriended one fed its flower heals 4. Befriended, it follows on foot (the library's `Follow`),
  sits when told (a right-click or the whistle: its roots splayed out under it, common/SPECS.md §3.19) or roots where
  told to wander, keeps its petals open, never despawns, and **guards** its friend: the monster that last hurt them,
  within 16 blocks, is its target (the guide's "Guard"); its friend never is. The guarding is the mod's own: the first
  creature of the series to guard (the library's if a second one does).
- **Step 4, the pots** (`pot`): as §4, one item (`living_flowers:potted_living_flower`) whose kind, friend and name are
  its data, named "Potted Living Poppy" and drawn as its kind's vanilla potted flower (a tall one as its flower); placed,
  a small block (`living_flowers:living_flower_pot`, the vanilla flower pot's model) whose block entity draws the
  flower in it, swaying, turned to the player, its petals opening as its friend comes within 4 blocks. Sneak +
  right-click with an empty hand takes it out (befriended, named, the pot dropped); broken, it gives the potted item
  back (not in creative). It is the mod's own block rather than the glass jar's display block ❓ (§1): a pot draws its
  flower moving and opening to its friend, which the jar's doesn't.

## 1. Technical context

- **Mod id**: `living_flowers` ✅. **One entity** ✅, `living_flowers:living_flower`, whose **kind** (§2.1) is rolled at
  spawn by biome and saved on it; one spawn egg (a kind for its biome, or a poppy). Items: the potted living flowers
  (§4).
- **One bestiary page** ✅ for every kind: like the butterfly's morphs, the kinds met are shown at the bottom of the
  page, each as its flower's icon, and picking one shows it in the 3D view. The library's morphs become any look a
  species gives (a colour and pattern, or a kind with its own model; common/SPECS.md §7), which the Sporelins' two caps
  use too.
- Uses from the library: model drawing and sounds (§3.1, §3.2), hitbox size (§3.4), monsters sparing it (§3.4), the
  creature guide's pages (§7), **taming and ownership** (§6.2: the library's friends, shared
  with the Fairies, the Vulture and the Seagulls; defending and healing food come with the Sporelins), and the **display block** of the glass jar (§4.1: a placed block that draws a creature) for the pots ✅.
- It copies the wandering trader (goals only, its own attack and target goals, as the cyclops), with a box the size of
  its kind's model ✅: about 0.4 × 0.85 blocks for a small flower, 0.6 × 1.5 for a tall one.

## 2. The living flower ✅

- **Hidden among flowers** ✅: a wild one stands still, rooted, among the real flowers of its biome, and looks just like
  one from a distance (its face closed). It spawns where its vanilla flower grows (§2.1), 1 to 2 together (tall ones
  alone), day and night.
- **Aggressive** ✅: a player who comes within **4 blocks** (6 if sprinting; a sneaking one can pass at 2) wakes it: it
  pulls up its roots with a rustle, opens its petals wide and goes for them, waddling fast on its roots. It gives up
  past 16 blocks, walks back and roots again where it stands. Awake day and night ✅.
- 10 health (tall ones 20). **Drops** ✅: its flower.
- Monsters leave it alone (library §3.4); it doesn't attack animals or villagers.

### 2.1 The kinds

Each kind's attack draws on what its flower does in vanilla (the effect it gives in a suspicious stew, where it has
one) ✅:

| Kind | Where it spawns | Its attack |
|---|---|---|
| **Poppy** ✅ | plains, sunflower plains, meadows, flower forests | bites (3 damage, every second), its petals snapping shut |
| **Dandelion** ✅ | plains, meadows, forests | keeps 3 to 8 blocks away and blows a puff of seeds every 3 s: 2 damage and Slowness 2 s |
| **Golden dandelion** ✅ | a rare dandelion (1 in 50) | as the dandelion, golden seeds: 3 damage, and it shimmers |
| **Cornflower** ✅ | plains, flower forests, meadows | lashes with its stem from 3 blocks, bending its bloom like a whip: 3 damage and a strong push, every 1.5 s |
| **Blue orchid** ✅ | swamps | spits a jet of swamp water from 5 blocks: 2 damage and a push, and puts out a burning player |
| **Allium** ✅ | flower forests | lobs a ball of florets that bursts where it lands (2 blocks around): 3 damage |
| **Azure bluet** ✅ | plains, sunflower plains, meadows, flower forests | small and quick, nips (2 damage) and Blindness 2 s |
| **Tulips** (red, orange, white, pink) ✅ | plains, flower forests | bite (3 damage) and Weakness 4 s |
| **Oxeye daisy** ✅ | plains, meadows, flower forests | the healer: weak nips (2 damage), and the living flowers within 6 blocks of it regenerate |
| **Lily of the valley** ✅ | flower forests | rings its bells: a sweet scent around it (2 blocks), Poison 3 s |
| **Wither rose** ✅ | rarely in soul sand valleys | bites: 3 damage and Wither 3 s |
| **Torchflower** ✅ | never wild: a torchflower grown from a sniffer's seed sometimes wakes up (1 in 10) | its fiery petals set the player on fire (3 s) on a hit |
| **Pitcher plant** ✅ | never wild, as the torchflower | snaps its pitcher shut on the player: 4 damage and pulls them close |
| **Eyeblossom** ✅ | pale gardens | closed and harmless by day; at night it opens its glowing eye and stares: Nausea 4 s to the player it sees, then bites (3 damage) |
| **Sunflower** ✅ | sunflower plains | by day, turns its face to the sun and flashes a glare from 8 blocks: 3 damage and Blindness 2 s |
| **Lilac** ✅ | forests, flower forests | shakes its blossom: a perfume cloud (3 blocks, every 4 s), 2 damage and Nausea 4 s |
| **Peony** ✅ | forests, flower forests | slams its heavy bloom: 4 damage and a big push |
| **Rose bush** ✅ | forests, flower forests | thorns: 4 damage, and a player who hits it takes 1 back |

## 3. Befriending ✅

- **With its own flower** ✅: a player holding a flower of its kind (a poppy for a poppy, a red tulip for a red tulip, an
  eyeblossom for an eyeblossom...) in their main hand calms it: it stops attacking them and looks at the flower.
  Right-click gives it; one chance in 3 it befriends that player (hearts and a little bloom of petals), otherwise it
  takes the flower and stays calm a moment. Any other flower does nothing.
- **Befriended** (the library's taming and ownership, §6.2): it follows its friend, waddling on its roots, stays or
  follows on right-click, named with a name tag, never despawns, and **guards** them: it attacks the monsters that
  attack its friend, as a tamed wolf does (each with its attack).
- Fed a flower of its kind, a befriended one heals (+4).

## 4. In a flower pot ✅

- **Potting** ✅: sneak + right-click a befriended living flower with an empty flower pot: it hops into the pot, and the
  player gets a **potted living flower** item, one per kind (`living_flowers:potted_poppy`, `potted_dandelion`...; a
  tall one stands taller than its pot, as a vanilla tall flower would).
- **Placed**, it is a **decorative** block that draws the living flower in its pot, **moving**: it sways, turns its
  bloom to look at the nearest player and opens its petals when its friend comes near. It fights nothing. It keeps its
  name and its friend.
- **Back out**: sneak + right-click the potted flower with an empty hand: it hops out, befriended as before, and the
  empty pot drops. Breaking the block gives the potted item back.
- A potted one gives no light, needs nothing and never dies.

## 5. Bestiary page ✅

One page for all the kinds (§1): the biomes met in, the kinds met (sorted by colour, as a rainbow: the library's), and
the facts: "Ambush" (woken by you), "Pot" (potted), "Guard" (fought a monster for you). Befriending teaches no fact ✅.

## 6. Out of scope for v1

- Breeding, riding. Flowers of other mods.

## 7. Open questions

- ~~Q1: One entity per kind?~~ One entity and one bestiary page, the kinds as its morphs (§1).
- ~~Q2: Hidden and aggressive, asleep at night?~~ Hidden and aggressive within 4 blocks, awake day and night (§2).
- ~~Q3: The attacks?~~ The poppy bites, the dandelion blows seeds (§2.1).
- ~~Q4: Befriending?~~ With its own flower, one chance in 3; it guards its friend (§3).
- ~~Q5: The pots?~~ Decorative, sneak + right-click to get it back out (§4).
- ~~Q6: Its drops?~~ Its flower (§2).
- ~~Q7: The cornflower's attack?~~ It lashes with its stem (§2.1).
- ~~Q8: Which flowers?~~ Every small and tall vanilla flower (§2.1).
- ~~Q9: The new kinds' attacks and where they spawn?~~ As in the table (§2.1).
