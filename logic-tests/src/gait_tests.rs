use crate::gait::{Gait, Punches};

const WALK: f32 = 0.216;

/// Sixty frames a second from `from` to `to` seconds.
fn run(gait: &mut Gait, from: f32, to: f32, speed: f32, rise: f32) {
    let mut t = from;
    while t < to {
        gait.update(t, speed, rise);
        t += 1.0 / 60.0;
    }
}

#[test]
fn standing_still_moves_nothing() {
    let mut gait = Gait::default();
    run(&mut gait, 0.0, 1.0, 0.0, 0.0);
    assert_eq!(gait.sway(false), [0.0; 3]);
}

#[test]
fn walking_swings_the_arms_against_each_other_and_running_more() {
    let reach = |speed| {
        let mut gait = Gait::default();
        let mut most = 0.0f32;
        for i in 0..120 {
            gait.update(i as f32 / 60.0, speed, 0.0);
            let (r, l) = (gait.sway(false)[2], gait.sway(true)[2]);
            assert!((r + l).abs() < 1e-4, "{r} {l}");
            most = most.max(r.abs());
        }
        most
    };
    assert!(reach(WALK) > 0.04);
    assert!(reach(WALK * 1.3) > reach(WALK) * 1.1);
}

#[test]
fn falling_lifts_the_arms_and_landing_dips_them_before_they_recover() {
    let mut gait = Gait::default();
    run(&mut gait, 0.0, 1.0, 0.0, -0.6);
    assert!(gait.sway(false)[1] > 0.05);
    run(&mut gait, 1.0, 1.1, 0.0, 0.0);
    assert!(gait.sway(false)[1] < -0.02);
    run(&mut gait, 1.1, 3.0, 0.0, 0.0);
    assert!(gait.sway(false)[1].abs() < 0.005);
}

#[test]
fn a_teleport_is_not_a_step() {
    let mut gait = Gait::default();
    run(&mut gait, 0.0, 0.5, 500.0, -300.0);
    assert_eq!(gait.sway(false), [0.0; 3]);
}

#[test]
fn bare_fists_take_turns() {
    let mut punches = Punches::default();
    let mut turns = Vec::new();
    for swing in [0.2, 0.6, 1.0, 0.0, 0.3, 0.8, 0.1] {
        punches.update(swing);
        turns.push(punches.second);
    }
    assert_eq!(turns, [false, false, false, false, true, true, false]);
    assert_eq!(punches.split(0.5, true), (0.5, 0.0));
    punches.second = true;
    assert_eq!(punches.split(0.5, true), (0.0, 0.5));
    // With something in the other hand, the bare one does every punch.
    assert_eq!(punches.split(0.5, false), (0.5, 0.0));
}

#[test]
fn flying_fast_keeps_the_arms_still_and_stopping_is_no_landing() {
    let mut gait = Gait::default();
    let mut t = 0.0;
    for (speed, rise) in [(1.0, 0.0), (0.5, -0.6), (0.0, 0.0)] {
        for _ in 0..60 {
            t += 1.0 / 60.0;
            gait.update_from(t, speed, rise, false, true);
            assert_eq!(gait.sway(false), [0.0; 3]);
        }
    }
}

#[test]
fn the_top_of_a_jump_is_not_a_step() {
    let mut gait = Gait::default();
    for i in 0..30 {
        gait.update_from(i as f32 / 60.0, WALK, 0.0, false, false);
        assert_eq!(gait.sway(false)[2], 0.0);
    }
}
