fn mpa_show_immediate(game: &mut Game<'_>) {
    crate::game::world_update::mpa::show(game, true);
}
