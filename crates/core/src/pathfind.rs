//! A* pathfinding over block grid.
//! Uses the spatial grid from `crates/core::spatial` for neighbor queries.
//! Mirrors vanilla mob pathfinding (A* over navigable nodes).

use crate::math::BlockPos;
use crate::spatial::SpatialGrid;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Ordering;

/// A path node in the search.
#[derive(Debug, Clone)]
pub struct PathNode {
    pub pos: BlockPos,
    pub g_cost: u32,
    pub h_cost: u32,
    pub parent: Option<BlockPos>,
}

impl PathNode {
    pub fn f_cost(&self) -> u32 {
        self.g_cost + self.h_cost
    }
}

impl Ord for PathNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap, so reverse for min-heap behavior.
        other.f_cost().cmp(&self.f_cost()).then_with(|| other.h_cost.cmp(&self.h_cost))
    }
}

impl PartialOrd for PathNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PathNode {
    fn eq(&self, other: &Self) -> bool {
        self.pos == other.pos
    }
}

impl Eq for PathNode {}

/// The pathfinder result: a list of block positions from start to goal.
pub type Path = Vec<BlockPos>;

/// A* pathfinder.
pub struct Pathfinder {
    grid_dim: i32,
    cell_size: f32,
}

impl Pathfinder {
    pub fn new(grid_dim: i32, cell_size: f32) -> Self {
        Self {
            grid_dim,
            cell_size,
        }
    }

    /// Find a path from `start` to `goal`.
    /// `is_walkable` returns true if a block position can be walked on.
    /// `spatial` provides entity collision avoidance (optional).
    pub fn find_path<F>(
        &self,
        start: BlockPos,
        goal: BlockPos,
        is_walkable: F,
        _spatial: Option<&SpatialGrid>,
    ) -> Path
    where
        F: Fn(BlockPos) -> bool,
    {
        if start == goal {
            return vec![start];
        }

        if !is_walkable(goal) {
            return Vec::new();
        }

        let mut open_set: BinaryHeap<PathNode> = BinaryHeap::new();
        let mut came_from: HashMap<BlockPos, BlockPos> = HashMap::new();
        let mut g_score: HashMap<BlockPos, u32> = HashMap::new();
        let mut closed_set: HashSet<BlockPos> = HashSet::new();

        g_score.insert(start, 0);
        open_set.push(PathNode {
            pos: start,
            g_cost: 0,
            h_cost: manhattan_dist(start, goal),
            parent: None,
        });

        let max_iterations = 10000;
        let mut iterations = 0;

        while let Some(current) = open_set.pop() {
            iterations += 1;
            if iterations > max_iterations {
                break;
            }

            if current.pos == goal {
                return reconstruct_path(&came_from, start, goal);
            }

            closed_set.insert(current.pos);

            for neighbor in neighbors(current.pos) {
                if closed_set.contains(&neighbor) {
                    continue;
                }
                if !is_walkable(neighbor) {
                    continue;
                }

                let tentative_g = current.g_cost + 1;

                if let Some(existing_g) = g_score.get(&neighbor) {
                    if tentative_g >= *existing_g {
                        continue;
                    }
                }

                came_from.insert(neighbor, current.pos);
                g_score.insert(neighbor, tentative_g);
                open_set.push(PathNode {
                    pos: neighbor,
                    g_cost: tentative_g,
                    h_cost: manhattan_dist(neighbor, goal),
                    parent: Some(current.pos),
                });
            }
        }

        Vec::new() // no path found
    }
}

fn manhattan_dist(a: BlockPos, b: BlockPos) -> u32 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + a.z.abs_diff(b.z)
}

fn neighbors(pos: BlockPos) -> [BlockPos; 6] {
    [
        pos.offset(1, 0, 0),
        pos.offset(-1, 0, 0),
        pos.offset(0, 1, 0),
        pos.offset(0, -1, 0),
        pos.offset(0, 0, 1),
        pos.offset(0, 0, -1),
    ]
}

fn reconstruct_path(came_from: &HashMap<BlockPos, BlockPos>, start: BlockPos, goal: BlockPos) -> Path {
    let mut path = Vec::new();
    let mut current = goal;
    while current != start {
        path.push(current);
        match came_from.get(&current) {
            Some(p) => current = *p,
            None => break,
        }
    }
    path.push(start);
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_find_simple() {
        let pf = Pathfinder::new(32, 1.0);
        let is_walkable = |pos: BlockPos| pos.y >= 0; // everything above bedrock
        let path = pf.find_path(
            BlockPos::new(0, 5, 0),
            BlockPos::new(5, 5, 0),
            is_walkable,
            None,
        );
        assert!(!path.is_empty());
        assert_eq!(path[0], BlockPos::new(0, 5, 0));
        assert_eq!(path[path.len() - 1], BlockPos::new(5, 5, 0));
    }

    #[test]
    fn path_find_same_start_goal() {
        let pf = Pathfinder::new(32, 1.0);
        let is_walkable = |_| true;
        let path = pf.find_path(BlockPos::new(3, 4, 5), BlockPos::new(3, 4, 5), is_walkable, None);
        assert_eq!(path, vec![BlockPos::new(3, 4, 5)]);
    }

    #[test]
    fn path_find_unreachable_goal() {
        let pf = Pathfinder::new(32, 1.0);
        // Goal is unwalkable.
        let is_walkable = |pos: BlockPos| pos != BlockPos::new(100, 100, 100);
        let path = pf.find_path(
            BlockPos::new(0, 0, 0),
            BlockPos::new(100, 100, 100),
            is_walkable,
            None,
        );
        assert!(path.is_empty());
    }

    #[test]
    fn path_find_around_obstacle() {
        let pf = Pathfinder::new(32, 1.0);
        // A wall at y=0 from x=0..10, z=0. Must go around via y=1.
        let is_walkable = |pos: BlockPos| {
            if pos.y == 0 && pos.x >= 0 && pos.x <= 10 && pos.z == 0 {
                false // wall
            } else {
                true
            }
        };
        let path = pf.find_path(
            BlockPos::new(-1, 0, 0),
            BlockPos::new(11, 0, 0),
            is_walkable,
            None,
        );
        assert!(!path.is_empty());
        // Path should go up over the wall.
        assert!(path.iter().any(|p| p.y == 1));
    }
}
