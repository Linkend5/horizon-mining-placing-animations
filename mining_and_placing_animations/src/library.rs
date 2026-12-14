//! The animations in use: the ones of the player's resource packs, else the
//! mod's own. The paths are the original mod's, so its packs work here.
use crate::anim::Animation;
use crate::rules::{Config, Kind};
use std::sync::Arc;

macro_rules! asset {
    ($($path:tt),+) => {
        include_bytes!(concat!("../assets/mining_and_placing_animations/", $($path),+)) as &[u8]
    };
}

const CONFIG: &str = "assets/mining_and_placing_animations/animations_config.json";

/// The mod's own animation files, by id.
fn built_in(id: &str) -> Option<&'static [u8]> {
    macro_rules! named {
        ($($name:literal),*) => {
            match id {
                $(concat!("mining_and_placing_animations:animations/", $name) => {
                    Some(asset!("animations/", $name, ".json"))
                })*
                _ => None,
            }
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
}

fn parsed<T>(name: &str, bytes: &[u8], parse: fn(&[u8]) -> Result<T, String>) -> Option<T> {
    parse(bytes)
        .map_err(|e| eprintln!("mining_and_placing_animations: {name}: {e}"))
        .ok()
}

pub struct Library {
    config: Config,
    animations: Vec<(String, Arc<Animation>)>,
}

impl Library {
    /// `read` gives a file of the active resource packs, by its path in them.
    pub fn load(read: &dyn Fn(&str) -> Option<Vec<u8>>) -> Self {
        let config = read(CONFIG)
            .and_then(|bytes| parsed(CONFIG, &bytes, Config::from_json))
            .or_else(|| {
                parsed("config.json", asset!("animations_config/config.json"), Config::from_json)
            })
            .unwrap_or_default();
        let animations = config
            .ids()
            .into_iter()
            .filter_map(|id| {
                let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", &id));
                let file = format!("assets/{namespace}/{path}.json");
                let animation = read(&file)
                    .and_then(|bytes| parsed(&file, &bytes, Animation::from_json))
                    .or_else(|| parsed(&id, built_in(&id)?, Animation::from_json))?;
                Some((id, Arc::new(animation)))
            })
            .collect();
        Self { config, animations }
    }

    /// The animation `block` (`minecraft:stone`) gets, if any.
    pub fn animation(
        &self,
        kind: Kind,
        block: &str,
        in_tag: &dyn Fn(&str, &str) -> bool,
    ) -> Option<Arc<Animation>> {
        let id = self.config.animation_id(kind, block, in_tag)?;
        self.animations
            .iter()
            .find(|(name, _)| name == id)
            .map(|(_, animation)| animation.clone())
    }
}
