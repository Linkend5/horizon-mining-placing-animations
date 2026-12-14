use crate::library::Library;
use crate::rules::Kind;

const CONFIG: &str = "assets/mining_and_placing_animations/animations_config.json";
const NONE: fn(&str, &str) -> bool = |_, _| false;

fn gets(library: &Library, block: &str) -> bool {
    library.animation(Kind::Placing, block, &NONE).is_some()
}

fn pack<'a>(files: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<Vec<u8>> + 'a {
    move |name| files.iter().find(|(n, _)| *n == name).map(|(_, text)| text.as_bytes().to_vec())
}

const STILL: &str = r#"{"duration":0.5,"pivot_point":[0,0,0],"keyframes":[{"time":0,"translation":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}]}"#;

#[test]
fn without_packs_the_mods_own_animations_are_used() {
    assert!(gets(&Library::load(&pack(&[])), "minecraft:stone"));
}

#[test]
fn a_packs_config_replaces_the_mods_and_may_name_its_own_animations() {
    let config = r#"{"specific":[{"blocks":["minecraft:stone"],"placing_animation":"mine:animations/still"}]}"#;
    let library = Library::load(&pack(&[(CONFIG, config), ("assets/mine/animations/still.json", STILL)]));
    assert!(gets(&library, "minecraft:stone"));
    assert!(!gets(&library, "minecraft:dirt"));
}

#[test]
fn an_empty_config_turns_the_block_animations_off() {
    assert!(!gets(&Library::load(&pack(&[(CONFIG, "{}")])), "minecraft:stone"));
}

#[test]
fn a_broken_file_in_a_pack_leaves_the_mods_own() {
    let broken = Library::load(&pack(&[
        (CONFIG, "not json"),
        ("assets/mining_and_placing_animations/animations/default_placing_animation.json", "{}"),
    ]));
    assert!(gets(&broken, "minecraft:stone"));
}
