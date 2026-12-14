use crate::motion::{
    ArmKind, Pose, SWITCH, Style, arm_angles, arm_fist, entrance, grip, reach, hand_pose, style, translation_about,
};

const PI: f32 = std::f32::consts::PI;

#[test]
fn tools_and_weapons_strike_everything_else_pushes() {
    for item in [
        "minecraft:diamond_pickaxe",
        "minecraft:iron_axe",
        "minecraft:golden_shovel",
        "minecraft:stone_hoe",
        "minecraft:netherite_sword",
        "minecraft:mace",
    ] {
        assert_eq!(style(item), Style::Strike, "{item}");
    }
    for item in ["minecraft:stone", "minecraft:totem_of_undying", "minecraft:waxed_copper_block"] {
        assert_eq!(style(item), Style::Push, "{item}");
    }
}

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-4, "{a} != {b}");
}

#[test]
fn a_still_hand_at_time_zero_is_not_moved() {
    let p = hand_pose(Style::Push, 0.0, 0.0, 0.0, false);
    for i in 0..3 {
        close(p.offset[i], 0.0);
        close(p.rotation[i], 0.0);
    }
}

#[test]
fn a_swing_ends_where_it_began() {
    for style in [Style::Push, Style::Strike] {
        let (a, b) = (hand_pose(style, 0.0, 0.0, 1.0, false), hand_pose(style, 1.0, 0.0, 1.0, false));
        for i in 0..3 {
            close(a.offset[i], b.offset[i]);
            close(a.rotation[i], b.rotation[i]);
        }
    }
}

#[test]
fn a_strike_winds_back_then_comes_down() {
    assert!(hand_pose(Style::Strike, 0.2, 0.0, 0.0, false).rotation[0] > 10.0);
    assert!(hand_pose(Style::Strike, 0.65, 0.0, 0.0, false).rotation[0] < -15.0);
}

#[test]
fn a_push_goes_forward() {
    assert!(hand_pose(Style::Push, 0.5, 0.0, 0.0, false).offset[2] < -0.1);
}

#[test]
fn an_item_being_lowered_leaves_outwards() {
    let (r, l) = (
        hand_pose(Style::Push, 0.0, 1.0, 0.0, false),
        hand_pose(Style::Push, 0.0, 1.0, 0.0, true),
    );
    assert!(r.offset[0] > 0.1 && r.rotation[2] < -20.0);
    close(l.offset[0], -r.offset[0]);
    close(l.rotation[2], -r.rotation[2]);
}

#[test]
fn a_new_item_comes_from_below_and_outside() {
    for left in [false, true] {
        let side = if left { -1.0 } else { 1.0 };
        let p = entrance(Style::Push, 0.0, left);
        assert!(p.offset[0] * side > 0.25 && p.offset[1] < -0.1);
    }
}

#[test]
fn a_new_item_passes_its_place_and_settles() {
    assert!(entrance(Style::Push, SWITCH * 0.6, false).offset[0] < -0.01);
    for style in [Style::Push, Style::Strike] {
        for since in [SWITCH, 5.0, f32::INFINITY] {
            let p = entrance(style, since, false);
            for i in 0..3 {
                close(p.offset[i], 0.0);
                close(p.rotation[i], 0.0);
            }
        }
    }
}

#[test]
fn tools_twist_more_than_blocks_and_blocks_hop() {
    assert!(entrance(Style::Strike, 0.0, false).rotation[2] < entrance(Style::Push, 0.0, false).rotation[2] - 30.0);
    assert!(entrance(Style::Push, SWITCH * 0.75, false).offset[1] > 0.03);
}

#[test]
fn the_left_hand_mirrors_the_right() {
    let (r, l) = (
        hand_pose(Style::Push, 0.4, 0.2, 0.7, false),
        hand_pose(Style::Push, 0.4, 0.2, 0.7, true),
    );
    close(l.offset[0], -r.offset[0]);
    close(l.offset[1], r.offset[1]);
    close(l.rotation[0], r.rotation[0]);
    close(l.rotation[1], -r.rotation[1]);
    close(l.rotation[2], -r.rotation[2]);
}

/// The game draws with `T(t) * Rx * Ry * Rz`; the hand turns about its own place.
#[test]
fn the_translation_keeps_the_pivot_in_place() {
    let pivot = [0.56, -0.52, -0.72];
    let pose = Pose { offset: [0.1, 0.2, -0.3], rotation: [30.0, -40.0, 50.0] };
    let t = translation_about(pivot, &pose);
    let [rx, ry, rz] = pose.rotation.map(f32::to_radians);
    let mut p = pivot;
    for (angle, i, j) in [(rz, 0, 1), (ry, 2, 0), (rx, 1, 2)] {
        let (s, c) = angle.sin_cos();
        (p[i], p[j]) = (c * p[i] - s * p[j], s * p[i] + c * p[j]);
    }
    for i in 0..3 {
        close(p[i] + t[i], pivot[i] + pose.offset[i]);
    }
}

#[test]
fn a_held_blade_points_outwards_and_forwards() {
    let right = arm_angles(ArmKind::Blade, 0.0, true);
    let left = arm_angles(ArmKind::Blade, 0.0, false);
    assert!(right[0] < -0.5 && right[1] > 0.4);
    close(left[0], right[0]);
    close(left[1], -right[1]);
}

#[test]
fn mining_raises_over_the_shoulder_and_comes_down() {
    let top = arm_angles(ArmKind::Mine, 0.0, true)[0];
    let bottom = arm_angles(ArmKind::Mine, 0.2, true)[0];
    assert!(top < -PI * 0.75, "{top}");
    assert!(bottom > -PI * 0.4, "{bottom}");
}

#[test]
fn placing_reaches_forwards() {
    close(arm_angles(ArmKind::Place, 0.0, true)[0], -PI / 2.0);
}

#[test]
fn an_unmoved_rod_keeps_the_games_line() {
    let end = [3.0, -0.5, -8.0];
    let moved = crate::motion::follow_rod(end, [0.0; 3], [0.0; 3], 1.8, 0.7);
    for i in 0..3 {
        close(moved[i], end[i]);
    }
}

/// The hand is drawn at 70 degrees of view, the line at the player's own; what
/// must match is where they are on screen.
#[test]
fn the_line_follows_a_raised_rod() {
    let (aspect, world) = (1.8_f32, 1.0_f32);
    let hand = 35f32.to_radians().tan();
    let moved = crate::motion::follow_rod([1.0, 0.0, -10.0], [0.0, 0.3, 0.0], [0.0; 3], aspect, world);
    close(moved[0], 1.0);
    close(moved[2], -10.0);
    // 0.3 up at the tip's depth of 0.8, seen at the line's distance of 10.
    close(moved[1], 0.3 / (0.8 * hand) * 10.0 * world);
}

#[test]
fn a_handled_item_is_held_by_its_handle() {
    for item in ["minecraft:iron_sword", "minecraft:fishing_rod", "minecraft:stick", "minecraft:bow"] {
        let p = grip(item, [-0.3, -0.1, -0.1], [0.3, 0.5, 0.1], false);
        for (a, b) in p.iter().zip([0.05, -0.2, -0.07]) {
            close(*a, b);
        }
    }
}

#[test]
fn anything_else_is_held_from_under_its_middle() {
    // A raised, thin shape: the fist goes up with it.
    let (lo, hi) = ([-0.1, 0.05, -0.2], [0.3, 0.15, 0.0]);
    let r = grip("minecraft:oak_trapdoor", lo, hi, false);
    close(r[0], 0.13);
    close(r[1], 0.08);
    close(r[2], -0.1);
    close(grip("minecraft:lantern", lo, hi, true)[0], 0.07);
}

#[test]
fn an_empty_arm_reaches_ahead_from_its_lower_corner() {
    let (r, l) = (arm_fist(false, 0.0, 0.0), arm_fist(true, 0.0, 0.0));
    assert!(r[0] > 0.2 && r[1] < -0.4 && r[2] < -0.7);
    close(l[0], -r[0]);
    close(l[1], r[1]);
    close(l[2], r[2]);
}

#[test]
fn a_punch_goes_forward_and_inwards_and_a_lowered_arm_drops() {
    let rest = arm_fist(false, 0.0, 0.0);
    let punch = arm_fist(false, 0.5, 0.0);
    assert!(punch[2] < rest[2] - 0.2 && punch[0] < rest[0] - 0.1);
    assert!(arm_fist(false, 0.0, 1.0)[1] < rest[1] - 0.5);
}

#[test]
fn a_held_item_moves_ahead_and_inwards_on_either_side() {
    let (r, l) = (reach(false), reach(true));
    assert!(r[0] < 0.0 && r[2] < -0.2);
    close(l[0], -r[0]);
    close(l[1], r[1]);
    close(l[2], r[2]);
}
