//! AI goal implementations: hostile melee mobs.

use crate::modules::ai::goal::AiGoal;

pub struct MeleeAttackGoal;
impl AiGoal for MeleeAttackGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct RangedAttackGoal;
impl AiGoal for RangedAttackGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct FleeCatGoal;
impl AiGoal for FleeCatGoal {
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
    fn hostile_goals_exist() {
        let _m = MeleeAttackGoal;
        let _r = RangedAttackGoal;
        let _f = FleeCatGoal;
    }
}
