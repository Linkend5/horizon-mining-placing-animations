// A support module inside `horizon_client::game::frame_geometry`: the player's
// arm reaching to a held item, in its own run ahead of the item's.
use horizon_client::first_person::{ItemPose, item_pose};
use horizon_client_render::render_geometry::Vertex;
use glam::Vec3;
use mod_mining_and_placing_animations::motion;

#[derive(Clone, Copy)]
pub struct Hand {
    pub left: bool,
    pub inverse_height: f32,
    pub attack: f32,
    pub partial: f32,
    pub light: u32,
}

pub fn draw(
    game: &super::Game<'_>,
    hand: Hand,
    to_world: glam::Mat4,
    item: &str,
    bounds: (Vec3, Vec3),
    out: &mut Vec<Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    use glam::{Mat4, Quat};
    if game.own_invisible() {
        return;
    }
    let side = if hand.left { -1.0 } else { 1.0 };
    // The arm model's own place: its pivot and its slight turn outwards.
    let model = Mat4::from_translation(Vec3::new(side * -5.0 / 16.0, 2.0 / 16.0, 0.0))
        * Mat4::from_rotation_z(side * 0.1);
    let fist = model.transform_point3(Vec3::new(side * -1.0 / 16.0, 10.0 / 16.0, 0.0));
    let along = model.transform_vector3(Vec3::Y).normalize();
    // Measured from the item: where the fist goes, the arm from below right.
    let (lo, hi) = bounds;
    let grip = Vec3::from_array(motion::grip(item, lo.to_array(), hi.to_array(), hand.left));
    let shoulder = Vec3::new(side * 0.45, -0.35, 0.3).normalize();
    let arm = item_pose(hand.left, hand.inverse_height, hand.attack, ItemPose::Swing)
        * Mat4::from_translation(grip)
        * Mat4::from_quat(Quat::from_rotation_arc(along, -shoulder))
        * Mat4::from_scale(Vec3::splat(0.8))
        * Mat4::from_translation(-fist);
    runs.push((out.len() as u32, 0));
    game.first_person_arm(hand.left, to_world * arm, hand.light, hand.partial, out);
}
