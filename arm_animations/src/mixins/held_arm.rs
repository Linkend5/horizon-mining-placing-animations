// Draws the arm under a held item. Food and drinks keep it while taken; other
// uses, such as drawing a bow, keep the game's look.
fn aa_held_arm(
    game: &Game<'_>,
    left: bool,
    inverse_height: f32,
    attack: f32,
    using: bool,
    frame: glam::Mat4,
    partial: f32,
    light: u32,
    state: &horizon_client::item_render::ItemRenderState,
    out: &mut Vec<horizon_client_render::render_geometry::Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    // Food keeps its arm on the way to the mouth; a drawn bow and the like
    // keep the game's look.
    let off = left != game.settings.main_hand_left;
    let eating = using && crate::game::frame_geometry::aa::eats(game, off);
    mod_arm_animations::arms::eating(eating);
    if !using || eating {
        let hand = crate::game::frame_geometry::aa::Hand {
            left,
            inverse_height,
            attack,
            partial,
            light,
        };
        // The game's `stack` comes from a `let ... else`, which a mixin can't read.
        let items = game.visible_hand_items();
        let item = items[usize::from(off)].as_ref().map_or("", |s| &*s.item);
        crate::game::frame_geometry::aa::draw(
            game,
            hand,
            crate::game::frame_geometry::aa::view(game, partial),
            frame,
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
            crate::game::frame_geometry::aa::draw_empty(game, other, crate::game::frame_geometry::aa::view(game, partial), out, runs);
        }
    }
}
