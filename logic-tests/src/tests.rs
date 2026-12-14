use crate::anim::Animation;
use crate::rules::{Config, Kind};

macro_rules! asset {
    ($path:literal) => {
        include_bytes!(concat!(
            "../../mining_and_placing_animations/assets/mining_and_placing_animations/",
            $path
        ))
    };
}

fn load(bytes: &[u8]) -> Animation {
    Animation::from_json(bytes).unwrap()
}

fn apply(m: [f32; 12], p: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|r| m[r * 4] * p[0] + m[r * 4 + 1] * p[1] + m[r * 4 + 2] * p[2] + m[r * 4 + 3])
}

fn close(a: [f32; 3], b: [f32; 3]) {
    for i in 0..3 {
        assert!((a[i] - b[i]).abs() < 1e-5, "{a:?} != {b:?}");
    }
}

#[test]
fn lifetimes() {
    assert_eq!(load(asset!("animations/default_mining_animation.json")).lifetime_ticks(), 9);
    assert_eq!(load(asset!("animations/default_placing_animation.json")).lifetime_ticks(), 3);
}

#[test]
fn placing_endpoints() {
    let a = load(asset!("animations/default_placing_animation.json"));
    let start = a.matrix(0.0);
    close(apply(start, [0.5; 3]), [0.5; 3]);
    let p = apply(start, [1.0, 0.5, 0.5]);
    let d = ((p[0] - 0.5).powi(2) + (p[1] - 0.5).powi(2) + (p[2] - 0.5).powi(2)).sqrt();
    assert!((d - 0.25).abs() < 1e-5, "{d}");
    let end = a.matrix(1.0);
    for point in [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]] {
        close(apply(end, point), point);
    }
}

#[test]
fn rotation_order_is_x_then_y_then_z() {
    let a = load(
        br#"{"duration":1,"pivot_point":[0,0,0],"keyframes":[
        {"time":0,"translation":[0,0,0],"rotation":[90,90,0],"scale":[1,1,1]}]}"#,
    );
    close(apply(a.matrix(0.0), [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
}

#[test]
fn pivot_stays_put() {
    let a = load(asset!("animations/slab_mining_animation.json"));
    for progress in [0.0, 0.2, 0.5, 0.8, 1.0] {
        close(apply(a.matrix(progress), [0.5, 0.25, 0.5]), [0.5, 0.25, 0.5]);
    }
}

#[test]
fn interpolates_between_keyframes() {
    let a = load(
        br#"{"duration":1,"pivot_point":[0,0,0],"keyframes":[
        {"time":1,"translation":[2,0,0],"rotation":[0,0,0],"scale":[1,1,1]},
        {"time":0,"translation":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}]}"#,
    );
    close(apply(a.matrix(0.25), [0.0; 3]), [0.5, 0.0, 0.0]);
}

#[test]
fn bad_files_are_errors() {
    assert!(Animation::from_json(b"{ not json").is_err());
    assert!(Animation::from_json(br#"{"duration":1,"pivot_point":[0,0,0],"keyframes":[]}"#).is_err());
    let zero = br#"{"duration":0,"pivot_point":[0,0,0],"keyframes":[
        {"time":0,"translation":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}]}"#;
    assert!(Animation::from_json(zero).is_err());
    assert!(Config::from_json(b"[").is_err());
}

fn shipped() -> Config {
    Config::from_json(asset!("animations_config/config.json")).unwrap()
}

const P: &str = "mining_and_placing_animations:animations/";

#[test]
fn shipped_config_picks_animations() {
    let c = shipped();
    let tags = |tag: &str, block: &str| {
        matches!(
            (tag, block),
            ("minecraft:slabs", "minecraft:oak_slab") | ("minecraft:flowers", "minecraft:poppy")
        )
    };
    let get = |kind, block| c.animation_id(kind, block, &tags).map(str::to_owned);
    // Unlike the original, nothing is left out: chests and flowers animate too.
    assert_eq!(get(Kind::Mining, "minecraft:chest"), Some(format!("{P}default_mining_animation")));
    assert_eq!(get(Kind::Placing, "minecraft:oak_door"), Some(format!("{P}default_placing_animation")));
    assert_eq!(get(Kind::Mining, "minecraft:oak_slab"), Some(format!("{P}slab_mining_animation")));
    assert_eq!(get(Kind::Mining, "minecraft:stone"), Some(format!("{P}default_mining_animation")));
    assert_eq!(get(Kind::Mining, "minecraft:poppy"), Some(format!("{P}default_mining_animation")));
    assert_eq!(get(Kind::Placing, "minecraft:poppy"), Some(format!("{P}default_placing_animation")));
}

#[test]
fn precedence() {
    let c = Config::from_json(
        br##"{"global":{"mining_animation":"a:global"},
        "specific":[{"blocks":["#a:tag"],"mining_animation":"a:by_tag"},
                    {"blocks":["a:one","a:banned"],"mining_animation":"a:by_id"}],
        "mining_blacklist":["#a:no"]}"##,
    )
    .unwrap();
    let tags = |tag: &str, block: &str| tag == "a:tag" || (tag == "a:no" && block == "a:banned");
    assert_eq!(c.animation_id(Kind::Mining, "a:banned", &tags), None);
    assert_eq!(c.animation_id(Kind::Mining, "a:one", &tags), Some("a:by_id"));
    assert_eq!(c.animation_id(Kind::Mining, "a:two", &tags), Some("a:by_tag"));
    assert_eq!(c.animation_id(Kind::Mining, "a:two", &|_, _| false), Some("a:global"));
    assert_eq!(c.animation_id(Kind::Placing, "a:two", &tags), None);
}

#[test]
fn the_other_half_of_a_two_block_object() {
    use crate::rules::partner;
    assert_eq!(partner(Some("lower"), None, None), Some([0, 1, 0]));
    assert_eq!(partner(Some("upper"), None, None), Some([0, -1, 0]));
    // Stairs and trapdoors also have `half`, with other values.
    assert_eq!(partner(Some("top"), None, Some("north")), None);
    assert_eq!(partner(Some("bottom"), None, Some("north")), None);
    assert_eq!(partner(None, Some("foot"), Some("north")), Some([0, 0, -1]));
    assert_eq!(partner(None, Some("head"), Some("north")), Some([0, 0, 1]));
    assert_eq!(partner(None, Some("foot"), Some("south")), Some([0, 0, 1]));
    assert_eq!(partner(None, Some("foot"), Some("east")), Some([1, 0, 0]));
    assert_eq!(partner(None, Some("foot"), Some("west")), Some([-1, 0, 0]));
    assert_eq!(partner(None, None, Some("north")), None);
}

#[test]
fn config_lists_its_tags() {
    let tags = shipped().tags();
    for tag in ["minecraft:slabs", "minecraft:banners"] {
        assert!(tags.iter().any(|t| t == tag), "{tag}");
    }
}

mod manager {
    use crate::anim::Animation;
    use crate::manager::Manager;
    use crate::rules::Kind;
    use std::sync::Arc;

    const POS: [i32; 3] = [1, 2, 3];

    /// Lasts 3 ticks and shrinks to half at the start.
    fn three_ticks() -> Arc<Animation> {
        Arc::new(
            Animation::from_json(
                br#"{"duration":0.15,"pivot_point":[0,0,0],"keyframes":[
                {"time":0,"translation":[0,0,0],"rotation":[0,0,0],"scale":[0.5,0.5,0.5]},
                {"time":0.15,"translation":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}]}"#,
            )
            .unwrap(),
        )
    }

    fn started() -> Manager {
        let mut m = Manager::default();
        assert!(m.start(POS, 7, 0, three_ticks()));
        m
    }

    #[test]
    fn requests_are_taken_once() {
        let mut m = Manager::default();
        m.request(POS, Kind::Mining);
        m.request(POS, Kind::Mining);
        assert_eq!(m.take_requests(), vec![(POS, Kind::Mining)]);
        assert!(m.take_requests().is_empty());
    }

    #[test]
    fn second_start_ignored() {
        let mut m = started();
        m.tick();
        m.tick();
        assert!(!m.start(POS, 7, 0, three_ticks()));
        m.tick();
        assert!(m.hidden().is_empty());
    }

    #[test]
    fn lifetime() {
        let mut m = started();
        m.tick();
        m.tick();
        assert_eq!(m.hidden().len(), 1);
        assert_eq!(m.hidden()[0].pos, POS);
        m.tick();
        assert!(m.hidden().is_empty());
        assert_eq!(m.drawn(0.0).len(), 1);
        m.tick();
        m.take_dirty();
        m.retire(|_| false);
        assert!(m.drawn(0.0).is_empty());
    }

    #[test]
    fn progress_follows_age_and_partial_tick() {
        let mut m = started();
        assert_eq!(m.drawn(0.0)[0].transform[0], 0.5);
        m.tick();
        assert!((m.drawn(0.5)[0].transform[0] - 0.75).abs() < 1e-5);
        assert_eq!(m.drawn(0.0)[0].state, 7);
    }

    #[test]
    fn bridge() {
        let mut m = started();
        for _ in 0..5 {
            m.tick();
        }
        m.take_dirty();
        m.retire(|_| true);
        assert_eq!(
            m.drawn(0.0)[0].transform,
            [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]
        );
    }

    #[test]
    fn not_retired_before_the_remesh_is_asked_for() {
        let mut m = started();
        for _ in 0..3 {
            m.tick();
        }
        m.retire(|_| false);
        assert_eq!(m.drawn(0.0).len(), 1);
        m.take_dirty();
        m.retire(|_| false);
        assert!(m.drawn(0.0).is_empty());
    }

    #[test]
    fn dirty_once() {
        let mut m = started();
        assert_eq!(m.take_dirty(), vec![POS]);
        m.tick();
        assert!(m.take_dirty().is_empty());
        m.tick();
        m.tick();
        assert_eq!(m.take_dirty(), vec![POS]);
        m.tick();
        assert!(m.take_dirty().is_empty());
    }

    #[test]
    fn restart_after_end() {
        let mut m = started();
        for _ in 0..3 {
            m.tick();
        }
        assert!(m.start(POS, 7, 0, three_ticks()));
        assert_eq!(m.hidden().len(), 1);
        assert_eq!(m.drawn(0.0).len(), 1);
    }

    #[test]
    fn a_cell_that_changed_is_dropped() {
        let mut m = started();
        m.start([9, 9, 9], 8, 0, three_ticks());
        m.take_dirty();
        m.keep(|pos, _| pos == POS);
        assert_eq!(m.drawn(0.0).len(), 1);
        assert_eq!(m.take_dirty(), vec![[9, 9, 9]]);
    }

    #[test]
    fn keep_may_update_the_state() {
        let mut m = started();
        m.keep(|_, state| {
            *state = 11;
            true
        });
        assert_eq!(m.drawn(0.0)[0].state, 11);
    }

    #[test]
    fn cancel_shows_the_block_and_forgets_it() {
        let mut m = started();
        m.request(POS, Kind::Placing);
        m.take_dirty();
        m.cancel(POS);
        assert!(m.hidden().is_empty());
        assert!(m.drawn(0.0).is_empty());
        assert!(m.take_requests().is_empty());
        assert_eq!(m.take_dirty(), vec![POS]);
        m.cancel([7, 7, 7]);
        assert!(m.take_dirty().is_empty());
    }

    #[test]
    fn joined_blocks_turn_about_a_shared_point() {
        let mut m = started();
        assert_eq!(m.drawn(0.0)[0].shift, [0.0; 3]);
        m.join(POS, [0.0, 0.5, 0.0]);
        assert_eq!(m.drawn(0.0)[0].shift, [0.0, 0.5, 0.0]);
    }

    #[test]
    fn clear_shows_everything_again() {
        let mut m = started();
        m.request([4, 4, 4], Kind::Mining);
        m.take_dirty();
        m.clear();
        assert!(m.hidden().is_empty());
        assert!(m.drawn(0.0).is_empty());
        assert!(m.take_requests().is_empty());
        assert_eq!(m.take_dirty(), vec![POS]);
    }
}
