// A support module inside `horizon_client::game::world_update`.
//
// The mesher snapshots the client's chunks when a job is queued. So a block is
// hidden by changing the chunk just before that and putting it back right
// after: the game logic never sees the change.
use horizon_client::chunk::{Light, index};
use horizon_world::registry::BlockStateId;
use mod_mining_and_placing_animations::manager::Manager;
use mod_mining_and_placing_animations::rules::{self, Kind};
use mod_mining_and_placing_animations::shared;
use horizon_assets::resource_source::ResourceSource;
use std::sync::{Arc, Mutex};

/// What a hidden cell is drawn as: water stays water.
fn replacement(game: &super::Game<'_>, state: BlockStateId) -> BlockStateId {
    let registry = &game.pack.assets.registry;
    let waterlogged = registry
        .state(state)
        .and_then(|s| s.properties.get("waterlogged"))
        .is_some_and(|v| v == "true");
    match waterlogged.then(|| registry.default_state("minecraft:water")).flatten() {
        Some(water) => water,
        None => game.world.air,
    }
}

/// The brightest sky and block light at and around `pos`, packed as chunks store it. A
/// solid block's own cell is dark, which would leave the faces around the hole black.
fn neighbour_light(game: &super::Game<'_>, [x, y, z]: [i32; 3]) -> u8 {
    let around = [
        [x, y, z],
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y + 1, z],
        [x, y - 1, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ];
    around.iter().fold(0, |best, p| {
        let light = game.world.light(p[0], p[1], p[2]);
        (best & 0xF0).max(light & 0xF0) | (best & 0x0F).max(light & 0x0F)
    })
}

/// Writes `state` and `light` into the client's chunk. Returns what was there.
fn write(game: &mut super::Game<'_>, [x, y, z]: [i32; 3], state: u32, light: u8) -> Option<(u32, u8)> {
    let chunk = game.world.chunks.get_mut(&(x >> 4, z >> 4))?;
    let chunk = Arc::make_mut(chunk);
    let (lx, lz) = (x & 15, z & 15);
    let section = usize::try_from((y - chunk.min_y()) >> 4).ok()?;
    if section >= chunk.sections.len() {
        return None;
    }
    let previous = (chunk.get(lx, y, lz), chunk.light(lx, y, lz));
    chunk.set(lx, y, lz, state);
    let target = Arc::make_mut(&mut chunk.sections[section]);
    let cell = index(lx, y, lz);
    let cells = Box::new(std::array::from_fn(|i| {
        if i == cell { light } else { target.light.get(i) }
    }));
    target.light = Light::packed(cells);
    Some(previous)
}

/// Marks the sections that see `pos` (one block around it) for meshing.
fn remesh(game: &mut super::Game<'_>, [x, y, z]: [i32; 3]) {
    let Some(min_y) = game.world.chunks.get(&(x >> 4, z >> 4)).map(|c| c.min_y()) else {
        return;
    };
    for dy in -1..=1 {
        let sy = (y + dy - min_y) >> 4;
        if sy < 0 || sy >= game.world.layout().sections() as i32 {
            continue;
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                game.world
                    .dirty_sections
                    .insert(((x + dx) >> 4, sy, (z + dz) >> 4));
            }
        }
    }
}

/// `update_world` is running: the next proto snapshot call is its own, made just
/// before meshing jobs are queued (saving calls that function too, and must see
/// the real blocks).
pub fn arm(game: &super::Game<'_>) {
    // The integrated server of a local world runs these functions too, on its
    // own thread. Its game draws nothing and must not touch the shared state.
    if game.renderer.is_some() {
        shared::arm();
    }
}

pub fn hide_armed(game: &mut super::Game<'_>) {
    if game.renderer.is_some() && shared::disarm() {
        hide(game);
    }
}

/// The block's name, without properties.
fn name<'a>(game: &'a super::Game<'_>, state: u32) -> Option<&'a str> {
    let state = game.pack.assets.registry.state(BlockStateId(state))?;
    Some(&state.name)
}

/// The resource files the animations were last read from.
static SOURCE: Mutex<Option<ResourceSource>> = Mutex::new(None);

/// A resource reload opens a new source.
fn reload(game: &super::Game<'_>) {
    let source = &game.pack.source;
    let mut read = SOURCE.lock().unwrap_or_else(|e| e.into_inner());
    if read.as_ref() == Some(source) {
        return;
    }
    shared::reload(&|name| source.read(name).ok());
    *read = Some(source.clone());
}

/// Drops the animations whose block is gone, and starts the requested ones.
fn update(game: &super::Game<'_>, manager: &mut Manager) {
    reload(game);
    if shared::entered(game.dim.id()) {
        manager.clear();
    }
    manager.keep(|[x, y, z], state| {
        if !game.world.loaded(x, z) {
            return false;
        }
        let now = game.world.block(x, y, z).0;
        let same = name(game, now) == name(game, *state);
        *state = now;
        same
    });
    for (pos, kind) in manager.take_requests() {
        begin(game, manager, pos, kind);
    }
}

/// The other cell of a door, bed or tall plant at `pos`.
fn other_half(game: &super::Game<'_>, pos: [i32; 3], state: u32) -> Option<[i32; 3]> {
    let block = game.pack.assets.registry.state(BlockStateId(state))?;
    let property = |key: &str| block.properties.get(key).map(|v| v.as_str());
    let step = rules::partner(property("half"), property("part"), property("facing"))?;
    let other: [i32; 3] = std::array::from_fn(|i| pos[i] + step[i]);
    let [x, y, z] = other;
    if !game.world.loaded(x, z) {
        return None;
    }
    let there = game.world.block(x, y, z).0;
    (name(game, there) == Some(block.name.as_str())).then_some(other)
}

fn begin(game: &super::Game<'_>, manager: &mut Manager, pos: [i32; 3], kind: Kind) {
    let [x, y, z] = pos;
    if !game.world.loaded(x, z) {
        return;
    }
    let state = game.world.block(x, y, z).0;
    let Some(block) = name(game, state) else {
        return;
    };
    if matches!(block, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") {
        return;
    }
    let in_tag = |tag: &str, block: &str| game.items().block_in_tag(tag, block);
    let Some(animation) = shared::animation(kind, block, &in_tag) else {
        return;
    };
    let other = other_half(game, pos, state);
    for cell in std::iter::once(pos).chain(other) {
        let [x, y, z] = cell;
        let state = game.world.block(x, y, z);
        let hidden_as = replacement(game, state).0;
        if manager.start(cell, state.0, hidden_as, animation.clone())
            && let Some(other) = other
        {
            // Both halves turn about the middle of the whole object.
            let far = if cell == pos { other } else { pos };
            manager.join(cell, std::array::from_fn(|i| (far[i] - cell[i]) as f32 * 0.5));
        }
    }
}

/// The client predicts it placed a block at `pos`. The animation starts at the
/// next `hide`, before that block is first meshed.
pub fn placed(game: &super::Game<'_>, pos: [i32; 3]) {
    if game.renderer.is_some() {
        shared::manager().request(pos, Kind::Placing);
    }
}

/// The client predicts the block at `pos` broke.
pub fn broke(game: &super::Game<'_>, pos: [i32; 3]) {
    if game.renderer.is_some() {
        shared::manager().cancel(pos);
    }
}

/// Before meshing jobs are queued.
pub fn hide(game: &mut super::Game<'_>) {
    // The integrated server's game draws nothing and must keep its world.
    if game.renderer.is_none() {
        return;
    }
    // Never save over cells that are still hidden.
    show(game, false);
    let (dirty, hidden) = {
        let mut manager = shared::manager();
        update(game, &mut manager);
        (manager.take_dirty(), manager.hidden())
    };
    for pos in dirty {
        remesh(game, pos);
    }
    // Light is read before any cell changes.
    let plan: Vec<_> = hidden
        .into_iter()
        .map(|h| (h.pos, h.replacement, neighbour_light(game, h.pos)))
        .collect();
    let mut saved = Vec::new();
    for (pos, replacement, light) in plan {
        if let Some((state, old_light)) = write(game, pos, replacement, light) {
            saved.push(shared::Saved {
                pos,
                state,
                replacement,
                light: old_light,
            });
        }
    }
    shared::save(saved);
}

/// After meshing jobs are queued. `relight`: the light engine ran in between
/// and saw the replacement, so it is asked to run again for those cells.
pub fn show(game: &mut super::Game<'_>, relight: bool) {
    if game.renderer.is_none() {
        return;
    }
    for cell in shared::take_saved() {
        let [x, y, z] = cell.pos;
        if game.world.block(x, y, z).0 != cell.replacement {
            continue;
        }
        write(game, cell.pos, cell.state, cell.light);
        if relight && cell.state != cell.replacement {
            game.world
                .light_edits
                .push(((x, y, z), cell.replacement, cell.state));
        }
    }
}
