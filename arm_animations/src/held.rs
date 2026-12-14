// A support module inside `horizon_client::game::frame_geometry`: the player's
// arm reaching to a held item, in its own run ahead of the item's.
use horizon_client_render::render_geometry::Vertex;
use glam::Vec3;
use mod_arm_animations::motion;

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
    view: glam::Mat4,
    frame: glam::Mat4,
    item: &str,
    bounds: (Vec3, Vec3),
    out: &mut Vec<Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    use glam::{Mat4, Quat};
    let grip = {
        let (lo, hi) = bounds;
        Vec3::from_array(motion::grip(item, lo.to_array(), hi.to_array(), hand.left))
    };
    // The arm goes where the grip goes but keeps pointing ahead: turned with a
    // swung or eaten item it shows its end as a huge block.
    let fist = view.inverse().transform_point3(frame.transform_point3(grip));
    arm(game, hand, view, fist, out, runs);
}

/// The view the arms are drawn in: the game's hand sway, without what either
/// hand does, so one hand's movement never moves the other.
pub fn view(game: &super::Game<'_>, partial: f32) -> glam::Mat4 {
    game.sway.to_world(partial, &game.view)
}

/// Whether the item in hand `off` is one that is eaten or drunk.
pub fn eats(game: &super::Game<'_>, off: bool) -> bool {
    use horizon_core::use_animation::UseAnimation;
    let items = game.visible_hand_items();
    items[usize::from(off)].as_ref().is_some_and(|stack| {
        matches!(
            game.item_use_state(stack).animation(),
            UseAnimation::Eat | UseAnimation::Drink
        )
    })
}

/// The arm of an empty hand, ahead of the eye.
pub fn draw_empty(
    game: &super::Game<'_>,
    hand: Hand,
    to_world: glam::Mat4,
    out: &mut Vec<Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    let fist = Vec3::from_array(motion::arm_fist(hand.left, hand.attack, hand.inverse_height))
        + Vec3::from_array(mod_arm_animations::arms::sway(hand.left));
    arm(game, hand, to_world, fist, out, runs);
}

/// The matrix that puts the game's arm model with its fist at `at` in `frame`.
pub fn pose(left: bool, at: Vec3) -> glam::Mat4 {
    use glam::{Mat4, Quat};
    let side = if left { -1.0 } else { 1.0 };
    // The arm model's own place: its pivot and its slight turn outwards.
    let model = Mat4::from_translation(Vec3::new(side * -5.0 / 16.0, 2.0 / 16.0, 0.0))
        * Mat4::from_rotation_z(side * 0.1);
    let fist = model.transform_point3(Vec3::new(side * -1.0 / 16.0, 10.0 / 16.0, 0.0));
    let along = model.transform_vector3(Vec3::Y).normalize();
    let [x, y, z] = motion::ARM_BACK;
    let back = Vec3::new(side * x, y, z).normalize();
    Mat4::from_translation(at)
        * Mat4::from_quat(Quat::from_rotation_arc(along, -back))
        * Mat4::from_scale(Vec3::splat(0.9))
        * Mat4::from_translation(-fist)
}

fn arm(
    game: &super::Game<'_>,
    hand: Hand,
    frame: glam::Mat4,
    at: Vec3,
    out: &mut Vec<Vertex>,
    runs: &mut Vec<(u32, i32)>,
) {
    if game.own_invisible() {
        return;
    }
    runs.push((out.len() as u32, 0));
    let m = frame * pose(hand.left, at);
    game.first_person_arm(hand.left, m, hand.light, hand.partial, out);
}
