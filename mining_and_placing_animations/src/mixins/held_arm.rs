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
        crate::game::frame_geometry::aa::draw(game, hand, to_world, out, runs);
    }
}
