//! net.minecraft.world.entity.ai.goal.PathNavigate -> path_navigate.rs
//! Navigation helper for mobs.

use crate::math::BlockPos;
use crate::core::pathfind::Pathfinder;

pub struct PathNavigate {
    pathfinder: Pathfinder,
    current_path: Vec<BlockPos>,
    path_index: usize,
}

impl PathNavigate {
    pub fn new() -> Self {
        Self {
            pathfinder: Pathfinder::new(32, 1.0),
            current_path: Vec::new(),
            path_index: 0,
        }
    }

    pub fn navigate_to<F>(
        &mut self,
        start: BlockPos,
        goal: BlockPos,
        is_walkable: F,
    ) where
        F: Fn(BlockPos) -> bool,
    {
        self.current_path = self.pathfinder.find_path(start, goal, is_walkable, None);
        self.path_index = 0;
    }

    pub fn current_target(&self) -> Option<BlockPos> {
        self.current_path.get(self.path_index).copied()
    }

    pub fn advance(&mut self) {
        if self.path_index < self.current_path.len() {
            self.path_index += 1;
        }
    }

    pub fn has_path(&self) -> bool {
        self.path_index < self.current_path.len()
    }
}

impl Default for PathNavigate {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigate_to_creates_path() {
        let mut nav = PathNavigate::new();
        let is_walkable = |_| true;
        nav.navigate_to(BlockPos::new(0, 5, 0), BlockPos::new(3, 5, 0), is_walkable);
        assert!(nav.has_path());
    }
}
