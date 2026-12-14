//! How the arms follow the body: steps, jumps, landings and bare fists.
use std::f32::consts::{PI, TAU};

/// Blocks a tick.
const WALK: f32 = 0.216;

pub struct Gait {
    time: f32,
    /// Where in a stride the legs are.
    phase: f32,
    /// How much of a walk is shown: 0 standing, 1 walking.
    amount: f32,
    /// The last vertical speed, to tell a landing.
    rise: f32,
    air: f32,
    dip: f32,
}

impl Default for Gait {
    fn default() -> Self {
        Self::new()
    }
}

impl Gait {
    pub const fn new() -> Self {
        Self { time: 0.0, phase: 0.0, amount: 0.0, rise: 0.0, air: 0.0, dip: 0.0 }
    }

    /// `now` in seconds; `speed` along the ground and `rise` in blocks a tick.
    pub fn update(&mut self, now: f32, mut speed: f32, mut rise: f32) {
        let dt = now - self.time;
        self.time = now;
        if !(0.0..0.5).contains(&dt) {
            (self.amount, self.air, self.dip, self.rise) = (0.0, 0.0, 0.0, 0.0);
            return;
        }
        // Faster than anything walks or falls: a teleport.
        if speed > 2.0 || rise.abs() > 5.0 {
            (speed, rise) = (0.0, 0.0);
        }
        let ease = 1.0 - (-dt * 10.0).exp();
        let stride = if rise.abs() < 0.05 { (speed / WALK).min(1.4) } else { 0.0 };
        self.amount += (stride - self.amount) * ease;
        self.phase = (self.phase + dt * 20.0 * speed * 2.9) % TAU;
        if self.rise < -0.3 && rise > -0.05 {
            self.dip = (-self.rise * 0.2).min(0.15);
            // The ground stops the fall at once.
            self.air = 0.0;
        }
        self.dip *= (-dt * 9.0).exp();
        self.air += ((-rise * 0.25).clamp(-0.12, 0.12) - self.air) * ease;
        self.rise = rise;
    }

    /// Like `update`, knowing what the body stands on. Only the ground is
    /// walked on; flying, swimming and gliding (`aloft`) move nothing.
    pub fn update_from(
        &mut self,
        now: f32,
        speed: f32,
        rise: f32,
        on_ground: bool,
        aloft: bool,
    ) {
        let speed = if on_ground && !aloft { speed } else { 0.0 };
        self.update(now, speed, if aloft { 0.0 } else { rise });
    }

    /// What to add to a hand's place in view space.
    pub fn sway(&self, left: bool) -> [f32; 3] {
        let step = self.amount * (self.phase + if left { PI } else { 0.0 }).sin();
        [0.0, 0.03 * step + self.air - self.dip, 0.07 * step]
    }
}

/// Which bare fist the current punch belongs to.
pub struct Punches {
    last: f32,
    pub second: bool,
}

impl Default for Punches {
    fn default() -> Self {
        Self::new()
    }
}

impl Punches {
    pub const fn new() -> Self {
        Self { last: 0.0, second: true }
    }

    /// `swing` is the game's, 0 to 1; it starts again with each punch.
    pub fn update(&mut self, swing: f32) {
        if swing > 0.0 && (self.last == 0.0 || swing < self.last - 0.3) {
            self.second = !self.second;
        }
        self.last = swing;
    }

    /// The swing of the main arm and of the other one.
    pub fn split(&self, attack: f32, both_bare: bool) -> (f32, f32) {
        if both_bare && self.second {
            (0.0, attack)
        } else {
            (attack, 0.0)
        }
    }
}
