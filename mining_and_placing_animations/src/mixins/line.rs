// The game's `fishing_line` with one change: in first person the own line ends on
// the tip of the animated rod.
fn mpa_line(game: &Game<'_>, alpha: f64, size: [u32; 2]) -> Vec<Line> {
    let mut own = game
        .hook_position(alpha)
        .zip(game.rod_hand_position(alpha, size));
    if let ::core::option::Option::Some((_, end)) = own.as_mut()
        && let ::core::option::Option::Some(player) = game.player.as_ref()
        && game.camera_type.is_first_person()
    {
        let feet = game.previous_position.lerp(player.position, alpha);
        let eye = glam::DVec3::new(
            feet.x,
            feet.y + f64::from(player.dimensions.eye_height),
            feet.z,
        );
        let forward = glam::DVec3::from_array(view_vector(game.yaw, game.pitch));
        let right = forward.cross(glam::DVec3::Y).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let from_eye = *end - eye;
        let seen = [
            from_eye.dot(right) as f32,
            from_eye.dot(up) as f32,
            -from_eye.dot(forward) as f32,
        ];
        let aspect = size[0] as f32 / size[1].max(1) as f32;
        // The field of view the game uses to place this point.
        let world = ((game.settings.fov as i32 as f32).to_radians() / 2.0).tan();
        let [x, y, z] = mod_mining_and_placing_animations::arms::line_end(seen, aspect, world);
        *end = eye + right * f64::from(x) + up * f64::from(y) - forward * f64::from(z);
    }
    let width = horizon_client::gfx::outline_width(size[0]);
    let mut lines = Vec::new();
    for (hook, hand) in own.into_iter().chain(game.remote_hook_ends(alpha)) {
        let offset = (hand - (hook + glam::DVec3::new(0.0, 0.25, 0.0))).as_vec3();
        let point = |a: f32| {
            let y = offset.y * (a * a + a) * 0.5 + 0.25;
            hook + glam::Vec3::new(offset.x * a, y, offset.z * a).as_dvec3()
        };
        lines.extend((0..16).map(|i| Line {
            start: point(i as f32 / 16.0).to_array(),
            end: point((i + 1) as f32 / 16.0).to_array(),
            color: 0xFF00_0000,
            width,
        }));
    }
    lines
}
