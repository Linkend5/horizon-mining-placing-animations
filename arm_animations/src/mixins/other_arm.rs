// With both hands empty the game draws one arm; this draws the other.
fn aa_other_arm(
    game: &Game<'_>,
    left: bool,
    to_world: glam::Mat4,
    partial: f32,
    light: u32,
    out: &mut Vec<horizon_client_render::render_geometry::Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    if game.visible_hand_items()[1].is_none() {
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
