// The empty main arm, posed like the arms that hold items: the game's own pose
// is taken out of its matrix and ours put in.
fn aa_empty_pose(
    value: glam::Mat4,
    game: &Game<'_>,
    left: bool,
    inverse_height: f32,
    attack: f32,
) -> glam::Mat4 {
    let own = horizon_client::first_person::player_arm_pose(left, inverse_height, attack);
    let both_bare = game.visible_hand_items()[1].is_none();
    let (swing, _) = mod_arm_animations::arms::fists(attack, both_bare);
    let fist = mod_arm_animations::motion::arm_fist(left, swing, inverse_height);
    let sway = mod_arm_animations::arms::sway(left);
    let at = glam::Vec3::from_array(fist) + glam::Vec3::from_array(sway);
    value * own.inverse() * crate::game::frame_geometry::aa::pose(left, at)
}
