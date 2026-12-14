#![allow(dead_code)]

#[path = "../../mining_and_placing_animations/src/anim.rs"]
mod anim;
#[path = "../../mining_and_placing_animations/src/manager.rs"]
mod manager;
#[path = "../../mining_and_placing_animations/src/rules.rs"]
mod rules;
#[path = "../../mining_and_placing_animations/src/library.rs"]
mod library;
#[cfg(test)]
mod library_tests;

#[path = "../../mining_and_placing_animations/src/motion.rs"]
mod motion;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod motion_tests;
#[cfg(test)]
mod motion_follow_tests;
