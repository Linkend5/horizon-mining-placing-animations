fn mpa_draw(value: (), game: &Game<'_>, camera: glam::DVec3, alpha: f64, out: &mut Vec<horizon_client_render::render_geometry::Vertex>) {
    crate::game::moving_pistons::mpa_draw::draw(game, camera, alpha, out);
    value
}
