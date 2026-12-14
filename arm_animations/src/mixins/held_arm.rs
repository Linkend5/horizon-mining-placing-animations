// Draws the arm under a held item. Not while the item is in use: eating, drawing
// a bow and the like keep the game's look.
fn aa_held_arm(
    game: &Game<'_>,
    left: bool,
    inverse_height: f32,
    attack: f32,
    using: bool,
    to_world: glam::Mat4,
    partial: f32,
    light: u32,
    state: &horizon_client::item_render::ItemRenderState,
    out: &mut Vec<horizon_client_render::render_geometry::Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    if !using {
        let hand = crate::game::frame_geometry::aa::Hand {
            left,
            inverse_height,
            attack,
            partial,
            light,
        };
        // The game's `stack` comes from a `let ... else`, which a mixin can't read.
        let off = left != game.settings.main_hand_left;
        let items = game.visible_hand_items();
        let item = items[usize::from(off)].as_ref().map_or("", |s| &*s.item);
        crate::game::frame_geometry::aa::draw(
            game,
            hand,
            to_world,
            item,
            state.bounding_box(),
            out,
            runs,
        );
        // Both arms stay in view: the off hand's too while it holds nothing.
        if !off && items[1].is_none() {
            let other = crate::game::frame_geometry::aa::Hand {
                left: !left,
                inverse_height: 0.0,
                attack: 0.0,
                partial,
                light,
            };
            crate::game::frame_geometry::aa::draw_empty(game, other, to_world, out, runs);
        }
    }
}
