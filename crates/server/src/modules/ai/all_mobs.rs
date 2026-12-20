//! AI goal implementations: aggro all mobs aggregator.

use crate::modules::ai::goal::AiGoal;

pub struct AllMobsGoal;
impl AiGoal for AllMobsGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_mobs_goal_exists() {
        let _a = AllMobsGoal;
    }
}
