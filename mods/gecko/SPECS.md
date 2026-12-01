# Gecko: specification

A planned mod of the **Sunrise Creatures** series for **Sunrise** (Minecraft Java 26.3). This document records an
initial visual proposal; the gecko's species and gameplay are not yet decided.

**Requires** the series' library, Sunrise Creatures (`creature`, [common/SPECS.md](../../common/SPECS.md)).

> ✅ = decided · ❓ = proposal to confirm · numbers are starting values, to balance in game.

## 0. Status

Design started: a first 3D blockout and initial proposals, no mod implementation yet.

- **The gecko model** (`sources/models/gecko.bbmodel`; [front](../../docs/models/gecko-gecko-front.png) and
  [back](../../docs/models/gecko-gecko-back.png) previews): an 18-cube, low-bodied lizard with a broad head, large eyes,
  four splayed legs with wide toe pads, and a long tapering tail. It faces `+z`. Its 64 × 64 texture is a flat-colour
  blockout with a green coat, darker mottling, a pale underside and dark eyes. Green is the chosen base colour; the
  model's exact shade and pattern are still to review.

Next: decide the species, habitat and behaviour, and refine the green coat before implementation.

## 1. Technical context

- **Mod id**: `gecko` ❓. Proposed entity id: `gecko:gecko` ❓. Keep ids stable once they are used in a test world.
- **Dependency**: the series' library `creature` ([common/SPECS.md](../../common/SPECS.md)); no other mod is required.
- **Languages**: source text in English; in-game text in English and French (`en_us.json`, `fr_fr.json`).
- **Model**: Blockbench free-format cube model, facing `+z`, converted with `cargo creature model gecko` when implementation
  begins.
- **Shared systems**: use the library for shared systems. Gecko-specific species behaviour belongs in this mod; do not
  duplicate a system already in the library.

## 2. The gecko ❓

- **Species**: choose a real-world gecko species or keep the design as a generic gecko.
- **Colour** ✅: green. **Appearance proposal** ❓: one small gecko with a pale belly, darker green mottling, large eyes
  and broad toe pads. The shade, pattern and any colour variants are still to decide.
- **Size and hitbox**: to be decided against the model blockout.
- **Health and temperament**: to be decided.
- **Habitat and spawning**: to be decided, including whether it lives in warm biomes, caves or near buildings, and how
  common it should be.
- **Behaviour proposal**: peaceful and able to climb walls; confirm whether it climbs, hides, hunts insects or has a
  different defining behaviour.
- **Sounds**: to be decided. Any added recordings must follow the project's sound licence and provenance rules.

## 3. Player interactions and drops ❓

Decide whether the gecko can be caught, befriended, fed or bred, and whether it has drops or useful items. Do not add a
shared capture or taming system here; use the library if the chosen interaction is already supported there.

## 4. Bestiary ❓

If the gecko is implemented as a creature, its guide page should use the library's bestiary
([common/SPECS.md](../../common/SPECS.md) §7). Decide which habitat and behaviour facts the page reveals.

## 5. In-game validation

After implementation, test in a new world with the series library and Gecko enabled:

- Confirm the model proportions, facing and hitbox from the front, back and sides.
- Check the selected biomes, spawn frequency, behaviour and player interactions.
- Check the bestiary, if the gecko has a page.

## 6. Open questions

- Q1: Which species is the gecko, or should it stay generic?
- Q2: What shade and pattern should its green coat use, and should there be colour variants?
- Q3: Where should it live, and how should it spawn?
- Q4: Should it climb walls, hunt insects, hide, or have another defining behaviour?
- Q5: How large, healthy and common should it be?
- Q6: Should players be able to catch, befriend, feed or breed it?
- Q7: Should it drop anything, make sounds or reveal facts in the bestiary?
