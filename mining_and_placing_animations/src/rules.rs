//! `animations_config`: which animation a block gets, as the original mod reads it.
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mining,
    Placing,
}

/// A block id, or a block tag written `#namespace:path`.
enum Target {
    Block(String),
    Tag(String),
}

impl Target {
    fn parse(text: &str) -> Self {
        match text.strip_prefix('#') {
            Some(tag) => Self::Tag(tag.to_owned()),
            None => Self::Block(text.to_owned()),
        }
    }
}

#[derive(Default)]
struct Table {
    global: Option<String>,
    /// In file order.
    specific: Vec<(Target, String)>,
    blacklist: Vec<Target>,
}

#[derive(Default)]
pub struct Config {
    mining: Table,
    placing: Table,
}

fn targets(value: &Value) -> impl Iterator<Item = Target> + '_ {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(Target::parse)
}

impl Config {
    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let root: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if !root.is_object() {
            return Err("expected an object".into());
        }
        let table = |animation: &str, blacklist: &str| {
            let mut table = Table {
                global: root["global"][animation].as_str().map(str::to_owned),
                specific: Vec::new(),
                blacklist: targets(&root[blacklist]).collect(),
            };
            for rule in root["specific"].as_array().into_iter().flatten() {
                if let Some(id) = rule[animation].as_str() {
                    let blocks = targets(&rule["blocks"]);
                    table.specific.extend(blocks.map(|t| (t, id.to_owned())));
                }
            }
            table
        };
        Ok(Self {
            mining: table("mining_animation", "mining_blacklist"),
            placing: table("placing_animation", "placing_blacklist"),
        })
    }

    /// Every animation the file names.
    pub fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = [&self.mining, &self.placing]
            .into_iter()
            .flat_map(|t| t.specific.iter().map(|(_, id)| id).chain(&t.global))
            .cloned()
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }

    /// Every tag the file names, without `#`.
    pub fn tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = [&self.mining, &self.placing]
            .into_iter()
            .flat_map(|t| t.blacklist.iter().chain(t.specific.iter().map(|(t, _)| t)))
            .filter_map(|t| match t {
                Target::Tag(tag) => Some(tag.clone()),
                Target::Block(_) => None,
            })
            .collect();
        tags.sort();
        tags.dedup();
        tags
    }

    /// The blacklist wins over a rule naming the block, which wins over a rule
    /// naming one of its tags, which wins over the global animation.
    /// `in_tag(tag, block)` answers tag membership.
    pub fn animation_id(
        &self,
        kind: Kind,
        block: &str,
        in_tag: &dyn Fn(&str, &str) -> bool,
    ) -> Option<&str> {
        let table = match kind {
            Kind::Mining => &self.mining,
            Kind::Placing => &self.placing,
        };
        let by_id = |t: &Target| matches!(t, Target::Block(b) if b == block);
        let by_tag = |t: &Target| matches!(t, Target::Tag(tag) if in_tag(tag, block));
        if table.blacklist.iter().any(|t| by_id(t) || by_tag(t)) {
            return None;
        }
        let rule = |matches: &dyn Fn(&Target) -> bool| {
            table.specific.iter().rev().find(|(t, _)| matches(t))
        };
        rule(&by_id)
            .or_else(|| rule(&by_tag))
            .map(|(_, id)| id.as_str())
            .or(table.global.as_deref())
    }
}

/// Where the other half of a two-block object is, from the block's state
/// properties: doors and tall plants have `half`, beds `part` and `facing`
/// (from the foot towards the head).
pub fn partner(half: Option<&str>, part: Option<&str>, facing: Option<&str>) -> Option<[i32; 3]> {
    match half {
        Some("lower") => return Some([0, 1, 0]),
        Some("upper") => return Some([0, -1, 0]),
        _ => {}
    }
    let sign = match part? {
        "foot" => 1,
        "head" => -1,
        _ => return None,
    };
    let [x, y, z] = match facing? {
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "east" => [1, 0, 0],
        "west" => [-1, 0, 0],
        _ => return None,
    };
    Some([x * sign, y, z * sign])
}
