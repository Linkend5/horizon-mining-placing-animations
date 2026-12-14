use crate::manager::{Manager, Motion};

/// A quarter turn about Y, then up by 0.25.
const TURN: [f32; 12] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.25, -1.0, 0.0, 0.0, 0.0];

fn motion(pos: [i32; 3]) -> Motion {
    Motion {
        pos,
        shift: [0.5, 0.0, 0.5],
        jitter: [0.0; 3],
        transform: TURN,
    }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}

#[test]
fn the_outline_of_an_animated_block_moves_with_it() {
    let mut manager = Manager::default();
    manager.set_motions([0.0; 3], vec![motion([2, 3, 4])]);
    // Two edges of the cube at 2,3,4: opposite ones, so the middle is the cell's.
    let mut edges = [[2.0, 3.0, 4.0, 3.0, 3.0, 4.0], [2.0, 4.0, 5.0, 3.0, 4.0, 5.0]];
    manager.move_outline(&mut edges);
    // Corner 2,3,4 is (-0.5, 0, -0.5) from the pivot; turned it is (-0.5, 0, 0.5).
    close(edges[0][0], 2.0);
    close(edges[0][1], 3.25);
    close(edges[0][2], 5.0);
    close(edges[0][3], 2.0);
    close(edges[0][5], 4.0);
}

#[test]
fn another_blocks_outline_stays() {
    let mut manager = Manager::default();
    manager.set_motions([0.0; 3], vec![motion([2, 3, 4])]);
    let mut edges = [[7.0, 3.0, 4.0, 8.0, 3.0, 4.0]];
    manager.move_outline(&mut edges);
    assert_eq!(edges, [[7.0, 3.0, 4.0, 8.0, 3.0, 4.0]]);
}

/// Cracks are drawn relative to the camera, at the cell's corner plus jitter.
#[test]
fn cracks_are_moved_by_their_blocks_motion() {
    let mut manager = Manager::default();
    let mut jittered = motion([2, 3, 4]);
    jittered.jitter = [0.25, 0.0, 0.0];
    manager.set_motions([10.0, 0.0, 0.0], vec![jittered]);
    let mut points = [[-8.0 + 0.25, 3.0, 4.0]];
    manager.move_cracks([-7.75, 3.0, 4.0], points.iter_mut());
    // Pivot is (-7.5, 3, 4.5); the point is (-0.25, 0, -0.5) from it.
    close(f64::from(points[0][0]), -8.0);
    close(f64::from(points[0][1]), 3.25);
    close(f64::from(points[0][2]), 4.75);

    let mut other = [[1.0, 1.0, 1.0]];
    manager.move_cracks([1.0, 1.0, 1.0], other.iter_mut());
    assert_eq!(other, [[1.0, 1.0, 1.0]]);
}

#[test]
fn only_an_animated_blocks_outline_is_taken_over() {
    let data = include_bytes!(
        "../../mining_and_placing_animations/assets/mining_and_placing_animations/animations/default_mining_animation.json"
    );
    let animation = std::sync::Arc::new(crate::anim::Animation::from_json(data).unwrap());
    let mut manager = Manager::default();
    manager.start([2, 3, 4], 1, 0, animation);
    assert!(!manager.take_over_outline([9, 9, 9]));
    assert_eq!(manager.take_outline(), None);
    assert!(manager.take_over_outline([2, 3, 4]));
    assert_eq!(manager.take_outline(), Some([2, 3, 4]));
    // Asked again each frame: what one frame took over is not left for the next.
    assert_eq!(manager.take_outline(), None);
}
