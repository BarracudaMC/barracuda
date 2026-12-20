//! net.minecraft.world.entity.ai.goal.Goal -> goal.rs
//! AI goal trait: Pumpkin-style goal selector.

use crate::math::Vec3;

/// An AI goal with priority-based selection.
pub trait AiGoal: Send + Sync + 'static {
    /// Can this goal start executing?
    fn can_start(&self) -> bool;
    /// Can this goal continue executing?
    fn can_continue(&self) -> bool;
    /// Start executing the goal.
    fn start(&mut self);
    /// Tick the goal (called every game tick while active).
    fn tick(&mut self);
    /// Stop executing the goal.
    fn stop(&mut self);
}

/// Priority of a goal in the selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GoalPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// A goal entry in the selector with its priority.
pub struct GoalEntry {
    pub priority: GoalPriority,
    pub goal: Box<dyn AiGoal>,
}

impl GoalEntry {
    pub fn new(priority: GoalPriority, goal: Box<dyn AiGoal>) -> Self {
        Self { priority, goal }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestGoal {
        started: bool,
        running: bool,
    }

    impl AiGoal for TestGoal {
        fn can_start(&self) -> bool { true }
        fn can_continue(&self) -> bool { self.running }
        fn start(&mut self) { self.started = true; self.running = true; }
        fn tick(&mut self) {}
        fn stop(&mut self) { self.running = false; }
    }

    #[test]
    fn goal_lifecycle() {
        let mut g = TestGoal { started: false, running: false };
        assert!(g.can_start());
        g.start();
        assert!(g.started);
        assert!(g.can_continue());
        g.tick();
        g.stop();
        assert!(!g.running);
    }
}
