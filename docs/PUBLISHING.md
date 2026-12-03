# Publishing the series

The series is published on Sunrise's registry ([playsunrise.net/mods](https://playsunrise.net/mods), its data in
[sunrise-org/sunrise-mods](https://github.com/sunrise-org/sunrise-mods)), as Sunrise's guide says
([Publishing your mod](https://playsunrise.net/docs/publish-a-mod)): each module is its own project, a `native-mod`,
registered by its package folder (`common`, `mods/<id>`; the repository's registration is sunrise-mods'
`registry/repositories/1449407242.toml`). What a listed project promises is that registry's
[MOD-POLICY.md](https://github.com/sunrise-org/sunrise-mods/blob/main/MOD-POLICY.md): the right to publish everything
in it under its licence, no Minecraft game files (our packages hold only our own namespaces), nothing hidden. Ours:
the code under PolyForm Noncommercial 1.0.0, the artwork the author's under its own terms, the sounds CC0; the
manifests' `license` is `PolyForm-Noncommercial-1.0.0 AND LicenseRef-SunriseCreatures-Art`. The registry asks for
nothing more, and PolyForm Noncommercial only that a copy comes with its terms or their URL and the Required Notice:
so each published module's README, which its package carries and its page shows, ends with the series' licence section
(the Required Notice and the two licences' links, `tools/src/release.rs`, `LICENCE`; `cargo creature check` holds it),
rather than copies of `LICENSE` and `LICENSE-ART.md` in every folder.

## How a release works

A release is a tag, `<id>/v<version>` (`creature/v0.3.5`, `vulture/v0.2.4`), pushed to GitHub. It runs the module's
workflow, `.github/workflows/sunrise-release-<id>.yml` (written by `cargo sunrise-mod release setup`, which rewrites it
when the registry's shared workflow moves: never edit it by hand), which calls the registry's shared release workflow:

1. it checks out the tagged commit and runs `cargo sunrise-mod check --release <tag>` then `build` in the module's
   folder, as it is in git (our `cargo creature pack` plays no part): the `.smod` holds the source, its `Cargo.lock`
   and `uses.json`, never a compiled library, and a page bundle comes beside it;
2. a separate job attests both files (a GitHub artifact attestation naming this repository and the shared workflow)
   and publishes them as a GitHub release of this repository, named after the tag;
3. the registry's bot sees the release within the hour and opens a pull request on sunrise-mods (the release and the
   project's page); its checks run (formats, hashes, attestations, a scan of the source, a build on Linux and a
   compile check on Windows and macOS), a reviewer reads the code for malware, and once merged the release is listed
   for the game builds it fits. Players' launchers build it from its source for their own game.

A mod's build fetches the library from the registry (`[dependencies] creature`): **a mod is released only once the
library version it needs is listed**, or its workflow fails at the check (`creature ^0.3.5: no project in the Sunrise
mod registry provides it`). Release the library first, wait for its pull request to merge, then the mods.

## What a published module has

Everything the workflow needs is committed in the module's folder:

- **`module.toml`'s `[registry]`** (the repository's, not packaged): its one-line `summary` (25 to 160 characters),
  1 to 8 `categories` from a mod's list (`tools/src/release.rs`, `CATEGORIES`, as sunrise-mods'
  `registry/categories.toml`), its `icon` (one of its models, its picture in `docs/models/`, or a PNG by its path) and
  its `screenshots` (1 to 8, PNG, JPEG, or a WebP the tool turns into a JPEG; at most 5 MiB each): first its in-game
  picture, kept in its own `page/` as `1-<mod>.jpg` (its only copy, which the root README's gallery shows too; the
  Vanilla Bestiary's page takes the library's, `common/page/1-bestiary.jpg`), then its models' pictures (from
  `docs/models/`, generated: their page copies are written by `pages`). A module without the table is not published
  (the planned mods).
- **Its release files**, written from those by `cargo creature pages` (never by hand; `cargo creature check` fails
  when one is stale): `page.toml` (the summary, the categories, the pictures, and the README as the description: its
  title and its image lines left out, its links made absolute at the version's tag; a 0.x version's page opens with a
  "Beta" line, the series being in beta until 1.0), `page/<n>-<name>.png|.jpg` (the pictures) and `icon.png` (its
  page's and the game's Mods screen's).
- **`README.md`** ending with the series' licence section (above).
- **`Cargo.toml`'s `exclude`**: Sunrise packs a module's folder as `cargo package` does (since its tool of
  2026-11-26), so the repository's own files (`module.toml`, `SPECS.md`, `sources/`, `page/`) are excluded there;
  `cargo creature check` holds it. The library's 0.4.0 package was made before and carries `module.toml` and
  `SPECS.md`: harmless, gone with its next version.
- **`Cargo.lock`**, committed: a native release carries it, and a stale one fails the registry's scan. Cargo writes it
  (`cargo generate-lockfile` in the folder, once `cargo sunrise-mod check` has fetched the SDK).
- **`sunrise-mod.toml`**: its `name`, `version`, `authors`, `license`, `description`, `homepage` and `issues`, its
  `[native]` pin (the registry accepts a release only for a build Sunrise published) and its `[dependencies]`.
- **`CHANGELOG.md`**: a section per version (`## 0.1.0`).
- **Its release workflow** (above): `cargo creature check` fails without it.

## A new module

Since 2026-11-27 a new package folder of this repository needs no registration of its own: its first release, once its
workflow is committed, creates its project (the Toucan's, `9SYOjvcc`; a registration issue is answered "already
registered"). Before that, a new mod was registered once, before its first release: its folder with its release files committed and pushed
(`cargo sunrise-mod release setup` in it writes its workflow; then `cargo creature pages`, its `Cargo.lock`), it is
added to the repository's registration by a "Register a repository" issue on sunrise-mods (or the form at
[playsunrise.net/mods/submit](https://playsunrise.net/mods/submit)) naming **only the new folder**: the check reads
every folder named, and a list of all of them runs out of time (#609, the Magma Golem's). Its registration pull
request gives it a project ID; once merged, it is released as the others, after the library version it needs is
listed. The registry's maintainers add it to the collection.

## Releasing a version

You need the newest `cargo sunrise-mod` (the `mod-tool` release: "Newest tool from main" in Sunrise's
[Install the mod tool](https://github.com/sunrise-org/sunrise/blob/main/docs/modding/src/start/install-tool.md);
`cargo sunrise-mod self-update` keeps it current).

1. **Version.** `cargo creature bump <patch|minor|major> <module...>`: it raises the version in the module's
   `sunrise-mod.toml` (its only version: every crate's `Cargo.toml` stays `0.0.0`), adds its `CHANGELOG.md` section
   and writes its release files again (the page's links follow the version's tag). Write the section (`cargo creature
   check` refuses the placeholder the command leaves), and raise a mod's `[dependencies] creature` to the library
   version whose API it uses. A released version never changes: any change, even one byte, is a new version.
2. **Check.** `cargo creature check` and `cargo creature native-check`, and try the module in game
   (`cargo creature install`). Commit, and push `main`.
3. **Tag.** `cargo creature release [module...]` (default: every published module): on a clean checkout, for each
   version not tagged yet, it requires the changelog section, the release files up to date and the lock committed,
   runs `cargo sunrise-mod check --release <tag>` (the workflow's first step), and tags. It prints the pushes.
4. **Push the tags one at a time** (GitHub starts no workflow for more than three tags pushed at once, nor for a tag
   pushed with the commit that adds its workflow): the library's first; the mods' once the library's release is
   listed. Watch each run under the repository's Actions, then the registry's pull request on sunrise-mods.

Sunrise's own `cargo sunrise-mod release patch` does steps 1, 3 and 4 for a single package, but writes no changelog
section nor page, and pushes the tag with the branch: use `cargo creature bump` and `cargo creature release`.

A release whose workflow failed can be run again: delete its tag (`git tag -d <tag>`,
`git push origin :refs/tags/<tag>`) and its draft GitHub release if one was made, fix, commit, then tag again. Once
the release is published (the GitHub release made), its version is spent.

## The page

A project's page (its summary, description, categories, pictures, icon) comes with each release: the registry's pull
request for a release updates it. Change it in `module.toml`, the README or the pictures, run `cargo creature pages`,
and it is shown with the next version.

## The collection

The Sunrise Creatures collection (`4pggl9jF`) groups the series' projects in the registry's Discover under one card.
It is ours to curate: the registry takes a change to it only from the account that owns every member (Sunrise's guide,
[Group your mods into a collection](https://playsunrise.net/docs/collections)). Its files are kept here, in
`collection/` (`collection.toml`: its name, summary, description and members by project ID; `icon.png`). A new module,
once registered (its project ID in sunrise-mods' `registry/repositories/1449407242.toml`), is added as a
`[[member]]` and the description mentions it; then, in `collection/`, `cargo sunrise-mod collection --check` checks it
with the registry's rules, and `cargo sunrise-mod collection` pushes it to the branch `collection-4pggl9jF` of our fork
of sunrise-mods and prints the link that opens its pull request. A maintainer merges it. History: the registry's
maintainers made it ([#325](https://github.com/sunrise-org/sunrise-mods/pull/325), restored by
[#330](https://github.com/sunrise-org/sunrise-mods/pull/330) after [#329](https://github.com/sunrise-org/sunrise-mods/pull/329));
the Magma Golem and the Elephant are the first members we add ([#626](https://github.com/sunrise-org/sunrise-mods/pull/626)), then the Toucan ([#663](https://github.com/sunrise-org/sunrise-mods/pull/663)), then the Auk and the
Blackbirds.

## Updates and takedowns

An update is a new version through the same steps. A released file can't be replaced or removed; a bad one is taken
down by the registry (`registry/revoked.toml` on sunrise-mods), which turns it off in players' launchers.

## Released

On the new registry (since 2026-11-24): each release is the GitHub release `<id>/v<version>` of this repository.

| Version | What | Registry |
|---|---|---|
| library 0.3.5, Butterflies 0.1.3, Cyclops 0.1.4, Dung Beetles 0.1.3, Fairies 0.1.4, Fireflies 0.1.3, Flying Fish 0.1.3, Jellyfish 0.1.2, Ladybugs 0.1.1, Phasmids 0.1.1, Scorpions 0.1.3, Seagulls 0.1.2, Sporelins 0.1.2, Storm Spirits 0.2.1, Vanilla Bestiary 0.1.3, Vulture 0.2.4, Worms 0.1.4 | The first releases on the new registry: locks, tree climbers, the licence in every package | [#269](https://github.com/sunrise-org/sunrise-mods/pull/269) (library), [#278](https://github.com/sunrise-org/sunrise-mods/pull/278) (Butterflies), [#306–#320](https://github.com/sunrise-org/sunrise-mods/pull/306) (other mods), all merged; collection [#330](https://github.com/sunrise-org/sunrise-mods/pull/330), merged |
| library 0.4.0, Butterflies 0.1.4, Cyclops 0.1.5, Dung Beetles 0.1.4, Fairies 0.1.5, Fireflies 0.1.4, Flying Fish 0.1.4, Jellyfish 0.1.3, Ladybugs 0.1.2, Phasmids 0.1.2, Scorpions 0.1.4, Seagulls 0.1.3, Sporelins 0.1.3, Storm Spirits 0.2.2, Vanilla Bestiary 0.1.4, Vulture 0.2.5, Worms 0.1.5 (2026-11-26) | Per-creature state, the library structs' DEFAULTs, the licence in the READMEs, the cleanup; spawning fixes (phasmids, sporelins at night and in the rain) | [#590](https://github.com/sunrise-org/sunrise-mods/pull/590) (library), [#591–#606](https://github.com/sunrise-org/sunrise-mods/pull/591) (the mods), all merged |
| library 0.4.1, Vanilla Bestiary 0.1.5, Magma Golem 0.1.0 (new) (2026-11-26) | The bestiary's species met of all and the unmet as shadows; the Magma Golem (registered by [#613](https://github.com/sunrise-org/sunrise-mods/pull/613), project `o7DGgKeA`), and what it brought to the library (`pick`, `draw_attached`, `living_pose_upright`, particles) | [#611](https://github.com/sunrise-org/sunrise-mods/pull/611) (library), [#614](https://github.com/sunrise-org/sunrise-mods/pull/614) (Vanilla Bestiary), [#615](https://github.com/sunrise-org/sunrise-mods/pull/615) (Magma Golem), all merged |
| library 0.4.2 (2026-11-26) | Vanilla feathers in place of the mods' own | [#617](https://github.com/sunrise-org/sunrise-mods/pull/617), merged |
| library 0.4.3, Elephant 0.1.0 (new), Vulture 0.2.6, Sporelins 0.1.4, Magma Golem 0.1.1 (2026-11-26) | The Elephant (registered by [#619](https://github.com/sunrise-org/sunrise-mods/pull/619), project `ZnPqHvTo`), and what moved to the library for it from the Vulture and the Sporelins (stats, following on foot, riders, packs and the screen, growth and breeding); the Magma Golem's own sounds | [#620](https://github.com/sunrise-org/sunrise-mods/pull/620) (library), merged; the mods' opened by the registry's bot, under review |
| library 0.4.4, Magma Golem 0.1.2, Vanilla Bestiary 0.1.6 (2026-11-27) | The guide's view: Minecraft's small creatures shown larger, the camel husk the camel's size, the Magma Golem standing awake; the Toucan's items in the library's tab | [#657](https://github.com/sunrise-org/sunrise-mods/pull/657) (library), [#658](https://github.com/sunrise-org/sunrise-mods/pull/658) (Magma Golem), merged; [#662](https://github.com/sunrise-org/sunrise-mods/pull/662) (Vanilla Bestiary), under review |
| Toucan 0.1.0 (new) (2026-11-27) | The Toucan; no registration needed: a registered repository's new package folder gets its project with its first release (its registration issue [#656](https://github.com/sunrise-org/sunrise-mods/issues/656) was answered "already registered"), project `9SYOjvcc` | [#661](https://github.com/sunrise-org/sunrise-mods/pull/661), merged; into the collection: [#663](https://github.com/sunrise-org/sunrise-mods/pull/663), merged |
| library 0.4.5, Auk 0.1.0 (new), Blackbirds 0.1.0 (new), Seagulls 0.1.4, Toucan 0.1.1, Dung Beetles 0.1.5, Elephant 0.1.1, Fairies 0.1.6, Sporelins 0.1.5, Vulture 0.2.7 (2026-12-01) | The whistle and the friends' wandering; floating seabirds and perching birds moved to the library for the Auk and the Blackbirds (projects made by their first releases); the dung beetle upright in its jar | (to come: the library's first, then the mods once it is listed) |

On the old registry (2026-11-18 to 2026-11-24, deleted with the new launcher; its entries, signed with the series'
minisign key, are in this repository's history, `registry/` before 2026-11-24):

| Version | What | Registry |
|---|---|---|
| library 0.1.1, the eight mods 0.1.0 (2026-11-18) | First releases, signed; GitHub releases `<id>-<version>` (pre-releases) | [sunrise-org/sunrise-mods#10](https://github.com/sunrise-org/sunrise-mods/pull/10), merged 2026-11-18; the collection [#13](https://github.com/sunrise-org/sunrise-mods/pull/13), made by the registry's maintainers |
| library 0.2.0, Vulture 0.2.0, Storm Spirits 0.1.0 (new), the other mods 0.1.1 (2026-11-19) | Sunrise's 2026-11-19 Nightly, the vulture's screen, Storm Spirits; signed (one password per run) | [sunrise-org/sunrise-mods#19](https://github.com/sunrise-org/sunrise-mods/pull/19), merged 2026-11-19; Storm Spirits into the collection: [#20](https://github.com/sunrise-org/sunrise-mods/pull/20) |
| library 0.3.0, Jellyfish 0.1.0 (new), Storm Spirits 0.2.0, Vulture 0.2.1, the other mods 0.1.2 (2026-11-21) | Sunrise's 2026-11-20 Nightly, water creatures, the Jellyfish, packages with `uses.json` | [sunrise-org/sunrise-mods#34](https://github.com/sunrise-org/sunrise-mods/pull/34), merged; the Jellyfish into the collection: [#35](https://github.com/sunrise-org/sunrise-mods/pull/35) |
| library 0.3.1, Flying Fish 0.1.0 (new), Vulture 0.2.2 (2026-11-21) | `prey::when_caught`, the Flying Fish, the Vulture's fixes from #34's review | [sunrise-org/sunrise-mods#36](https://github.com/sunrise-org/sunrise-mods/pull/36), merged 2026-11-20; the Flying Fish into the collection: [#37](https://github.com/sunrise-org/sunrise-mods/pull/37) |
| library 0.3.2, Seagulls 0.1.0 (new), Vulture 0.2.3, Flying Fish 0.1.1, Jellyfish 0.1.1, Fairies 0.1.3 (2026-11-22) | The Seagulls; what two mods shared moved to the library (flight, food on the ground, feather recipes, helpers) | [sunrise-org/sunrise-mods#50](https://github.com/sunrise-org/sunrise-mods/pull/50), merged 2026-11-21; the Seagulls into the collection: [#51](https://github.com/sunrise-org/sunrise-mods/pull/51) |
| library 0.3.3 and 0.3.4, Ladybugs 0.1.0, Phasmids 0.1.0, Dung Beetles 0.1.0 and 0.1.1, Sporelins 0.1.0 (new), Flying Fish 0.1.2, Seagulls 0.1.1 (2026-11-22) | Four new mods; creeping, the tree and pasture rules, filled jars in the creative tab; the fish and the seagulls wander, the seagulls along the coast; in-game pictures on every creature mod's page (the review asked) | [sunrise-org/sunrise-mods#55](https://github.com/sunrise-org/sunrise-mods/pull/55), merged 2026-11-22; the four new mods added to the collection by the registry's maintainers |
| The new licence on every page (2026-11-22) | Code PolyForm Noncommercial 1.0.0, artwork the author's | [sunrise-org/sunrise-mods#67](https://github.com/sunrise-org/sunrise-mods/pull/67), merged 2026-11-22 |
| Worms 0.1.3, Cyclops 0.1.3, Dung Beetles 0.1.2, Sporelins 0.1.1 (2026-11-22) | Chickens eat worms; a beetle's ball to the player who took it; a sporelin's stew day saved; the licence files in the packages | [sunrise-org/sunrise-mods#68](https://github.com/sunrise-org/sunrise-mods/pull/68), merged 2026-11-22 |
