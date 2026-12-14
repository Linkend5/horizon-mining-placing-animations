//! Keyframe animations of a block, as the original mod's JSON files describe them.
use serde_json::Value;

struct Keyframe {
    time: f32,
    translation: [f32; 3],
    /// Degrees.
    rotation: [f32; 3],
    scale: [f32; 3],
}

pub struct Animation {
    duration: f32,
    pivot: [f32; 3],
    /// Never empty, sorted by time.
    keyframes: Vec<Keyframe>,
}

fn number(value: &Value, what: &str) -> Result<f32, String> {
    value
        .as_f64()
        .map(|n| n as f32)
        .filter(|n| n.is_finite())
        .ok_or_else(|| format!("{what}: expected a number"))
}

fn vector(value: &Value, what: &str) -> Result<[f32; 3], String> {
    match value.as_array().map(Vec::as_slice) {
        Some([x, y, z]) => Ok([number(x, what)?, number(y, what)?, number(z, what)?]),
        _ => Err(format!("{what}: expected three numbers")),
    }
}

impl Animation {
    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let root: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let duration = number(&root["duration"], "duration")?;
        if duration <= 0.0 {
            return Err("duration: must be above zero".into());
        }
        let mut keyframes = root["keyframes"]
            .as_array()
            .ok_or("keyframes: expected a list")?
            .iter()
            .map(|k| {
                Ok(Keyframe {
                    time: number(&k["time"], "time")?,
                    translation: vector(&k["translation"], "translation")?,
                    rotation: vector(&k["rotation"], "rotation")?,
                    scale: vector(&k["scale"], "scale")?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        if keyframes.is_empty() {
            return Err("keyframes: empty".into());
        }
        keyframes.sort_by(|a, b| a.time.total_cmp(&b.time));
        Ok(Self {
            duration,
            pivot: vector(&root["pivot_point"], "pivot_point")?,
            keyframes,
        })
    }

    /// Game ticks the animation lasts.
    pub fn lifetime_ticks(&self) -> u32 {
        (self.duration * 20.0).ceil() as u32
    }

    /// The block-local transform at `progress` (0 to 1) as a row-major 3x4
    /// matrix: `T(pivot + translation) * Rx * Ry * Rz * S * T(-pivot)`.
    pub fn matrix(&self, progress: f32) -> [f32; 12] {
        let time = progress.clamp(0.0, 1.0) * self.duration;
        let next = self
            .keyframes
            .iter()
            .position(|k| k.time >= time)
            .unwrap_or(self.keyframes.len() - 1);
        let (from, to) = (
            &self.keyframes[next.saturating_sub(1)],
            &self.keyframes[next],
        );
        let span = to.time - from.time;
        let alpha = if span > 0.0 {
            ((time - from.time) / span).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let lerp = |a: [f32; 3], b: [f32; 3]| -> [f32; 3] {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * alpha)
        };
        let translation = lerp(from.translation, to.translation);
        let [x, y, z] = lerp(from.rotation, to.rotation).map(f32::to_radians);
        let scale = lerp(from.scale, to.scale);
        let ((sx, cx), (sy, cy), (sz, cz)) = (x.sin_cos(), y.sin_cos(), z.sin_cos());
        let rotation = [
            [cy * cz, -cy * sz, sy],
            [sx * sy * cz + cx * sz, cx * cz - sx * sy * sz, -sx * cy],
            [sx * sz - cx * sy * cz, cx * sy * sz + sx * cz, cx * cy],
        ];
        let mut m = [0.0; 12];
        for row in 0..3 {
            let mut offset = self.pivot[row] + translation[row];
            for col in 0..3 {
                m[row * 4 + col] = rotation[row][col] * scale[col];
                offset -= m[row * 4 + col] * self.pivot[col];
            }
            m[row * 4 + 3] = offset;
        }
        m
    }
}
