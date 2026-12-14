fn mpa_placed(game: &Game<'_>, pos: &horizon_core::position::BlockPos) {
    crate::game::world_update::mpa::placed(game, [pos.x, pos.y, pos.z]);
}
