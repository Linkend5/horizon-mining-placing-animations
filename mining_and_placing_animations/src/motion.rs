//! The curves of the hand and arm animations. No game types here.
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Tools and weapons: wind back, then come down.
    Strike,
    /// Everything else: a short push forwards with a twist.
    Push,
}

pub fn style(item: &str) -> Style {
    const TOOLS: [&str; 6] = ["_pickaxe", "_axe", "_shovel", "_hoe", "_sword", ":mace"];
    if TOOLS.iter().any(|end| item.ends_with(end)) {
        Style::Strike
    } else {
        Style::Push
    }
}

/// What to add to a first-person hand: blocks, and degrees (pitch, yaw, roll).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub offset: [f32; 3],
    pub rotation: [f32; 3],
}

/// `swing` and `equip` are the game's (0 to 1; equip 1 is lowered), `seconds`
/// a running clock for the idle movement.
pub fn hand_pose(style: Style, swing: f32, equip: f32, seconds: f32, left: bool) -> Pose {
    let side = if left { -1.0 } else { 1.0 };
    // At rest it floats and sways a little.
    let mut offset = [0.0, 0.012 * (seconds * TAU / 3.0).sin(), 0.0];
    let mut rotation = [0.0, 0.0, side * 2.0 * (seconds * TAU / 4.0).sin()];
    match style {
        Style::Push => {
            let k = (swing * PI).sin();
            offset[1] += 0.03 * k;
            offset[2] -= 0.18 * k;
            rotation[1] += side * 18.0 * k;
            rotation[2] -= side * 12.0 * k;
        }
        Style::Strike if swing < 0.4 => {
            let k = (swing / 0.4 * PI).sin();
            offset[1] += 0.08 * k;
            rotation[0] += 28.0 * k;
        }
        Style::Strike => {
            let k = ((swing - 0.4) / 0.6 * PI).sin();
            offset[2] -= 0.15 * k;
            rotation[0] -= 30.0 * k;
        }
    }
    // A lowered item leaves outwards.
    offset[0] += side * 0.2 * equip;
    rotation[2] -= side * 35.0 * equip;
    Pose { offset, rotation }
}

/// From a fist back along its arm, for the right one (the left mirrors x). The
/// arm comes up from a lower corner of the view and points ahead.
pub const ARM_BACK: [f32; 3] = [0.08, -0.35, 0.6];

/// Where an empty hand's fist is, in view space.
pub fn arm_fist(left: bool, swing: f32, equip: f32) -> [f32; 3] {
    let side = if left { -1.0 } else { 1.0 };
    let k = (swing * PI).sin();
    [
        side * (0.36 - 0.15 * k),
        -0.5 + 0.1 * k - 0.6 * equip,
        -0.9 - 0.3 * k,
    ]
}

/// How far a held item is moved from the game's place to sit at the arm's end.
pub fn reach(left: bool) -> [f32; 3] {
    let side = if left { -1.0 } else { 1.0 };
    [-side * 0.16, 0.3, -0.23]
}

/// Where the fist goes, in the space the game holds an item in, for an item
/// that fills `lo` to `hi` there.
pub fn grip(item: &str, lo: [f32; 3], hi: [f32; 3], left: bool) -> [f32; 3] {
    let side = if left { -1.0 } else { 1.0 };
    // Drawn with a handle towards the lower corner, which is where the fist
    // goes. In other sprites that corner is empty.
    const HANDLED: [&str; 8] = [
        ":fishing_rod", ":stick", ":bone", "_rod", "_on_a_stick", ":bow", ":crossbow", ":trident",
    ];
    if style(item) == Style::Strike || HANDLED.iter().any(|end| item.ends_with(end)) {
        return [side * 0.05, -0.2, -0.07];
    }
    [
        (lo[0] + hi[0]) / 2.0 + side * 0.03,
        lo[1] + 0.03,
        (lo[2] + hi[2]) / 2.0,
    ]
}

/// Seconds a newly held item takes to settle.
pub const SWITCH: f32 = 0.35;

/// What a new item adds `since` seconds after it was taken out: it comes from
/// below and outside, passes its place a little and settles. Tools twist as if
/// unsheathed; anything else gives a small hop as it lands.
pub fn entrance(style: Style, since: f32, left: bool) -> Pose {
    let side = if left { -1.0 } else { 1.0 };
    let u = (since / SWITCH).clamp(0.0, 1.0);
    // 1 to 0 with an overshoot ("ease out back").
    const BACK: f32 = 1.70158;
    let v = u - 1.0;
    let rest = -((BACK + 1.0) * v * v * v + BACK * v * v);
    let mut offset = [side * 0.35 * rest, -0.2 * rest, 0.0];
    let mut rotation = [0.0; 3];
    match style {
        Style::Strike => {
            rotation[1] = side * 40.0 * rest;
            rotation[2] = -side * 75.0 * rest;
        }
        Style::Push => {
            rotation[2] = -side * 25.0 * rest;
            offset[1] += 0.07 * (((u - 0.5) / 0.5).max(0.0) * PI).sin();
        }
    }
    Pose { offset, rotation }
}

/// The game turns a hand about the eye (`T(t) * Rx * Ry * Rz`). This is the `t`
/// that makes it turn about `pivot`, where the hand is, and then move by the
/// pose's offset.
pub fn translation_about(pivot: [f32; 3], pose: &Pose) -> [f32; 3] {
    let turned = turned(pivot, pose.rotation);
    std::array::from_fn(|i| pivot[i] + pose.offset[i] - turned[i])
}

/// Turns a point of view space as the game turns a hand (`Rx * Ry * Rz`).
fn turned(point: [f32; 3], rotation: [f32; 3]) -> [f32; 3] {
    let [rx, ry, rz] = rotation.map(f32::to_radians);
    let mut turned = point;
    for (angle, i, j) in [(rz, 0, 1), (ry, 2, 0), (rx, 1, 2)] {
        let (s, c) = angle.sin_cos();
        (turned[i], turned[j]) = (
            c * turned[i] - s * turned[j],
            s * turned[i] + c * turned[j],
        );
    }
    turned
}

/// Where the fishing line should end once the rod's hand has been moved by
/// `translation` and `rotation`. `end` is where the game ends it, in view space
/// (right, up, and minus the distance ahead); the world is seen with `world`
/// as the tangent of half its vertical field of view, the hand with 70 degrees.
pub fn follow_rod(
    end: [f32; 3],
    translation: [f32; 3],
    rotation: [f32; 3],
    aspect: f32,
    world: f32,
) -> [f32; 3] {
    // How far ahead of the eye the rod's tip is drawn.
    const TIP: f32 = 0.8;
    let hand = 35f32.to_radians().tan();
    let distance = -end[2];
    let screen = [
        end[0] / (distance * world * aspect),
        end[1] / (distance * world),
    ];
    let tip = turned(
        [
            screen[0] * TIP * hand * aspect,
            screen[1] * TIP * hand,
            -TIP,
        ],
        rotation,
    );
    let tip: [f32; 3] = std::array::from_fn(|i| tip[i] + translation[i]);
    [
        tip[0] / (-tip[2] * hand) * distance * world,
        tip[1] / (-tip[2] * hand) * distance * world,
        end[2],
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmKind {
    /// A sword held still.
    Blade,
    Mine,
    Place,
}

/// A third-person arm: pitch, yaw and roll in radians. Negative pitch raises
/// the arm forwards; positive yaw turns the right arm outwards.
pub fn arm_angles(kind: ArmKind, seconds: f32, right: bool) -> [f32; 3] {
    let side = if right { 1.0 } else { -1.0 };
    match kind {
        ArmKind::Blade => [-1.1, side * 0.7, 0.0],
        // From over the shoulder down to the front, every 0.4 s.
        ArmKind::Mine => [-1.7 - 0.9 * (seconds * TAU / 0.4).cos(), side * 0.1, 0.0],
        ArmKind::Place => [-PI / 2.0, -side * 0.1, 0.0],
    }
}
