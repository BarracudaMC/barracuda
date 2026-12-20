//! AI goal implementations: ranged hostile mobs.

use crate::modules::ai::goal::AiGoal;

pub struct StrafeGoal;
impl AiGoal for StrafeGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct AimGoal;
impl AiGoal for AimGoal {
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
    fn ranged_goals_exist() {
        let _s = StrafeGoal;
        let _a = AimGoal;
    }
}
