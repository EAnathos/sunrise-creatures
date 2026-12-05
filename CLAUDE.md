# Sunrise Creatures

A series of native Rust mods for **Sunrise** (formerly Horizon, a Rust reimplementation of Minecraft Java 26.3): one mandatory
library, **Sunrise Creatures** (`common/`, mod id `creature`), and independent creature mods in `mods/<mod>/` that all
depend on it: `vulture` (tameable, rideable flying vulture), `butterflies` (and moths), `worms`, `fireflies`,
`cyclops`, `fairies`, `scorpions`, `storm_spirits`, `jellyfish`, `flying_fish`, `seagulls`, `ladybugs`, `phasmids`, `dung_beetles`, `sporelins`, `magma_golem`, `elephant`, `toucan`, `blackbirds`, `auk` and `vanilla_bestiary` (Minecraft's creatures in
the guide), and `gecko`, coded and partly tried in game (its climbing, sitting, its egg in the incubator; not yet its spawning, hunting or
breeding), and `living_flowers`, `crocodile`, `aether_maw` and `snow_leopard`, coded but not yet tried in game. The other folders of `mods/` are
planned mods (a spec, a model).

- **Players**: `README.md` and each module's `README.md`. **Developers**: `CONTRIBUTING.md`.
- **Architecture**: `docs/ARCHITECTURE.md` (modules, dependencies, what goes in the library, the single creative tab,
  adding a mod). **Conventions**: `docs/CONVENTIONS.md`. **Sunrise issues** we raised or follow, and our workarounds:
  `docs/SUNRISE-ISSUES.md` (keep it up to date; issues go to sunrise-org/sunrise).
- **Specs**: one `SPECS.md` per module, source of truth for it (✅ decided, ❓ to confirm; §0 is its current status, not a log). A mod's
  spec links to `common/SPECS.md` for shared systems instead of describing them.
- **Rule of two**: a system used (or specified) by two or more mods goes in the library; species content stays in mods.
  Never duplicate a system between mods. No mod requires another: optional content between mods goes through
  conditional recipes (`neoforge:conditions`, `mod_loaded`, `not`).
  Library features tied to some mods (the glass jar: Butterflies, Worms, Fireflies, Fairies, Scorpions, Ladybugs, Phasmids or Dung Beetles;
  the incubator: the mods that lay eggs) switch on through registration and conditional recipes (`neoforge:conditions`, `mod_loaded`).
- **Creative tab**: only the library has one, generated from each module's `module.toml` (`creative` list) by
  `cargo creature tab`. Mods declare no tab.
- **Licence**: the code, data and text under PolyForm Noncommercial 1.0.0 (`LICENSE`); the artwork (models, textures,
  icons, pictures, the generated model code) the author's, all rights reserved (`LICENSE-ART.md`); the sounds CC0.
  Contributions follow `CONTRIBUTING.md`, "Your rights and the project's": no third-party artwork, ever.
- **Language**: everything in the repository is in English (code, comments, docs, commit messages). The game text is
  translated: keep each module's `assets/<id>/lang/en_us.json` and `fr_fr.json` in step. Conversations with the user are
  in English.

## Sunrise

Horizon became Sunrise, and the series now builds for Sunrise only (the last Horizon build is commit `e542ff7`): every
module runs on Sunrise (`ported = true` in a module's `module.toml` turns its code on; a module without it is packaged as content
only). How the port went is in the history (`git show 2c09384:docs/SUNRISE-PORT.md`); what it taught is below.

- This machine's setup (where the launcher, its data and Sunrise's sources are, the test instance's worlds and key
  bindings, the Blockbench install) is not here: it goes in `CLAUDE.local.md` (not committed), which Claude Code reads
  beside this file. Without one, ask rather than guess paths.
- The launcher's data is never modified by hand. The tools find the launcher by `$SUNRISE_LAUNCHER`, the `PATH` or an
  AppImage in the download folder, and its data by `$SUNRISE_LAUNCHER_DATA` or the launcher's default
  (`tools/src/launcher.rs`). The launcher's window reads the instance's version when it opens: restart it after an
  install, or its Play starts the plain Nightly.
- The test instance is the tools' default, `creature-dev` (`--instance <name>` for another). It and its worlds are for
  tests only: killing, destroying or losing anything there is fine (creatures, the player, the inventory). Nothing in
  them needs restoring after a test.
- Agent control: start the game with `sunrise-launcher play --instance <instance> --world <w> --arg --control`, then
  `sunrise-ctl` (in the launcher's data, `launcher/versions/<version>/`): `command`, `screenshot`, `entities`,
  `interact-entity`... Its keys are the keyboard's, as the instance binds them.
- Sources: a checkout of sunrise-org/sunrise (`crates/sunrise-mod-vocab` holds the hook declarations with their docs,
  `docs/modding/src` the modding book). The pinned SDK: `target/sunrise-sdk/` (fetched by
  `cargo creature native-check`; `surface.json` lists the whole API, `mod_api::testing` the fake host for tests).
- A module's root is its package: `sunrise-mod.toml` (id, version, `[native]` pins, `[dependencies] creature`),
  `Cargo.toml` (`sunrise-mod-api` by path from `.sunrise/sdk/`), `src/`, `assets/<id>/`, `data/<id>/sunrise/`; beside it
  the repository's own `module.toml`, `SPECS.md`, `sources/` (Blockbench models, `sounds.toml`).

## Building and testing

- `cargo creature install [--instance <name>] [mod...]` writes the creative tab, packages each module (staged in
  `target/stage/`, zipped to `target/<id>.smod`, checked by `cargo sunrise-mod check`), always with the library: a
  ported module's `.smod` goes in the instance's `sunrise-native-mods/` and the launcher builds the instance's native
  mods (`sunrise-launcher native-build --instance`, which also selects the build); a content-only one goes in its
  `sunrise-mods/`. Each is turned on in the instance's `sunrise-mods.txt` (`mod.<id>:true`): the game loads only those.
  Since launcher 1.1.1, Play refuses a native build whose mods aren't the packages installed in the profile (same
  version and digest): build through the profile, never from a loose folder. The game the instance plays is a
  `native-<rev>-<hash>` build (`sunrise-launcher instance list`).
- A new Nightly is used once prepared: `sunrise-launcher prepare --version <nightly>` takes the game files from the
  local Minecraft install (no sign-in needed), then `sunrise-launcher instance version <instance> <nightly>`.
- Tools are Rust (`tools/`, commands `list`, `tab`, `model`, `preview`, `sounds`, `vanilla`, `pack`, `build`, `check`,
  `native-check`, `install`, `release`; alias in `.cargo/config.toml`; the table in `CONTRIBUTING.md`).
- Publishing: each finished module is a project on Sunrise's registry, registered by its folder (`[registry]` in its
  `module.toml`, its README as the page, its `CHANGELOG.md`). A release is a tag `<id>/v<version>`: the registry's
  shared workflow (`.github/workflows/sunrise-release-<id>.yml`, never edited by hand) builds the folder as committed,
  so its release files (`page.toml`, `page/`, `icon.png`: `cargo creature pages`) and its `Cargo.lock` are committed;
  its README ends with the series' licence section (no copies of the licence files). `cargo creature release` checks and tags; tags are pushed one at a time, the library's first and the
  mods' once it is listed (they build against it from the registry). The steps: `docs/PUBLISHING.md`. A released
  version never changes: a change is a new version.
- The README's banner (`docs/media/`) and the in-game pictures (each module's `page/1-<mod>.jpg`, their only copy:
  the root README's gallery and the registry pages show them) are hand-made: nothing regenerates them.
- Before committing: rustfmt (tools and `src/`, `rustfmt.toml`), Clippy `-D warnings` on the tools,
  `cargo creature check`, `cargo creature native-check` (Clippy and tests of the ported crates on the pinned SDK); CI
  (`.github/workflows/ci.yml`) runs them and `cargo creature build`.
- A native mod's stderr reaches no log: debug by writing to a file.
- Shared state: every mutex is taken with `creature::sync::Locked` (`.locked()`), never held while calling the game,
  a callback or another module; what is kept per creature is a `creature::state::EntityMap`/`EntitySet`, emptied by
  the library when the entity leaves (`docs/CONVENTIONS.md`, "Shared state").
- `ported` and a module's crate agree (`Cargo.toml` and `src/lib.rs` exactly when ported): `cargo creature check`
  and `native-check` refuse a disagreement.
- No em dash in docs or text.

## Known API constraints

- A mod's living entity type can only copy `minecraft:zombie`, `minecraft:villager` or `minecraft:wandering_trader`
  (ours copy the trader, whose behaviour is all goals; the library takes its goals off at join).
- `entity_tick_post` fires only because the library answers `entity_tick_listened`: our behaviours (`creature::body`)
  run there, on the server. A behaviour can't hurt, give effects or set targets: it queues, the tick hook applies.
- Rendering: a mod's `EntityRenderer`, posed at the feet, unturned (`creature::model::living_pose`, `draw`).
- Riding: the rider's keys come from the server `player_input` hook; the rider is the mount's first passenger
  (`controlling_passenger` is empty unless vanilla steers it); `entity_mount` can cancel a dismount.
- `EntityRef::leash_holder` answers `Some(LeashHolder::Unleashed)` for a mob without a lead.
- A payload's string holds at most 4096 bytes (`PAYLOAD_MAX_STRING_BYTES`).
- Hosts are split by side (`ServerHost`, `ClientHost`, `HostSide`); per-type behaviour is a Part
  (`r.entity_part`, `r.item_part`: `use_item`, `use_on`, `tooltip`). A renderer has no host, and a living entity's
  gets none of its synced attachments (sunrise-org/sunrise#6099): per-entity render state is kept in statics by
  entity id (single player; `docs/ARCHITECTURE.md` §8).
- A type only its content file declares has no attribute row: `declare_entity_attributes` (with the JSON's values)
  before `modify_entity_attributes`, or the game crashes at load. Particle keys are handed out at registration only
  (`creature::particles`). `finalize_spawn` gives a mob's spawn reason.
- `entity_interact` runs on both sides: answer on the client too, or the trader's screen opens.
- A client keeps our creatures at their template's size (sunrise-org/sunrise#1134): a creature much taller gets a
  client box through `minecraft:scale` (`creature::mob::scale_client_box`, the cyclops).
- A creature drawn in a screen (`DrawContext::entity`) has the id `u32::MAX` (`creature::model::IN_A_SCREEN`).
- A mod's own key is read with `ClientHost::consume_click` (from `client_tick_post`): `key_mapping_pre` tells only
  vanilla's mappings. Drawn text needs an alpha byte in its colour (`0xFF......`).
- A mod block's container with a `menu` (`r.block_container`) doesn't open it on a right-click
  (sunrise-org/sunrise#7853): the block's `use_without_item` opens it (`PlayerRef::open_menu`, the incubator), with
  the block entity's slots. Its screen is a `MenuPart` (`screen`,
  `screen_draw`, `screen_click` sending a button to `menu_button`); a block entity's client copy has no item slots, so
  what it draws goes through `block_entity_update_tag` (and `block_entity_sync` when it changes).
- A chest menu opened from code (`ServerHost::open_menu`) moves nothing on a click: the mod does, the cursor through
  `MenuRef::cursor` in a transaction (the vulture's screen). A cursor the mod changes reaches the client only with its
  next click (`docs/SUNRISE-ISSUES.md`).

## Sunrise workarounds

Each one is marked in the code with its issue and listed, with its limits and when to drop it, in
`docs/SUNRISE-ISSUES.md` (keep it up to date).

## Models

- Blockbench with jasonjgardner's MCP plugin, the `blockbench` server in `.mcp.json` (Blockbench must be open; the
  versions this machine uses: `CLAUDE.local.md`). `.bbmodel` files in `mods/<mod>/sources/models/`; `cargo creature model <mod>`
  turns `<mod>.bbmodel` into the mod's `src/model.rs`; `cargo creature preview` redraws every model's
  pictures in `docs/models/`, shown by the READMEs and specs (run it after changing a model; `cargo creature check` fails when either is stale).
  A model the game colours itself (a greyscale texture tinted by a morph: the butterfly) is pictured in the look its
  `module.toml`'s `[preview.<model>]` gives (a tint, a pattern texture and its tint); one the game draws turned (the
  toucan's, facing -z) is pictured turned as much (`turn`).
  The `.bbmodel` files and the PNG icons are the sources: no script generates them.
- Sounds: `cargo creature sounds <mod>` cuts a mod's `.ogg` files from freesound downloads as its
  `sources/sounds.toml` says.
