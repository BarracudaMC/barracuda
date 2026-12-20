//! AI goal implementations: passive mobs.

use crate::modules::ai::goal::AiGoal;
use crate::math::Vec3;

pub struct WanderGoal;
impl AiGoal for WanderGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct LookAtPlayerGoal;
impl AiGoal for LookAtPlayerGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct SwimGoal;
impl AiGoal for SwimGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct BreedGoal;
impl AiGoal for BreedGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct FollowParentGoal;
impl AiGoal for FollowParentGoal {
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
    fn passive_goals_exist() {
        let _w = WanderGoal;
        let _l = LookAtPlayerGoal;
        let _s = SwimGoal;
        let _b = BreedGoal;
        let _f = FollowParentGoal;
    }
}
