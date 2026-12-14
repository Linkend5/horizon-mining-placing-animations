//! First-person hand and third-person arm animations of the hands.
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};

use crate::gait::{Gait, Punches};
use crate::motion::{self, ArmKind};

/// Ticks a dig or a placement keeps its pose after it was last seen.
const MINE_TICKS: u64 = 4;
const PLACE_TICKS: u64 = 5;

static TICKS: AtomicU64 = AtomicU64::new(0);
static MINING_UNTIL: AtomicU64 = AtomicU64::new(0);
static PLACING_UNTIL: AtomicU64 = AtomicU64::new(0);
/// The window's own player, learnt from its first-person hand; -1 before that.
static OWN_ENTITY: AtomicI64 = AtomicI64::new(-1);
static POSES: OnceLock<[CustomArmPose; 3]> = OnceLock::new();

const KINDS: [(ArmKind, &str); 3] = [
    (ArmKind::Blade, "arm_animations:blade"),
    (ArmKind::Mine, "arm_animations:mine"),
    (ArmKind::Place, "arm_animations:place"),
];

fn seconds(partial: f32) -> f32 {
    // The clock wraps every ten minutes to keep its precision.
    ((TICKS.load(Ordering::Relaxed) % 12_000) as f32 + partial) / 20.0
}

fn active(until: &AtomicU64) -> bool {
    TICKS.load(Ordering::Relaxed) < until.load(Ordering::Relaxed)
}

fn keep(until: &AtomicU64, ticks: u64) {
    until.store(TICKS.load(Ordering::Relaxed) + ticks, Ordering::Relaxed);
}

static GAIT: Mutex<Gait> = Mutex::new(Gait::new());
static PUNCHES: Mutex<Punches> = Mutex::new(Punches::new());
/// Set while the last frame drew food or a drink being taken.
static EATING: AtomicBool = AtomicBool::new(false);

fn gait() -> MutexGuard<'static, Gait> {
    GAIT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn punches() -> MutexGuard<'static, Punches> {
    PUNCHES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The player moved `step` blocks in the current tick.
pub fn walked(partial: f32, step: [f32; 3], on_ground: bool, aloft: bool) {
    let [x, y, z] = step;
    gait().update_from(seconds(partial), x.hypot(z), y, on_ground, aloft);
}

/// What the body's movement adds to a hand's place.
pub fn sway(left: bool) -> [f32; 3] {
    gait().sway(left)
}

/// The swings of the empty main arm and of the other one.
pub fn fists(attack: f32, both_bare: bool) -> (f32, f32) {
    punches().split(attack, both_bare)
}

pub fn eating(now: bool) {
    EATING.store(now, Ordering::Relaxed);
}

/// The tools, weapons, map and fishing rod, resolved at registration: the API gives no name
/// from a stack's item.
static TOOLS: OnceLock<Vec<(ItemKey, String)>> = OnceLock::new();

/// The id of one of those; empty for anything else.
fn name(stack: &ItemStack) -> &'static str {
    TOOLS
        .get()
        .and_then(|tools| tools.iter().find(|(key, _)| *key == stack.item()))
        .map_or("", |(_, id)| id)
}

/// How the hand holding a fishing rod was last moved.
static ROD: Mutex<Option<([f32; 3], [f32; 3])>> = Mutex::new(None);

/// What each hand (main, off) holds, and the tick it was taken out.
static HELD: Mutex<[(Option<ItemKey>, f64); 2]> =
    Mutex::new([(None, f64::NEG_INFINITY), (None, f64::NEG_INFINITY)]);

/// Seconds since the item in a hand last changed. The game also lowers an item
/// after each attack, so its own equip value cannot tell a new item apart.
fn since_change(off: bool, item: Option<ItemKey>, partial: f32) -> f32 {
    let now = TICKS.load(Ordering::Relaxed) as f64 + f64::from(partial);
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    let hand = &mut held[usize::from(off)];
    if hand.0 != item {
        *hand = (item, now);
    }
    ((now - hand.1) / 20.0) as f32
}

fn rod() -> MutexGuard<'static, Option<([f32; 3], [f32; 3])>> {
    ROD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where the own rod's line ends, given where the game would end it.
pub fn line_end(end: [f32; 3], aspect: f32, world: f32) -> [f32; 3] {
    match *rod() {
        Some((translation, rotation)) => {
            motion::follow_rod(end, translation, rotation, aspect, world)
        }
        None => end,
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let poses = KINDS.map(|(_, name)| registrar.register_arm_pose(name, false, false));
    // A second registration would give the same poses.
    let _ = POSES.set(poses);
    const MATERIALS: [&str; 7] = [
        "wooden", "stone", "copper", "iron", "golden", "diamond", "netherite",
    ];
    let mut ids = vec![
        "minecraft:mace".to_string(),
        "minecraft:filled_map".to_string(),
        "minecraft:fishing_rod".to_string(),
    ];
    for material in MATERIALS {
        for tool in ["sword", "pickaxe", "axe", "shovel", "hoe"] {
            ids.push(format!("minecraft:{material}_{tool}"));
        }
    }
    let _ = TOOLS.set(
        ids.into_iter()
            .map(|id| (registrar.item_key(&id), id))
            .collect(),
    );
}

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

pub fn mining() {
    keep(&MINING_UNTIL, MINE_TICKS);
}

pub fn placing() {
    keep(&PLACING_UNTIL, PLACE_TICKS);
}

pub fn render_hand(event: &mut RenderHandEvent<'_, '_>) {
    let render = &mut event.render;
    OWN_ENTITY.store(i64::from(render.player_entity_id), Ordering::Relaxed);
    // The off hand is on the other side.
    let left = matches!(render.hand, Hand::Off);
    let since = since_change(left, render.stack.map(|s| s.item()), render.partial);
    // The empty arm is posed by the game side.
    let Some(stack) = render.stack else {
        if !left {
            punches().update(render.swing);
        }
        return;
    };
    let style = motion::style(name(stack));
    let mut pose = motion::hand_pose(
        style,
        render.swing,
        render.equip,
        seconds(render.partial),
        left,
    );
    let entrance = motion::entrance(style, since, left);
    for i in 0..3 {
        pose.offset[i] += entrance.offset[i];
        pose.rotation[i] += entrance.rotation[i];
    }
    // Where the game holds an item, in front of the eye.
    let side = if left { -0.56 } else { 0.56 };
    let mut moved = motion::translation_about([side, -0.52, -0.72], &pose);
    // A map fills the view where the game puts it.
    if name(stack) != "minecraft:filled_map" {
        // Food on its way to the mouth is not pushed past it.
        let mut reach = motion::reach(left);
        if EATING.load(Ordering::Relaxed) {
            reach[0] = 0.0;
        }
        let sway = sway(left);
        moved = std::array::from_fn(|i| moved[i] + reach[i] + sway[i]);
    }
    for (axis, value) in moved.into_iter().enumerate() {
        render.translation[axis] += value;
        render.rotation[axis] += pose.rotation[axis];
    }
    if name(stack) == "minecraft:fishing_rod" {
        *rod() = Some((render.translation, render.rotation));
    }
}

pub fn get_arm_pose(event: &mut GetArmPoseEvent<'_>) -> Option<ArmPose> {
    if !matches!(event.hand, Hand::Main) || event.humanoid.use_hand.is_some() {
        return None;
    }
    let own = i64::from(event.entity_id) == OWN_ENTITY.load(Ordering::Relaxed);
    let kind = if own && active(&MINING_UNTIL) {
        ArmKind::Mine
    } else if own && active(&PLACING_UNTIL) {
        ArmKind::Place
    } else if name(event.stack).ends_with("_sword") {
        ArmKind::Blade
    } else {
        return None;
    };
    let index = KINDS.iter().position(|(k, _)| *k == kind)?;
    Some(ArmPose::Custom(POSES.get()?[index]))
}

pub fn arm_pose_transform(event: &mut ArmPoseTransformEvent<'_>) {
    let Some(kind) = POSES
        .get()
        .and_then(|poses| poses.iter().position(|p| *p == event.pose))
        .map(|i| KINDS[i].0)
    else {
        return;
    };
    let angles = motion::arm_angles(kind, seconds(0.0), event.right_arm);
    if event.right_arm {
        event.angles.right = angles;
    } else {
        event.angles.left = angles;
    }
}
