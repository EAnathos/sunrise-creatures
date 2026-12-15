<p align="center">
  <img src="docs/media/banner.webp" alt="Sunrise Creatures in cream lettering beside a geometric amber sunrise over a quiet, stepped landscape" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Install</b></a> ·
  <a href="#the-mods"><b>The mods</b></a> ·
  <a href="#in-the-game"><b>In the game</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-PolyForm%20Noncommercial-E2AC52" alt="Licence: PolyForm Noncommercial"></a>
  <a href="https://playsunrise.net"><img src="https://img.shields.io/badge/runs%20on-Sunrise%20(Minecraft%2026.3)-F0795A" alt="Runs on Sunrise, Minecraft 26.3"></a>
  <img src="https://img.shields.io/badge/status-beta-7A6FD0" alt="Status: beta">
  <img src="https://img.shields.io/badge/language-English%20%C2%B7%20Fran%C3%A7ais-5A9E6F" alt="English and French">
</p>

# Sunrise Creatures

**Creature mods for [Sunrise](https://playsunrise.net)**, the Rust reimplementation of Minecraft Java 26.3 (formerly
Horizon). Butterflies and moths, fireflies, ladybugs, stick and leaf insects, dung beetles, earthworms for your garden
and scorpions; a vulture to tame and fly, seagulls, a toucan, blackbirds and the great auk; an elephant to ride; jellyfish and flying fish; a
one-eyed giant shepherd, shy fairies, spirits of living lightning, mushroom sprites and a magma golem; and Minecraft's
own creatures in the guide.

- **Install the ones you like**: each mod works alone, with one shared library.
- **Native mods**, written in Rust on Sunrise's mod API, with their own models, animations, sounds and behaviours.
- **In beta**: played and tested in single player; multiplayer and balance come later.

<table>
  <tr>
    <td width="50%"><img src="mods/vulture/page/1-vulture.jpg" alt="A tamed vulture with its saddle and two chests, and a wild one, on a flowery meadow"><br><sub>A tamed vulture, saddled, with its two chests</sub></td>
    <td width="50%"><img src="mods/butterflies/page/1-butterflies.jpg" alt="Butterflies of several colours and a moth over a meadow"><br><sub>Butterflies in many colours and patterns</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/cyclops/page/1-cyclops.jpg" alt="A blue one-eyed cyclops among its sheep"><br><sub>The cyclops and its flock</sub></td>
    <td width="50%"><img src="mods/fairies/page/1-fairies.jpg" alt="Two violet fairies hovering over flowers"><br><sub>Fairies, to befriend with glow berries</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/scorpions/page/1-scorpions.jpg" alt="A desert, a badlands and a cave scorpion on sand"><br><sub>Scorpions of the desert, the badlands and the caves</sub></td>
    <td width="50%"><img src="common/page/1-bestiary.jpg" alt="The creature guide open on the butterfly's page, its morphs below and the species met on the right"><br><sub>The creature guide's bestiary</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/seagulls/page/1-seagulls.jpg" alt="Three seagulls on a sandy beach, the sea behind them"><br><sub>Seagulls on the shore</sub></td>
    <td width="50%"><img src="mods/flying_fish/page/1-flying_fish.jpg" alt="A shoal of flying fish gliding over the waves, a dolphin leaping after them"><br><sub>Flying fish gliding away from a dolphin</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/ladybugs/page/1-ladybugs.jpg" alt="Ladybugs on the flowers of a meadow"><br><sub>Ladybugs on the flowers</sub></td>
    <td width="50%"><img src="mods/phasmids/page/1-phasmids.jpg" alt="Two stick insects and a leaf insect on top of an oak's leaves"><br><sub>Stick insects and a leaf insect, hard to spot on their tree</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/dung_beetles/page/1-dung_beetles.jpg" alt="A dung beetle rolling its ball by a cow in a pasture"><br><sub>A dung beetle rolling its ball by the herd</sub></td>
    <td width="50%"><img src="mods/sporelins/page/1-sporelins.jpg" alt="A red and two brown sporelins among mushrooms on podzol"><br><sub>Sporelins among the mushrooms</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/magma_golem/page/1-magma_golem.jpg" alt="A magma golem raising its arms among the fires of a Nether forest"><br><sub>A magma golem awake in the Nether</sub></td>
    <td width="50%"><img src="mods/magma_golem/page/2-molten_pickaxe.jpg" alt="A smithing table turning a netherite pickaxe and a magma heart into the molten pickaxe"><br><sub>The molten pickaxe, made with its magma heart</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="mods/elephant/page/1-elephant.jpg" alt="An elephant with a pair of chests on its flank on a savanna by a river"><br><sub>An elephant packed with chests</sub></td>
    <td width="50%"><img src="mods/toucan/page/1-toucan.jpg" alt="A toucan perched on the leaves of a jungle tree"><br><sub>A toucan on the jungle's leaves</sub></td>
  </tr>
</table>

## The mods

### Insects and other small creatures

| | Mod | What it adds |
|---|---|---|
| ![](docs/models/butterflies-butterfly-front.png) | [Butterflies](mods/butterflies/README.md) | Butterflies by day and moths by night, in many colours and patterns; their dust makes confetti |
| ![](docs/models/fireflies-firefly-front.png) | [Fireflies](mods/fireflies/README.md) | Fireflies that light up the night, kept in a jar as a soft lantern |
| ![](docs/models/ladybugs-ladybug-front.png) | [Ladybugs](mods/ladybugs/README.md) | Ladybugs on the flowers in five kinds; one that lands on you brings luck for as many minutes as it has spots |
| ![](docs/models/phasmids-stick_insect-front.png) | [Phasmids](mods/phasmids/README.md) | Stick and leaf insects hiding in the trees as twigs and leaves: spot them, and settle them on your own tree |
| ![](docs/models/dung_beetles-dung_beetle-front.png) | [Dung Beetles](mods/dung_beetles/README.md) | Beetles that follow the herds and roll dung balls under the stars, turning worn pastures back into grass |
| ![](docs/models/worms-worm-front.png) | [Worms](mods/worms/README.md) | Earthworms you settle in your garden, where they help crops grow |
| ![](docs/models/scorpions-scorpion-front.png) | [Scorpions](mods/scorpions/README.md) | Real-size scorpions in the shade of deserts, badlands and caves: they rear up when you come close and sting when hit; their stinger makes a dagger you throw |

### Birds

| | Mod | What it adds |
|---|---|---|
| ![](docs/models/vulture-vulture-front.png) | [Vulture](mods/vulture/README.md) | A desert vulture you tame with raw chicken, saddle and fly like a plane, with chests and talons |
| ![](docs/models/seagulls-seagull-front.png) | [Seagulls](mods/seagulls/README.md) | Noisy gulls of the coasts that float on the waves, follow your boat and snatch food from your hand; befriend one with fish and it dives for fish for you |
| ![](docs/models/toucan-toucan-front.png) | [Toucan](mods/toucan/README.md) | A tropical bird of the jungle canopy with an oversized colourful bill, hopping on the leaves and flitting between the trees; tame one with melon slices |
| ![](docs/models/blackbirds-blackbird-front.png) | [Blackbirds](mods/blackbirds/README.md) | Lively songbirds of woods and meadows that hop on the grass, flit between the trees and sing at dawn and dusk; they hunt earthworms but spare your garden's; befriend one with sweet berries |
| ![](docs/models/auk-auk-front.png) | [Auk](mods/auk/README.md) | The great auk, a flightless seabird of cold shores that stands upright, floats on the waves and dives for fish; befriend one with a fish |

### Mammals

| | Mod | What it adds |
|---|---|---|
| ![](docs/models/elephant-elephant-front.png) | [Elephant](mods/elephant/README.md) | A savanna elephant you tame with sugar cane, ride with a friend, load with two chests a flank, breed and raise from baby to adult |

### Sea creatures

| | Mod | What it adds |
|---|---|---|
| ![](docs/models/jellyfish-jellyfish-front.png) | [Jellyfish](mods/jellyfish/README.md) | Stinging jellyfish drifting in blooms through the oceans, some glowing in the deep; catch them in a bucket for an aquarium |
| ![](docs/models/flying_fish-flying_fish-front.png) | [Flying Fish](mods/flying_fish/README.md) | Shoals of flying fish in warm seas that burst out of the water and glide over the waves when frightened; catch them in a bucket or cook them |

### Special creatures

| | Mod | What it adds |
|---|---|---|
| ![](docs/models/cyclops-cyclops-front.png) | [Cyclops](mods/cyclops/README.md) | A one-eyed giant shepherd at cave mouths, with its flock, its club and its boulders |
| ![](docs/models/fairies-fairy-front.png) | [Fairies](mods/fairies/README.md) | Shy glowing fairies you befriend with glow berries: they circle your head, lighten your step and leave you fairy dust |
| ![](docs/models/storm_spirits-storm_spirit-front.png) | [Storm Spirits](mods/storm_spirits/README.md) | Spirits of living lightning born in thunderstorms: hit one and it zaps you and calls lightning down on you; their sparks call lightning where you aim |
| ![](docs/models/sporelins-sporelin-front.png) | [Sporelins](mods/sporelins/README.md) | Shy mushroom sprites that hide as mushrooms; befriend one with a mushroom and it tends a patch and makes you stew |
| ![](docs/models/magma_golem-magma_golem-front.png) | [Magma Golem](mods/magma_golem/README.md) | A six-block giant of living magma asleep in the Nether: a mini-boss that slams, leaps and throws magma, cooled with snow; its heart makes a pickaxe that smelts ores |

### Minecraft's creatures

| | Mod | What it adds |
|---|---|---|
| ![](common/assets/creature/textures/item/guide.png) | [Vanilla Bestiary](mods/vanilla_bestiary/README.md) | Minecraft's own creatures in the creature guide's bestiary, found out as you meet them |

### In progress and planned

Not released yet: **coded** ones are being tried in game; **planned** ones have their design (and some a model), their
code to come.

| | Mod | State | What it adds |
|---|---|---|---|
| ![](docs/models/gecko-gecko-front.png) | [Gecko](mods/gecko/README.md) | coded, partly tried | A small green gecko of warm lands that climbs walls and ceilings at night and hunts insects; befriend one with a spider eye, and a pair lays eggs that hatch |
| ![](docs/models/crocodile-crocodile-front.png) | [Crocodile](mods/crocodile/README.md) | coded | A heavy, armoured crocodile of swamps, rivers and warm jungles that floats low in the water, basks on the banks, hisses a warning and bites; only a chick hatched from its egg becomes your friend |
| ![](docs/models/living_flowers-poppy-front.png) | [Living Flowers](mods/living_flowers/README.md) | coded | Every small and tall vanilla flower come alive, hiding among the others to ambush you, each with its own attack; give one a flower of its kind and it guards you |
| ![](docs/models/aether_maw-aether_maw-front.png) | [Aether-Maw](mods/aether_maw/README.md) | coded | A great serpent of the End that never lands, gliding on ribbon fins and eating the chorus fruit; it bites and breathes the dragon's breath when hit; befriend it with chorus fruit, saddle it and fly it |
| ![](docs/models/snow_leopard-snow_leopard-front.png) | [Snow Leopard](mods/snow_leopard/README.md) | coded | An elusive big cat of the snowy peaks that keeps its distance, stalks and pounces; win its trust with raw mutton, and two friends have a cub |
| ![](docs/models/mantis-mantis-front.png) | [Praying Mantis](mods/mantis/README.md) | planned (models made) | A green praying mantis of the grasslands and a pink orchid mantis of the jungle that passes for a flower; they sway, then snap up insects; catch one in a jar or befriend it |
| ![](docs/models/red_panda-red_panda-front.png) | [Red Panda](mods/red_panda/README.md) | planned (model made) | A red panda of the bamboo forests with a white-marked face and a long ringed tail |
| ![](docs/models/moose-moose-front.png) | [Moose](mods/moose/README.md) | planned (model made) | A towering moose of the northern forests and marshes, with humped shoulders and wide palmate antlers |
| ![](docs/models/platypus-platypus-front.png) | [Platypus](mods/platypus/README.md) | planned (model made) | A platypus of riverbanks and ponds, with a flat duck bill, webbed feet and a broad paddle tail |
| ![](docs/models/longhorn-longhorn-front.png) | [Longhorn Beetle](mods/longhorn/README.md) | planned (model made) | A longhorn beetle of the woods, black with pale blue spots, its banded antennae longer than its body |
| ![](docs/models/millipede-millipede-front.png) | [Millipede](mods/millipede/README.md) | planned (model made) | A millipede of the forest floor, its glossy brown segments rippling over its many legs, curling up when frightened |
| ![](docs/models/bison-bison-front.png) | [Bison](mods/bison/README.md) | planned (model made) | A bison of the cold plains with a massive woolly hump, a shaggy head held low, short curved horns and a tufted tail |
| ![](docs/models/mice-mouse-front.png) | [Mice](mods/mice/README.md) | planned | Small, peaceful field mice that cats hunt; they drop mouse meat |

Every mod needs **[Sunrise Creatures](common/README.md)**, the library: it adds the glass jar, the creature guide and
the "Sunrise Creatures" creative tab, where all the series' items are.

## Install

You need **the Sunrise launcher**, from [playsunrise.net](https://playsunrise.net), and a Minecraft: Java Edition
account.

1. In the launcher's **Discover** page, find the creatures you like: each is its own mod, and installing one brings
   the library, **Sunrise Creatures**, with it. Also at [playsunrise.net/mods](https://playsunrise.net/mods).
2. Press **Play**. These are native mods: the launcher builds them for your game the first time (a few minutes).

Each version is also a [release of this repository](https://github.com/EAnathos/sunrise-creatures/releases)
(`<mod>/v<version>`), built and attested by the registry's release workflow, and reviewed before it is listed.

## In the game

The idea is to bring Minecraft's world to life: creatures that belong where you meet them, some common, some rare,
each with its own way of living, its own interactions with you and with the world, and something it is good for. A
vulture to tame and fly, worms that help a garden grow, fairies that light your way, seagulls that steal your bread or
fish for you, a cyclops guarding its flock at a cave mouth.

**The creature guide** ties them together. Every player gets one the first time they join a world. Its **bestiary**
gives each creature you come across a page, its model turning in 3D, with the biomes you met it in and how rare it is
(common, uncommon, rare or very rare). The page fills in as you play: the kinds and colours you have seen, and the
facts you find out by watching it live (what it eats, what hunts it, how to befriend it, what it does when you come
too close). Its **Items** tab shows what each creature drops and what it is for. With the
[Vanilla Bestiary](mods/vanilla_bestiary/README.md), Minecraft's own creatures get their pages too, found out the same
way.

Each mod's page tells you how to find its creatures and what to do with them.

Single player only for now; multiplayer comes later for the whole series.

## Build from source

The mods build with the repository's own tools (`cargo creature`, Rust) and Sunrise's `cargo sunrise-mod`:
[CONTRIBUTING.md](CONTRIBUTING.md) has the setup, the commands and the conventions, and
[docs/PUBLISHING.md](docs/PUBLISHING.md) how a version is released.

## Licence

- **The code** (and the data and text): [PolyForm Noncommercial 1.0.0](LICENSE). You may use, change, fork and share
  it for any noncommercial purpose, keeping the licence and the author's notice with it.
- **The artwork** (models, textures, icons, pictures): the author's, all rights reserved
  ([LICENSE-ART.md](LICENSE-ART.md)). Play the mods and show them freely; noncommercial fan sites, such as a fan wiki,
  may show the creatures with credit; a fork or another mod may not use them.
- **The sounds** come from [freesound.org](https://freesound.org), under
  [CC0](https://creativecommons.org/publicdomain/zero/1.0/).

Versions released before 2026-11-22 under the MIT licence keep it.
