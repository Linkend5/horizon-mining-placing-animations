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

#[path = "../../arm_animations/src/motion.rs"]
mod motion;
#[path = "../../arm_animations/src/gait.rs"]
mod gait;
#[cfg(test)]
mod gait_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod motion_tests;
#[cfg(test)]
mod motion_follow_tests;
