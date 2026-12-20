//! net.minecraft.world.entity.ai.goal.GoalSelector -> goal_selector.rs
//! Priority-based AI goal selector.

use crate::modules::ai::goal::{AiGoal, GoalEntry, GoalPriority};
use std::collections::BTreeMap;

/// Goal selector: runs the highest-priority valid goal.
pub struct GoalSelector {
    /// Goals grouped by priority (BTreeMap gives descending priority order).
    goals: BTreeMap<GoalPriority, Vec<Box<dyn AiGoal>>>,
}

impl GoalSelector {
    pub fn new() -> Self {
        Self {
            goals: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, priority: GoalPriority, goal: Box<dyn AiGoal>) {
        self.goals.entry(priority).or_default().push(goal);
    }

    /// Tick all goals: pick highest priority valid goal and run it.
    pub fn tick(&mut self) {
        // Find highest priority goal that can start.
        for (_, goals) in self.goals.iter_mut().rev() {
            for goal in goals.iter_mut() {
                if goal.can_start() {
                    if goal.can_continue() {
                        goal.tick();
                    } else {
                        goal.start();
                        goal.tick();
                    }
                    return;
                }
            }
        }
    }
}

impl Default for GoalSelector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FirstGoal;
    impl AiGoal for FirstGoal {
        fn can_start(&self) -> bool { true }
        fn can_continue(&self) -> bool { true }
        fn start(&mut self) {}
        fn tick(&mut self) {}
        fn stop(&mut self) {}
    }

    struct SecondGoal;
    impl AiGoal for SecondGoal {
        fn can_start(&self) -> bool { true }
        fn can_continue(&self) -> bool { true }
        fn start(&mut self) {}
        fn tick(&mut self) {}
        fn stop(&mut self) {}
    }

    #[test]
    fn selector_picks_highest_priority() {
        let mut sel = GoalSelector::new();
        sel.add(GoalPriority::Normal, Box::new(FirstGoal));
        sel.add(GoalPriority::Critical, Box::new(SecondGoal));
        sel.tick(); // should pick Critical
        sel.tick(); // should continue Critical
    }
}
