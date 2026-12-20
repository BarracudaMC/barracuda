//! modules/ai/mod.rs
//! Module entry point for all AI modules.

pub mod goal;
pub mod goal_selector;
pub mod path_navigate;
pub mod passive;
pub mod hostile_melee;
pub mod hostile_ranged;
pub mod special;
pub mod villager;
pub mod all_mobs;

pub use goal::{AiGoal, GoalEntry, GoalPriority};
pub use goal_selector::GoalSelector;
pub use path_navigate::PathNavigate;
