// With both hands empty the game draws one arm; this draws the other.
fn aa_other_arm(
    game: &Game<'_>,
    left: bool,
    attack: f32,
    partial: f32,
    light: u32,
    out: &mut Vec<horizon_client_render::render_geometry::Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    if game.visible_hand_items()[1].is_none() {
        let other = crate::game::frame_geometry::aa::Hand {
            left: !left,
            inverse_height: 0.0,
            attack: mod_arm_animations::arms::fists(attack, true).1,
            partial,
            light,
        };
        crate::game::frame_geometry::aa::draw_empty(game, other, crate::game::frame_geometry::aa::view(game, partial), out, runs);
    }
}
