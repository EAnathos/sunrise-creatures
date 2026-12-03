# Contributing to Sunrise Creatures

How the repository is organised, how to build and test the mods, and the rules a change follows. Players: see the
[README](README.md).

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): the modules, their dependencies and responsibilities, what goes in the
  library (the rule of two), the creative tab, building, adding a mod.
- [docs/CONVENTIONS.md](docs/CONVENTIONS.md): ids, translations, specs, code and assets conventions.
- [docs/PUBLISHING.md](docs/PUBLISHING.md): publishing the series on Sunrise's registry (pages, versions, releases).
- [docs/SUNRISE-ISSUES.md](docs/SUNRISE-ISSUES.md): the Sunrise issues we raised or follow, their status, and the
  workaround each one left in our code. Keep it up to date.
- One `SPECS.md` per module, the source of truth for it, its §0 the current status (the library's:
  [common/SPECS.md](common/SPECS.md)).

## Repository

| Path | Contents |
|---|---|
| `common/` | The library, `creature`: its package at the root (`sunrise-mod.toml`; `Cargo.toml` and `src/`, the crate `mod-creature`; `assets/creature/`, `data/creature/`: the jar, the guide, the creative tab, translations), `module.toml`, `SPECS.md` |
| `mods/<mod>/` | One mod: its package at the root (`sunrise-mod.toml`; `Cargo.toml` and `src/`, the crate `mod-<mod>`; `assets/<mod>/`, `data/<mod>/`: entities, items, recipes, loot, spawns, textures, sounds, translations), `sources/` (`models/*.bbmodel`, `sounds.toml`), `module.toml`, `SPECS.md`, `README.md` (its page for players) |
| `tools/` | The build tools, `cargo creature <command>` |
| `docs/` | Series-wide documentation |
| `.github/workflows/ci.yml` | CI (below) |
| `.github/actions/install-sunrise-mod/` | The CI's install of the signed mod tool, shared by its jobs |
| `.github/dependabot.yml` | Dependabot (below) |

Generated files are committed and checked by `cargo creature check`: the creative tab
(`common/data/creature/sunrise/creative_tab/creature.json`), each model's Rust (`src/model*.rs`) and
the models' pictures (`docs/models/`). Never edit them by hand.

## Build and test

You need the [Sunrise launcher](https://playsunrise.net) (signed in, with a test instance, here `creature-dev`; any
name works with `--instance`), Rust, the newest signed `cargo sunrise-mod` (the one the registry's release workflow
runs: Sunrise's [Install the mod tool](https://github.com/sunrise-org/sunrise/blob/main/docs/modding/src/start/install-tool.md),
"Newest tool from main"; `cargo sunrise-mod self-update` keeps it current), `sunrise-stage` at the series' pinned
Sunrise revision (CI's `SUNRISE_REV`: packaging writes each package's `uses.json` with it), and ffmpeg to remake the
sounds.

```sh
REV=94256510f74e6843754e0a93fd9e4da7e45b1056   # .github/workflows/ci.yml, SUNRISE_REV
cargo install --locked --git https://github.com/sunrise-org/sunrise --rev $REV sunrise-mod-api-gen --bin sunrise-stage
cargo creature install                                   # the library and every mod, in creature-dev
cargo creature install vulture --instance my-instance    # one mod (with the library and what it requires)
```

The tools find the launcher by `$SUNRISE_LAUNCHER`, else `sunrise-launcher` on the `PATH`, else a
`sunrise-launcher*.AppImage` in your download folder, `~/Downloads`, `~/Applications`, `~/.local/bin` or `~/bin`; its
data by `$SUNRISE_LAUNCHER_DATA`, else `$XDG_DATA_HOME/sunrise` or `~/.local/share/sunrise`.

`install` writes the creative tab and packages each module (staged in `target/stage/`, zipped to `target/<id>.smod`).
A module whose Rust is on Sunrise's API (`ported = true` in its `module.toml`) is installed in the instance's
`sunrise-native-mods/` and built by the launcher with the instance's other native mods (`sunrise-launcher native-build
--instance`, a few seconds once its tools are downloaded), which also makes that build the one the instance plays; a
content-only module goes in the instance's `sunrise-mods/`. Each is turned on in the instance's `sunrise-mods.txt`. Then
press **Play** on the instance.

The modules are **pinned** to one Sunrise build, the same for every module (`[native] sunrise` and `mixins` in
`sunrise-mod.toml`, CI's `SUNRISE_REV`); the launcher fetches that build's SDK and compiles against it.

| Command | What it does |
|---|---|
| `cargo creature list` | The library and the mods, with their status |
| `cargo creature tab` | Writes the series' creative tab from the modules' `module.toml`, and the library's recipe table (`recipes.rs`, for the guide's Items tab) from their recipe files |
| `cargo creature model <mod> [model]` | Converts a Blockbench model (`sources/models/`) into Rust (`src/model.rs`, or `model_<model>.rs`) |
| `cargo creature preview` | Redraws visible model parts in `docs/models/` (hidden Blockbench groups stay hidden; the pictures are shown by the READMEs and specs), a tinted or turned one as its `module.toml`'s `[preview.<model>]` says |
| `cargo creature sounds <mod> [folder]` | Cuts a mod's `.ogg` files from freesound downloads (default `sounds-src/`, any sample rate), as its `sources/sounds.toml` says |
| `cargo creature vanilla [jar]` | Writes the Vanilla Bestiary's `game_data.rs` from Minecraft's jar (default: the launcher's 26.3): natural spawns, drops, breeding foods |
| `cargo creature pack <module>` | Stages a module's package in `target/stage/` and zips it into `target/<id>.smod` |
| `cargo creature build [mod...]` | Packages and checks (`cargo sunrise-mod check`) the library and the mods into `target/dist/`, without installing |
| `cargo creature check` | The repository's consistency: tab, manifests, pins, crates, the library's structs in the mods (`..Type::DEFAULT`), published modules' release files, translations, JSON, generated files, sounds (events, files, subtitles), recipe book advancements, docs ([docs/CONVENTIONS.md](docs/CONVENTIONS.md)) |
| `cargo creature native-check [sdk]` | Clippy and the unit tests on every ported crate against the pinned Sunrise SDK (fetched into `target/sunrise-sdk/`) |
| `cargo creature install [--instance <name>] [mod...]` | Builds and installs, then runs the instance's native build |
| `cargo creature pages [module...]` | Writes the published modules' release files in their folders: `page.toml` (from `[registry]` and the README), `page/` (the pictures), `icon.png` ([docs/PUBLISHING.md](docs/PUBLISHING.md)) |
| `cargo creature bump <patch\|minor\|major> <module...\|all>` | A new version of each module: its `sunrise-mod.toml` raised, a `CHANGELOG.md` section to write, its release files again ([docs/PUBLISHING.md](docs/PUBLISHING.md)) |
| `cargo creature pin [commit]` | Moves the whole series to another Sunrise build (the current Nightly by default): Sunrise's `cargo sunrise-mod pin` on the library, which reports what of the API changed, then its `[native]` in every module, CI's `SUNRISE_REV` and the `REV` above ([docs/SUNRISE-ISSUES.md](docs/SUNRISE-ISSUES.md), "Moving the pin") |
| `cargo creature release [module...]` | Checks each published module's new version as the registry's release workflow will (`cargo sunrise-mod check --release`), tags it `<id>/v<version>` and prints the pushes ([docs/PUBLISHING.md](docs/PUBLISHING.md)) |

## Before committing

- `rustfmt` on the tools and the modules' `src/` (`rustfmt.toml`), Clippy with `-D warnings` and the tests on the tools
  (`cargo test`) and the native crates (`cargo creature native-check`), `cargo creature check`.
- A new recipe comes with its recipe book advancement (`advancement/recipes/<tab>/<name>.json`, unlocked by one of its
  ingredients and rewarding it), or the recipe book never shows it; `cargo creature check` says which lack one. A
  feather in a recipe is `minecraft:feather`.
- A new sound: its source in the mod's `sources/sounds.toml`, `cargo creature sounds <mod>`, its event in `sounds.json`
  with a subtitle in both languages. Until a module has its own, an event may name the game's sound files
  (`minecraft:mob/ravager/hurt1`, pitched in `sounds.json`): the game ships them, nothing is copied.
- Pure logic (aiming, conversions, text built for the game) gets a unit test beside it (`#[cfg(test)]`).
- After a native change: `cargo creature install` and a test in game, along the module's test list (its `SPECS.md`,
  "Testing in game").
- After a model change: `cargo creature model <mod> [model]` and `cargo creature preview`.
- Everything in the repository is in English. The game text is translated: keep each module's
  `assets/<id>/lang/en_us.json` and `fr_fr.json` in step. No em dash anywhere.
- A change to a module updates its `SPECS.md` §0 (the current status, not a log) and, when players see it, its
  `README.md`.

CI (`.github/workflows/ci.yml`) runs all of this on every push and pull request, then builds every module and keeps the
files as an artifact.

Dependabot (`.github/dependabot.yml`) opens weekly pull requests for the CI's actions (all in one) and the tools' Rust
dependencies (minor and patch updates in one, each major one apart); CI checks them like any other. The native crates
are left out: Sunrise, their only dependency, is pinned for the whole series and moved by hand.

The tools' dependencies are audited by [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
(`.github/workflows/dependencies.yml`, configured by `tools/deny.toml`) on every push and pull request, and each
Monday: known vulnerabilities and unmaintained crates (the RustSec advisories, as `cargo audit` reads them), the
licences we accept, and the crates' sources. Locally: `cargo deny --manifest-path tools/Cargo.toml check`
(`cargo install --locked cargo-deny`).

## Rules of the series

- **The rule of two**: a system used by two or more mods goes in the library; species content stays in its mod. Never
  duplicate a system between mods.
- **No mod requires another**: optional content between mods goes through conditional recipes
  (`neoforge:conditions`, `mod_loaded`, `not`). A library feature some mods need (the glass jar) switches on with them.
- **One creative tab**, the library's, generated from each module's `module.toml` (`creative` list). Mods declare none.
- **Sunrise issues**: a missing API or a bug becomes an issue on
  [sunrise-org/sunrise](https://github.com/sunrise-org/sunrise/issues) and a workaround marked in the code with its
  issue, listed in `docs/SUNRISE-ISSUES.md`.

Adding a mod: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), "Adding a mod".

## Your rights and the project's

The code, data and text are under the [PolyForm Noncommercial License 1.0.0](LICENSE); the artwork (models,
textures, icons, pictures) is the author's, all rights reserved ([LICENSE-ART.md](LICENSE-ART.md)); the sounds are
CC0 recordings. A contribution has to fit that, so before you open a pull request:

- **You have the right to submit it.** Everything in it is your own work, or third-party material you may share
  (below). Sign off each commit (`git commit -s`): it certifies the
  [Developer Certificate of Origin](https://developercertificate.org); a check on every pull request
  (`.github/workflows/sign-off.yml`) refuses a commit without it.
- **Your code, data and text** are licensed under the project's code licence, and you allow the author (EAnathos) to
  license them under other terms too, so the series' licence can change without asking every contributor again.
- **Third-party material is named.** Say in the pull request where each piece comes from and under which licence. Code:
  only under a licence that allows it here (MIT, Apache-2.0, BSD, Zlib, CC0 and the like), its notice kept. Sounds:
  CC0 only, listed in the module's `sources/sounds.toml` (docs/CONVENTIONS.md). Models, textures and other artwork:
  none; the project's artwork is only its own.
- **Artwork you submit** (a model, a texture, an icon, a picture) must be your own original work, not traced or adapted
  from someone else's (another mod, a resource pack, Minecraft's own textures). By submitting it you transfer its
  copyright to the author, EAnathos, or, where the law doesn't allow a transfer, grant them an exclusive, perpetual,
  irrevocable, worldwide and free licence to it, with the right to license it to others and to change its terms; it
  then falls under [LICENSE-ART.md](LICENSE-ART.md) like the rest. You are credited for it (the module's README and
  changelog), and you may still show it in your own portfolio.

A pull request whose rights are unclear is not merged until they are.
