//! State shared by the mod's hooks and the code it adds to the game.
use crate::anim::Animation;
use crate::library::Library;
use crate::manager::Manager;
use crate::rules::Kind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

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

static LIBRARY: Mutex<Option<Arc<Library>>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn manager() -> MutexGuard<'static, Manager> {
    lock(&MANAGER)
}

/// Reads the animations again, from the resource packs through `read`.
pub fn reload(read: &dyn Fn(&str) -> Option<Vec<u8>>) {
    *lock(&LIBRARY) = Some(Arc::new(Library::load(read)));
}

/// The animation `block` (`minecraft:stone`) gets, if any.
pub fn animation(
    kind: Kind,
    block: &str,
    in_tag: &dyn Fn(&str, &str) -> bool,
) -> Option<Arc<Animation>> {
    let library = lock(&LIBRARY).clone()?;
    library.animation(kind, block, in_tag)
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
