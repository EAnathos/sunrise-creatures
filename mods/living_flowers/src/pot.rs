//! The potted living flowers (SPECS §4).
//!
//! - **Potting**: sneak + right-click a befriended living flower, its friend holding an empty flower pot: it hops in, and
//!   the player gets a potted living flower (`ITEM`, one item whose kind, friend and name are its item data,
//!   `minecraft:custom_data`: `living_flowers: {kind, friend, name}`, its icon its kind's, `Kind::potted`).
//! - **Placed** (a right-click on a block with it): a small block (`BLOCK`) whose block entity holds the flower and draws
//!   it in a flower pot, moving: it sways, turns its bloom to the nearest player and opens its petals when its friend
//!   comes near. It fights nothing, needs nothing, never dies.
//! - **Back out**: sneak + right-click the pot with an empty hand: it hops out, befriended as before, and the empty pot
//!   drops. Breaking the block gives the potted item back (not in creative).
use mod_api::{
    BlockEntityPart, BlockEntitySubmitEvent, BlockEntityUpdateTagEvent, BlockPart, BlockUpdateFlags, ClientHost,
    Compound, Hand, Host, HostSide, InteractionResult, ItemPart, ItemStack, LevelSide, PlayerRef, Registrar,
    ServerHost, SoundSource, Tag, UseOnEvent, UseWithoutItemEvent,
};

use creature::jar::quoted;
use creature::territory::Ground;

use crate::kinds::{self, PATTERNS};

/// The potted living flower item, and the block it is placed as.
pub(crate) const ITEM: &str = "living_flowers:potted_living_flower";
pub(crate) const BLOCK: &str = "living_flowers:living_flower_pot";
/// The key of its data in `minecraft:custom_data`.
const DATA: &str = "living_flowers";
pub(crate) const FLOWER_POT: &str = "minecraft:flower_pot";

/// What a potted living flower holds: its kind (its index), its friend, its name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Potted {
    pub kind: usize,
    pub friend: Option<[i32; 4]>,
    pub name: Option<String>,
}

/// What `data` holds, under `kind`, `friend` and `name` (an item's data) or `Kind`, `Friend` and `Name` (a pot's).
fn read(data: &Compound, [kind, friend, name]: [&str; 3]) -> Option<Potted> {
    let kind = match data.get(&kind.into()) {
        Some(Tag::String(s)) => kinds::index_of(&s.to_string_lossy())?,
        _ => return None,
    };
    let friend = match data.get(&friend.into()) {
        Some(Tag::IntArray(a)) if a.len() == 4 => Some([a[0], a[1], a[2], a[3]]),
        _ => None,
    };
    let name = match data.get(&name.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    };
    Some(Potted { kind, friend, name })
}

/// What a potted living flower item holds.
fn held(stack: &ItemStack) -> Option<Potted> {
    let Some(Tag::Compound(custom)) = stack.components()?.as_nbt().get(&"minecraft:custom_data".into()) else {
        return None;
    };
    let Some(Tag::Compound(data)) = custom.get(&DATA.into()) else {
        return None;
    };
    read(data, ["kind", "friend", "name"])
}

/// A potted living flower item holding `p`: named after its kind ("Potted Living Poppy"), its kind's icon, one to a stack.
fn item(host: &dyn Host, p: &Potted) -> Option<ItemStack> {
    let id = PATTERNS[p.kind].id;
    let friend = p
        .friend
        .map(|f| format!(",friend:[I;{},{},{},{}]", f[0], f[1], f[2], f[3]))
        .unwrap_or_default();
    let name = p
        .name
        .as_deref()
        .map(|n| format!(",name:{}", quoted(n)))
        .unwrap_or_default();
    let snbt = format!(
        "{{id:{item},count:1,components:{{\"minecraft:custom_data\":{{{DATA}:{{kind:{kind}{friend}{name}}}}},\
         \"minecraft:item_model\":{model},\"minecraft:max_stack_size\":1,\
         \"minecraft:item_name\":{{translate:\"item.living_flowers.potted\",with:[{{translate:{look}}}]}}}}}}",
        item = quoted(ITEM),
        kind = quoted(id),
        model = quoted(kinds::kind(p.kind).potted),
        look = quoted(&format!("look.living_flowers.pattern.{id}")),
    );
    host.item_from_snbt(&snbt)
}

/// From the mod's `entity_interact`, on the server: sneak + right-click with an empty flower pot by its friend pots
/// living flower `id` (SPECS §4). Whether it was potted.
pub(crate) fn pot(host: &mut dyn ServerHost, id: u32, player: PlayerRef, hand: Hand) -> bool {
    let Some(friend) = creature::friend::of(id).filter(|f| f.is(player.uuid())) else {
        return false;
    };
    let potted = Potted {
        kind: kinds::index(id),
        friend: Some(friend.uuid),
        name: creature::jar::custom_name(host, id),
    };
    let Some(stack) = item(&*host, &potted) else {
        return false;
    };
    let place = creature::mob::place(&*host, id, 0.4);
    if !host.entity(id).is_some_and(|e| e.discard(host)) {
        return false;
    }
    if let Some((level, at)) = place {
        level.play_sound(
            host,
            "minecraft:block.flowering_azalea.place",
            at,
            SoundSource::Neutral,
            0.8,
            1.2,
            None,
        );
    }
    creature::bestiary::learn(host, player.uuid(), crate::KIND, crate::POT_FACT);
    creature::hand::use_one(host, player, hand);
    creature::hand::give(host, player, stack);
    true
}

/// The potted living flower item: used on a block, it is placed as a pot on the face clicked.
struct PotItem;

#[mod_api::sunrise_part]
impl ItemPart for PotItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(_) => return Some(InteractionResult::Success),
        };
        let potted = held(event.stack)?;
        let player = host.player(event.player)?;
        let level = player.level(&*host)?;
        let at = [
            event.pos[0] + event.face[0],
            event.pos[1] + event.face[1],
            event.pos[2] + event.face[2],
        ];
        if !Ground::new(&*host, level).block(at).ends_with(":air") {
            return Some(InteractionResult::Fail);
        }
        let state = host.block_state_id(BLOCK)?;
        if !level
            .set_block(host, at, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
            .unwrap_or(false)
        {
            return Some(InteractionResult::Fail);
        }
        let mut nbt = Compound::new();
        nbt.insert("Kind".into(), Tag::String(PATTERNS[potted.kind].id.into()));
        if let Some(f) = potted.friend {
            nbt.insert("Friend".into(), Tag::IntArray(f.to_vec()));
        }
        if let Some(n) = &potted.name {
            nbt.insert("Name".into(), Tag::String(n.as_str().into()));
        }
        if let Some(entity) = host.block_entity(level, at) {
            let _ = entity.merge_data(host, nbt);
            let _ = entity.set_changed(host);
        }
        creature::hand::use_one(host, player, event.hand);
        Some(InteractionResult::Success)
    }
}

/// What a placed pot holds: from its block entity's data.
fn in_pot(nbt: &Compound) -> Option<Potted> {
    read(nbt, ["Kind", "Friend", "Name"])
}

/// The pot's block entity: holds its flower, sent to clients, which draw it; sneak + right-click on the pot with an
/// empty hand takes its flower out (SPECS §4).
struct PotEntity;

#[mod_api::sunrise_part]
impl BlockPart for PotEntity {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        if !player.entity().is_shift_key_down(&*host).unwrap_or(false) {
            return None;
        }
        let level = player.level(&*host)?;
        let potted = host
            .block_entity(level, click.pos)
            .and_then(|e| e.data(&*host))
            .and_then(|d| in_pot(&d))?;
        let air = host.block_state_id("minecraft:air")?;
        let at = [
            f64::from(click.pos[0]) + 0.5,
            f64::from(click.pos[1]),
            f64::from(click.pos[2]) + 0.5,
        ];
        let mut nbt = Compound::new();
        if let Some(n) = &potted.name {
            nbt.insert("CustomName".into(), Tag::String(n.as_str().into()));
        }
        let dimension = level.dimension().id(&*host).unwrap_or_default();
        let _ = level.set_block(
            host,
            click.pos,
            air,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
        let id = host.summon(&dimension, crate::KIND, at, nbt)?;
        creature::colours::restore(host, id, &kinds::look(potted.kind));
        if let Some(f) = potted.friend {
            creature::friend::befriend(host, id, creature::friend::uuid(f));
        }
        if let Some(pot) = creature::hand::stack(&*host, FLOWER_POT, 1) {
            creature::hand::drop_stack(host, level, [at[0], at[1] + 0.3, at[2]], pot);
        }
        level.play_sound(
            host,
            "minecraft:block.rooted_dirt.break",
            at,
            SoundSource::Neutral,
            0.8,
            1.2,
            None,
        );
        Some(InteractionResult::Success)
    }
}

/// From the mod's `break_block`: a pot broken gives its potted living flower back (not in creative).
pub(crate) fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let Some(level) = player.level(&*host) else {
        return;
    };
    if Ground::new(&*host, level).block(pos) != BLOCK || player.has_infinite_materials(&*host).unwrap_or(false) {
        return;
    }
    let Some(potted) = host
        .block_entity(level, pos)
        .and_then(|e| e.data(&*host))
        .and_then(|d| in_pot(&d))
    else {
        return;
    };
    if let Some(stack) = item(&*host, &potted) {
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 0.3,
            f64::from(pos[2]) + 0.5,
        ];
        creature::hand::drop_stack(host, level, at, stack);
    }
}

#[mod_api::sunrise_part]
impl BlockEntityPart for PotEntity {
    fn block_entity(&self, _: LevelSide, _: &mut mod_api::BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        draw(host, event.pos, &event.entity.nbt, &mut *event.draw);
    }
}

/// How near its friend makes it open its petals (blocks).
const FRIEND_NEAR: f64 = 4.0;
/// How large it is drawn in its pot: a small flower, a tall one (which stands taller than its pot, as a vanilla tall
/// flower would).
const SMALL: f32 = 0.6;
const TALL: f32 = 0.5;
/// Where the flower stands in the pot (blocks): on its soil, as a vanilla potted flower, its roots in it.
const SOIL: f32 = 3.5 / 16.0;

/// Its petals opening and closing as its friend comes and goes, eased (the library's `Ease`, by the pot's place).
static OPEN: creature::model::Ease = creature::model::Ease::new(10.0);

/// Draws the pot's living flower: standing in the pot, swaying, its bloom turned to the nearest player (the local one),
/// its petals open while its friend is near.
fn draw(host: &dyn ClientHost, pos: [i32; 3], nbt: &Compound, draw: &mut dyn mod_api::BlockEntityDrawContext) {
    let Some(potted) = in_pot(nbt) else {
        return;
    };
    let k = kinds::kind(potted.kind);
    let centre = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    let player = host.local_player();
    let seen = player.and_then(|p| p.entity().position(host));
    let yaw = seen.map_or(0.0, |p| (p[0] - centre[0]).atan2(p[2] - centre[2]).to_degrees() as f32);
    let friend_near = player.is_some_and(|p| {
        potted.friend.is_some_and(|f| creature::friend::uuid(f) == p.uuid())
            && seen.is_some_and(|s| creature::body::distance(s, centre) <= FRIEND_NEAR)
    });
    let time = draw.game_time() as f32 + draw.partial();
    let key = 0x8000_0000 | (pos[0] as u32 & 0x7FF) << 20 | (pos[1] as u32 & 0xFF) << 12 | (pos[2] as u32 & 0xFFF);
    let frame = crate::Frame {
        age: time,
        awake: OPEN.at(key, time, friend_near),
        petals: k.petals,
        ..crate::Frame::default()
    };
    draw.push();
    draw.translate([0.5, SOIL, 0.5]);
    draw.rotate_about([0.0, 1.0, 0.0], yaw, [0.0; 3]);
    draw.scale([if k.tall { TALL } else { SMALL }; 3]);
    let pose = |part: &str| crate::pose(part, &frame);
    creature::model::draw(draw, k.model, k.texture, &pose);
    draw.pop();
}

/// From the mod's `register`: the potted item's part, and the pot's block entity type and part.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let item = r.item_key(ITEM);
    r.item_part(item, PotItem);
    let kind = r
        .block_entity_type("living_flower_pot")
        .blocks(&["living_flower_pot"])
        .build();
    let _ = r.block_entity_part(&kind, PotEntity);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pot_reads_back_what_it_holds() {
        let mut nbt = Compound::new();
        nbt.insert("Kind".into(), Tag::String("rose_bush".into()));
        nbt.insert("Friend".into(), Tag::IntArray(vec![1, 2, 3, 4]));
        nbt.insert("Name".into(), Tag::String("Rosie".into()));
        assert_eq!(
            in_pot(&nbt),
            Some(Potted {
                kind: kinds::ROSE_BUSH,
                friend: Some([1, 2, 3, 4]),
                name: Some("Rosie".into()),
            })
        );
        nbt.insert("Kind".into(), Tag::String("dahlia".into()));
        assert_eq!(in_pot(&nbt), None, "no such kind");
    }
}
