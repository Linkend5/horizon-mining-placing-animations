fn mpa_cracks(
    model: &horizon_client::models::catalog::BakedModel,
    origin: glam::Vec3,
    translucent: bool,
    stage: horizon_client::breaking::CrackSprite,
    out: &mut Vec<horizon_client_render::render_geometry::Vertex>,
    operation: impl FnOnce(&horizon_client::models::catalog::BakedModel, glam::Vec3, bool, horizon_client::breaking::CrackSprite, &mut Vec<horizon_client_render::render_geometry::Vertex>) -> (),
) {
    let start = out.len();
    operation(model, origin, translucent, stage, &mut *out);
    mod_mining_and_placing_animations::shared::manager()
        .move_cracks(origin.to_array(), out[start..].iter_mut().map(|v| &mut v.pos));
}
