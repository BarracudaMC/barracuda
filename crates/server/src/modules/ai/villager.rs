//! AI goal implementations: villager specific.

use crate::modules::ai::goal::AiGoal;

pub struct VillagerHideGoal;
impl AiGoal for VillagerHideGoal {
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
    fn villager_hide_exists() {
        let _h = VillagerHideGoal;
    }
}
