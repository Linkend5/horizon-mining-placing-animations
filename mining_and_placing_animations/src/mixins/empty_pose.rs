// The empty main arm, posed like the arms that hold items: the game's own pose
// is taken out of its matrix and ours put in.
fn aa_empty_pose(value: glam::Mat4, left: bool, inverse_height: f32, attack: f32) -> glam::Mat4 {
    let own = horizon_client::first_person::player_arm_pose(left, inverse_height, attack);
    let fist = mod_mining_and_placing_animations::motion::arm_fist(left, attack, inverse_height);
    value * own.inverse() * crate::game::frame_geometry::aa::pose(left, glam::Vec3::from_array(fist))
}
