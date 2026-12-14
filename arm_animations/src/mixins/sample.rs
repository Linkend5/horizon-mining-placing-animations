// Reads how the player moves, once a frame, before the hands are posed.
fn aa_sample(game: &Game<'_>, alpha: f64) {
    if let ::core::option::Option::Some(player) = game.player.as_ref() {
        let step = [
            (player.position.x - game.previous_position.x) as f32,
            (player.position.y - game.previous_position.y) as f32,
            (player.position.z - game.previous_position.z) as f32,
        ];
        let aloft = player.flying || player.fall_flying || player.swimming;
        let on_ground = player.ground.on_ground;
        mod_arm_animations::arms::walked(alpha as f32, step, on_ground, aloft);
    }
}
