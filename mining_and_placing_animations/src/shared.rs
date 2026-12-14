//! State shared by the mod's hooks and the code it adds to the game.
use crate::anim::Animation;
use crate::manager::Manager;
use crate::rules::{Config, Kind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

macro_rules! asset {
    ($($path:tt),+) => {
        include_bytes!(concat!("../assets/mining_and_placing_animations/", $($path),+)) as &[u8]
    };
}

/// A cell as it was before the mesher was shown something else in it.
#[derive(Clone, Copy, Debug)]
pub struct Saved {
    pub pos: [i32; 3],
    pub state: u32,
    pub replacement: u32,
    /// Packed light: sky in the high nibble, block in the low one.
    pub light: u8,
}

static MANAGER: LazyLock<Mutex<Manager>> = LazyLock::new(Mutex::default);
static SAVED: Mutex<Vec<Saved>> = Mutex::new(Vec::new());
static DIMENSION: Mutex<&str> = Mutex::new("");
static ARMED: AtomicBool = AtomicBool::new(false);

static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    Config::from_json(asset!("animations_config/config.json")).unwrap_or_else(|e| {
        eprintln!("mining_and_placing_animations: config.json: {e}");
        Config::default()
    })
});

static ANIMATIONS: LazyLock<Vec<(&str, Arc<Animation>)>> = LazyLock::new(|| {
    macro_rules! named {
        ($($name:literal),*) => {
            [$((
                concat!("mining_and_placing_animations:animations/", $name),
                asset!("animations/", $name, ".json"),
            )),*]
        };
    }
    named!(
        "default_mining_animation",
        "default_placing_animation",
        "slab_mining_animation",
        "slab_placing_animation",
        "banner_mining_animation",
        "banner_placing_animation"
    )
    .into_iter()
    .filter_map(|(id, bytes)| match Animation::from_json(bytes) {
        Ok(animation) => Some((id, Arc::new(animation))),
        Err(e) => {
            eprintln!("mining_and_placing_animations: {id}: {e}");
            None
        }
    })
    .collect()
});

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn manager() -> MutexGuard<'static, Manager> {
    lock(&MANAGER)
}

/// The animation `block` (`minecraft:stone`) gets, if any.
pub fn animation(
    kind: Kind,
    block: &str,
    in_tag: &dyn Fn(&str, &str) -> bool,
) -> Option<Arc<Animation>> {
    let id = CONFIG.animation_id(kind, block, in_tag)?;
    ANIMATIONS
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, animation)| animation.clone())
}

/// True when the player is in another dimension than the last time.
pub fn entered(dimension: &'static str) -> bool {
    std::mem::replace(&mut *lock(&DIMENSION), dimension) != dimension
}

pub fn arm() {
    ARMED.store(true, Ordering::Relaxed);
}

pub fn disarm() -> bool {
    ARMED.swap(false, Ordering::Relaxed)
}

pub fn save(cells: Vec<Saved>) {
    *lock(&SAVED) = cells;
}

pub fn take_saved() -> Vec<Saved> {
    std::mem::take(&mut *lock(&SAVED))
}
