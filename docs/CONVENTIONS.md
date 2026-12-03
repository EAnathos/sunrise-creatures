# Development conventions

Rules shared by every module of the Sunrise Creatures series ([ARCHITECTURE.md](ARCHITECTURE.md)).

## Language

- Everything in the repository is in **English**: code, comments, docs, specs, commit messages.
- The game text is translated: every module keeps `assets/<id>/lang/en_us.json` and `fr_fr.json` in step (same keys).
- No em dash in the docs: use a colon, a semicolon, a comma or parentheses (`cargo creature check` refuses one).

## Ids and namespaces

- A module's mod id is its folder name, `[a-z0-9_]`, plural for a family of creatures (`butterflies`, `worms`) and
  singular for one species (`vulture`). The library is `creature`.
- A module only declares content in **its own namespace** (the game refuses two mods owning one namespace). Shared things
  live in `creature:`, species things in the mod's namespace: `creature:glass_jar`, `cyclops:cyclops_eye`.
- Names: `<species>` for an entity (`vulture:vulture`, `cyclops:cyclops`), `<species>_spawn_egg`, `<species>_egg`
  for a real egg, `<thing>` for an item. Entity texture paths: `<id>:entity/<species>/<variant>`.
- Lang keys follow vanilla: `entity.<id>.<name>`, `item.<id>.<name>`, `block.<id>.<name>`,
  `subtitles.entity.<id>.<sound>`. Only the library has an `itemGroup` key.
- Sounds: `<id>:entity.<species>.<sound>` in the module's `sounds.json`.
- Ids are permanent once a test world uses them: renaming breaks saves.

## Specs

- One `SPECS.md` per module, the source of truth for it; series-wide rules live in `docs/`. A mod's spec does not
  describe a library system: it links to `common/SPECS.md` and gives only its parameters (numbers, items, species).
- Markers: ✅ decided, ❓ proposal to confirm. Numbers are starting values, balanced in game.
- §0 is the status: what the module does today (tested in game unless said), then what is left. It describes the
  current state, not its history: no dated log (the history is git's, and a release's notes).
- A playable module's spec ends with "Testing in game" (what to try after a change, in which world), then the open
  questions, struck through once answered with the answer.

## Code

- Native code follows the vulture's style: module docs (`//!`) explain the mechanism and link the spec section, Sunrise
  internals that are relied on are named, with the issue of any workaround (docs/SUNRISE-ISSUES.md). Rust 1.99.1 (pinned by the launcher), edition 2024.
- A native crate depends only on `sunrise-mod-api` (the pinned SDK) and, for a mod, the library (`creature`). The tools
  (`tools/`) are a separate crate with their own lock.
- Server logic stays apart from rendering (multiplayer comes later).
- A mixin injection's helper file holds exactly one private function, named `<mod>_<injection id>` (helpers it
  needs go inside it); the launcher leaves the whole mod out otherwise, which `cargo creature install` reports.
- Generated files say so in their first line and are never edited by hand: `model.rs` (from `.bbmodel`), the shared
  creative tab, the library's `recipes.rs` (from the modules' recipes), the Vanilla Bestiary's `game_data.rs` (from
  Minecraft's jar).
- Before adding a system to a mod, check the library; before writing one that a second mod will need, put it in the
  library (ARCHITECTURE.md §3).

### Library structs

A mod configures the library's systems with its structs (`Creeping`, `Soaring`, `Light`, `Species`, `Spawning`...),
mostly as `static` literals. A field the library adds to one would break every mod already built against it (a
published mod builds against the newest library its `^0.x` allows), so:

- each settings struct of the library has `pub const DEFAULT` (its neutral values), and a new field gets a default
  there;
- a mod's literal of one ends with `..Type::DEFAULT`, even when it gives every field (each mod allows
  `clippy::needless_update` for it); `cargo creature check` lists a literal without it (`tools/src/literals.rs`, which
  reads the types from the library's `DEFAULT`s);
- the small records that won't grow (a `Colour`, a `Pattern`, a `Fact`, a `Size`, a `Look`, a `Variety`, a `Scheme`,
  the generated models' `Part` and `Cube`) have none.

### Shared state

Hooks, behaviours and renderers share per-creature state through `static` mutexes (keyed by entity id: single player).

- Lock with `creature::sync::Locked` (`MAP.locked()`), never `lock().unwrap()`: a mutex poisoned by a panic the game
  contained (a Part's) is taken as the panic left it, and counted in later crash reports, rather than turning every
  later tick into a second crash.
- Hold a lock as briefly as possible. Never call the game (a host, a draw context), a mod's callback (a `fn` or closure
  stored or passed in) or another module's function while holding one: copy what is needed out, release, call, then
  lock again to write back (checking the state didn't change meanwhile when that matters). Watch for temporaries:
  `MAP.locked().insert(id, e.health(host))` holds the lock while `health` runs, and an `if let` or `match` on
  `MAP.locked()...` holds it through the whole block.
- Two locks at once only in one order, everywhere.
- What is kept about each creature lives in a `creature::state::EntityMap<T>` or `EntitySet` (a static, locked with
  `.locked()`), never a `Mutex<BTreeMap<u32, _>>`: the library's `entity_leave_level` drops an entity from all of them,
  so a module writes no cleanup of its own for an entity that is gone; and when a world opens or closes, it empties
  them all (`state::forget_all`), since entity ids start over with each world. What must end at a creature's death (a dying
  creature still ticks and is drawn until it leaves) is the module's `living_death`'s. `AROUND.set(id, v)` and
  `AROUND.get_or_default(id)` write and copy out one entry in a single short lock.
- What behaviours ask the module's tick to do (eat an item, befriend, teach a fact: what a behaviour can't do itself)
  is a `creature::queue::Queue<Action>` (`push` from the behaviour, `take` from the tick), never a hand-made
  `Mutex<Vec<_>>`. A behaviour's "one time in N" is `m.chance(n)` (`Body::chance`).
- A fix to this gets a test that would deadlock or fail without it (the SDK's `mod_api::testing::FakeHost` is there
  for the tests, `cargo creature native-check`).

## Formatting, lint and checks

All three run in CI (`.github/workflows/ci.yml`) on every push to `main` and every pull request; run them before
committing:

```sh
cargo fmt --manifest-path tools/Cargo.toml                                   # format the tools
find common mods -path '*/src/*' -not -path '*/.sunrise/*' -name '*.rs' -print0 | xargs -0 rustfmt --edition 2024   # format the modules' code
cargo clippy --manifest-path tools/Cargo.toml --all-targets -- -D warnings   # lint the tools
cargo creature check                                                         # the repository's consistency
cargo creature native-check                                                  # Clippy and tests of the modules' crates
```

- **rustfmt** with `rustfmt.toml` (edition 2024, 120 columns, as the rest of the repository). Generated models carry
  `#[rustfmt::skip]`.
- **Clippy** with warnings as errors, on the tools and, with `cargo creature native-check`, on the modules' crates
  against the pinned SDK (with their tests). `cargo creature install` builds them into the game.
- **`cargo creature check`**: the shared tab is up to date, manifests carry the module's id, every crate's version is
  `0.0.0` (the module's is its manifest's), every pin is the series' Sunrise revision, mods depend on the library and
  on what they require, each module's `ported` agrees with its crate (ported: a `Cargo.toml` and a `src/lib.rs`; not:
  neither, so no code is left unbuilt), the mods' literals of the library's settings structs end with
  `..Type::DEFAULT`, a published module's release files, README licence section, lock, changelog section (not the
  `bump` placeholder) and release workflow, tab items exist, JSON parses, `en_us` and `fr_fr` have the same keys, no
  em dash in the docs. `native-check` refuses to run on a `ported` disagreement too.
- CI then builds every module (`cargo creature build`) and keeps the `.smod` files as an artifact.

## Assets

- Models: Blockbench, "free" format, box UV, one root group, no rotated cubes (rotate groups). 64×64 textures unless a
  larger mob needs more.
- Sounds: CC0 only (freesound.org, licence checked), sources listed in the module's `sources/sounds.toml`.
- Recipes: each one has its recipe book advancement (`advancement/recipes/<tab>/<recipe>.json`, unlocked by having
  one of its ingredients), or the recipe book never shows it. A feather in a recipe is `minecraft:feather`.

## Versions and commits

- Semver per module, its version its `sunrise-mod.toml`'s alone, raised by `cargo creature bump` (ARCHITECTURE.md §6).
  One Sunrise pin for the series, moved by `cargo creature pin` (docs/SUNRISE-ISSUES.md, "Moving the pin").
- A commit touches one module when it can; a library change and the mod changes that need it go together.
