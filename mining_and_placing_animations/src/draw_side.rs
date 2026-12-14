// A support module inside `horizon_client::game::moving_pistons`: the animated
// blocks are drawn each frame the way a block a piston moves is.
use horizon_client_render::render_geometry::Vertex;
use horizon_world::registry::BlockStateId;
use mod_mining_and_placing_animations::manager::Motion;
use mod_mining_and_placing_animations::shared;

pub fn draw(game: &super::Game<'_>, camera: glam::DVec3, alpha: f64, out: &mut Vec<Vertex>) {
    if game.renderer.is_none() {
        return;
    }
    let drawn = {
        let mut manager = shared::manager();
        // A finished one is drawn only until the chunk mesh shows its block.
        manager.retire(|p| game.section_mesh_pending(p));
        manager.drawn(alpha as f32)
    };
    let first = out.len();
    let mut motions = Vec::new();
    for block in drawn {
        let [x, y, z] = block.pos;
        if !game.world.loaded(x, z) {
            continue;
        }
        let start = out.len();
        let motion = crate::game::motion_at(super::Game::MOTION_MOVING_BLOCK, block.pos);
        game.mark_motion(start, motion);
        let cell = glam::DVec3::new(f64::from(x), f64::from(y), f64::from(z));
        let corner = cell - camera;
        let state = BlockStateId(block.state);
        let seed = horizon_core::position::BlockPos::new(x, y, z);
        // Flowers and grass stand a little off their cell's middle.
        let jitter = game.pack.context.tables.offset(state, x, z);
        let jitter = glam::DVec3::from_array(jitter.unwrap_or([0.0; 3]));
        game.moving_block_vertices(state, seed, corner + jitter, out);
        motions.push(Motion {
            pos: block.pos,
            shift: block.shift,
            jitter: jitter.to_array(),
            transform: block.transform,
        });
        // Chests, beds, signs, banners and the like have their own renderer.
        block_entity(game, camera, alpha as f32, block.pos, state, out);
        let origin = (corner.as_vec3() + glam::Vec3::from_array(block.shift)).to_array();
        let m = block.transform;
        for vertex in &mut out[start..] {
            let p: [f32; 3] = std::array::from_fn(|i| vertex.pos[i] - origin[i]);
            vertex.pos = std::array::from_fn(|row| {
                let r = &m[row * 4..row * 4 + 4];
                origin[row] + r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3]
            });
        }
    }
    shared::manager().set_motions(camera.to_array(), motions);
    game.lit_block_entity(first..out.len());
    game.mark_motion(out.len(), 0);
    outline(game, camera, out);
}

/// The selection outline of a moving block, as thin quads facing the camera:
/// the game's own lines can't be turned, so it is told to leave them out.
fn outline(game: &super::Game<'_>, camera: glam::DVec3, out: &mut Vec<Vertex>) {
    let Some(pos) = shared::manager().take_outline() else {
        return;
    };
    let [x, y, z] = pos;
    let state = game.world.block(x, y, z);
    let facts = game.res.facts().get(state);
    let offset = match facts.outline_offset {
        true => game.pack.context.tables.offset(state, x, z),
        false => None,
    }
    .unwrap_or([0.0; 3]);
    let base: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i]) + offset[i]);
    let mut edges: Vec<[f64; 6]> = match game.context_outline(pos, state, true, &game.be_anims) {
        Some(b) => horizon_client::blocks::cube_edges()
            .iter()
            .map(|e| {
                std::array::from_fn(|i| {
                    let k = i % 3;
                    base[k] - offset[k] + b[k] + e[i] * (b[k + 3] - b[k])
                })
            })
            .collect(),
        None => facts
            .outline_edges
            .iter()
            .map(|e| std::array::from_fn(|i| base[i % 3] + e[i]))
            .collect(),
    };
    shared::manager().move_outline(&mut edges);
    let uv = horizon_client::gfx::lightning::white_uv(&game.gui.atlas.font.white());
    for edge in edges {
        let end = |at: usize| {
            (glam::DVec3::new(edge[at], edge[at + 1], edge[at + 2]) - camera).as_vec3() * 0.998
        };
        let (a, b) = (end(0), end(3));
        let middle = (a + b) * 0.5;
        // About the width of the game's line at any distance.
        let side = (b - a).cross(middle).normalize_or_zero() * (middle.length() * 0.0016);
        for corner in [a - side, b - side, b + side, a + side] {
            out.push(Vertex {
                pos: corner.to_array(),
                uv,
                layer: horizon_client::gfx::TRANSLUCENT_PARTICLE_OVERLAY,
                color: u32::from_le_bytes([0, 0, 0, 102]),
                light: 240 | 240 << 8,
                normal: [0; 4],
                glint_uv: [0.0; 2],
            });
        }
    }
}

/// What the block entity renderer draws for `state` at `pos`, if anything, with
/// the block entity's own data (sign text, banner patterns, chest lid).
fn block_entity(
    game: &super::Game<'_>,
    camera: glam::DVec3,
    alpha: f32,
    pos: [i32; 3],
    state: BlockStateId,
    out: &mut Vec<Vertex>,
) {
    let renderer = game.res.block_entity_render();
    if !renderer.renders(state.0) {
        return;
    }
    let anim = |p: [i32; 3], kind| game.block_anim_for(p, kind, alpha);
    let scene = horizon_client::block_entity_render::Scene {
        camera,
        spyglass_outline: false,
        orientation: game.camera_orientation(),
        anim: &anim,
        texts: None,
        partial: alpha,
        game_time: game.world.game_time,
        max_y: game.world.shape.max_y() - 1,
        world: &game.world,
        sprites: &game.gui.atlas.sprites,
        emissive: &game.gui.atlas.emissive,
        translucent_sprites: &game.gui.atlas.translucent,
        atlas_revision: game.gui.atlas.revision,
        nether: game.nether_lighting(),
        lid: &|p: [i32; 3]| game.chest_lid(p, alpha),
        sign: &|p| match game.world.block_entities.get(&(p[0], p[1], p[2])) {
            Some(horizon_client::containers::BlockEntity::Sign(sign)) => Some(sign),
            _ => None,
        },
        sign_revision: Some(game.world.block_entities.sign_revision()),
        banner: &|p, visit| game.visit_banner_layers_at(p, visit),
        skull: &|p| game.skull_skin_at(p),
        glyph: &|c| game.gui.atlas.glyph_cell(c),
        glyphs: game.gui.atlas.font.epoch(),
        font: Some(&game.gui.atlas.font),
        dynamic_visible: None,
    };
    let corner = glam::DVec3::new(f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])) - camera;
    let light = game.world.light(pos[0], pos[1], pos[2]);
    let base = glam::Mat4::from_translation(corner.as_vec3());
    renderer.render_block(&scene, pos, state.0, base, light, out);
}
