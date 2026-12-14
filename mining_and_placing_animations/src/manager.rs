//! The animations playing now.
//!
//! An animated block is hidden from the chunk mesh and drawn on its own for
//! the animation's lifetime. After that it is shown again, and stays drawn until
//! the chunk mesh that contains it is ready.
use crate::anim::Animation;
use crate::rules::Kind;
use std::sync::Arc;

type Pos = [i32; 3];

const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

struct Entry {
    pos: Pos,
    state: u32,
    replacement: u32,
    animation: Arc<Animation>,
    /// From the cell to the point the transform is applied around.
    shift: [f32; 3],
    /// Ticks since it started.
    age: u32,
}

impl Entry {
    fn hidden(&self) -> bool {
        self.age < self.animation.lifetime_ticks()
    }
}

/// A block the mesher must see as `replacement`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hidden {
    pub pos: Pos,
    pub replacement: u32,
}

/// A block to draw on its own, moved by `transform` (block-local, row-major 3x4).
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub pos: Pos,
    pub state: u32,
    /// The transform is relative to the cell's corner moved by this.
    pub shift: [f32; 3],
    pub transform: [f32; 12],
}

/// How a block was moved in the frame being drawn, for what the game draws at
/// its cell on its own: the outline and the breaking cracks.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub pos: Pos,
    pub shift: [f32; 3],
    /// How far off its cell's corner the block stands (flowers and grass).
    pub jitter: [f64; 3],
    pub transform: [f32; 12],
}

impl Motion {
    fn pivot(&self) -> [f64; 3] {
        std::array::from_fn(|i| f64::from(self.pos[i]) + f64::from(self.shift[i]))
    }

    /// Where `point`, taken from the pivot, ends up, also from the pivot.
    fn turn(&self, point: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|row| {
            let r = &self.transform[row * 4..row * 4 + 4];
            f64::from(r[0]) * point[0]
                + f64::from(r[1]) * point[1]
                + f64::from(r[2]) * point[2]
                + f64::from(r[3])
        })
    }
}

#[derive(Default)]
pub struct Manager {
    motions: Vec<Motion>,
    camera: [f64; 3],
    /// The targeted block whose outline this frame draws itself.
    outlined: Option<Pos>,
    entries: Vec<Entry>,
    requests: Vec<(Pos, Kind)>,
    dirty: Vec<Pos>,
}

impl Manager {
    /// Asks for an animation; the game side starts it where the world can be read.
    pub fn request(&mut self, pos: Pos, kind: Kind) {
        if !self.requests.contains(&(pos, kind)) {
            self.requests.push((pos, kind));
        }
    }

    pub fn take_requests(&mut self) -> Vec<(Pos, Kind)> {
        std::mem::take(&mut self.requests)
    }

    /// False while the block at `pos` is still animating.
    pub fn start(&mut self, pos: Pos, state: u32, replacement: u32, animation: Arc<Animation>) -> bool {
        if self.entries.iter().any(|e| e.pos == pos && e.hidden()) {
            return false;
        }
        self.entries.retain(|e| e.pos != pos);
        self.entries.push(Entry {
            pos,
            state,
            replacement,
            animation,
            shift: [0.0; 3],
            age: 0,
        });
        self.dirty.push(pos);
        true
    }

    /// Makes the block at `pos` move as part of a bigger object: its transform
    /// is applied around the cell corner moved by `shift`.
    pub fn join(&mut self, pos: Pos, shift: [f32; 3]) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.pos == pos) {
            entry.shift = shift;
        }
    }

    /// Forgets the animation and the requests at `pos`.
    pub fn cancel(&mut self, pos: Pos) {
        self.requests.retain(|(p, _)| *p != pos);
        self.keep(|p, _| p != pos);
    }

    pub fn tick(&mut self) {
        for entry in &mut self.entries {
            let was_hidden = entry.hidden();
            entry.age = entry.age.saturating_add(1);
            if was_hidden && !entry.hidden() {
                self.dirty.push(entry.pos);
            }
        }
    }

    pub fn hidden(&self) -> Vec<Hidden> {
        self.entries
            .iter()
            .filter(|e| e.hidden())
            .map(|e| Hidden {
                pos: e.pos,
                replacement: e.replacement,
            })
            .collect()
    }

    /// Positions whose sections need meshing again.
    pub fn take_dirty(&mut self) -> Vec<Pos> {
        std::mem::take(&mut self.dirty)
    }

    pub fn drawn(&self, partial: f32) -> Vec<Drawn> {
        self.entries
            .iter()
            .map(|e| Drawn {
                pos: e.pos,
                state: e.state,
                shift: e.shift,
                transform: if e.hidden() {
                    let progress = (e.age as f32 + partial) / e.animation.lifetime_ticks() as f32;
                    e.animation.matrix(progress.min(1.0))
                } else {
                    IDENTITY
                },
            })
            .collect()
    }

    /// Drops the finished ones the chunk mesh already shows.
    pub fn retire(&mut self, pending: impl Fn(Pos) -> bool) {
        let dirty = &self.dirty;
        self.entries
            .retain(|e| e.hidden() || dirty.contains(&e.pos) || pending(e.pos));
    }

    /// Drops the entries `keep` refuses; it may update the block state drawn.
    pub fn keep(&mut self, mut keep: impl FnMut(Pos, &mut u32) -> bool) {
        let dirty = &mut self.dirty;
        self.entries.retain_mut(|e| {
            let kept = keep(e.pos, &mut e.state);
            if !kept && e.hidden() {
                dirty.push(e.pos);
            }
            kept
        });
    }

    /// The frame's moving blocks, and where its camera is.
    pub fn set_motions(&mut self, camera: [f64; 3], motions: Vec<Motion>) {
        self.camera = camera;
        self.motions = motions;
    }

    /// Moves the outline's edges (`x0 y0 z0 x1 y1 z1`, in the world) if they
    /// are a moving block's. Their middle tells which cell they are of.
    pub fn move_outline(&self, edges: &mut [[f64; 6]]) {
        if edges.is_empty() {
            return;
        }
        let ends = (edges.len() * 2) as f64;
        let middle: [f64; 3] =
            std::array::from_fn(|i| edges.iter().map(|e| e[i] + e[i + 3]).sum::<f64>() / ends);
        let Some(motion) = self
            .motions
            .iter()
            .find(|m| (0..3).all(|i| (middle[i] - m.jitter[i]).floor() as i32 == m.pos[i]))
        else {
            return;
        };
        let pivot = motion.pivot();
        for edge in edges {
            for start in [0, 3] {
                let moved = motion.turn(std::array::from_fn(|i| edge[start + i] - pivot[i]));
                for i in 0..3 {
                    edge[start + i] = pivot[i] + moved[i];
                }
            }
        }
    }

    /// Moves the crack vertices of the block the game draws at `origin`
    /// (camera-relative), if it is a moving one.
    pub fn move_cracks<'a>(&self, origin: [f32; 3], points: impl Iterator<Item = &'a mut [f32; 3]>) {
        let Some(motion) = self.motions.iter().find(|m| {
            (0..3).all(|i| {
                let at = f64::from(m.pos[i]) + m.jitter[i] - self.camera[i];
                (at - f64::from(origin[i])).abs() < 0.05
            })
        }) else {
            return;
        };
        let pivot: [f64; 3] = std::array::from_fn(|i| motion.pivot()[i] - self.camera[i]);
        for point in points {
            let moved = motion.turn(std::array::from_fn(|i| f64::from(point[i]) - pivot[i]));
            *point = std::array::from_fn(|i| (pivot[i] + moved[i]) as f32);
        }
    }

    /// Whether the outline of the block at `pos` is drawn here instead of by
    /// the game, because the block is moving.
    pub fn take_over_outline(&mut self, pos: Pos) -> bool {
        let moving = self.entries.iter().any(|e| e.pos == pos);
        if moving {
            self.outlined = Some(pos);
        }
        moving
    }

    pub fn take_outline(&mut self) -> Option<Pos> {
        self.outlined.take()
    }

    pub fn clear(&mut self) {
        self.motions.clear();
        self.requests.clear();
        self.keep(|_, _| false);
    }
}
