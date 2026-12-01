//! Throttled A* pathfinding over the tile grid, ported from
//! `reference/green-tech/component/pathfind.js` with the legacy bugs fixed.
//!
//! **Legacy Bug Fix #1 (SPEC.md §4.1.1):** the original code computed
//! `const dy = neighbourTile.y - neighbourTile.y;` (always 0), so the
//! diagonal corner-cutting check never fired. Here `dx`/`dy` are the actual
//! deltas between the current and next tile, and a diagonal step
//! (`dx.abs() + dy.abs() == 2`) requires BOTH orthogonal neighbors
//! `(curr.x, next.y)` and `(next.x, curr.y)` to be passable.

use std::collections::BinaryHeap;

use green_tech_protocol::EntityId;

use crate::config::{A_STAR_MAX_ITERATIONS, SQRT_2};

/// A tile coordinate in the grid.
pub type Tile = (u16, u16);

/// Binary min-heap entry: A* open set ordered by `f = g + h`.
#[derive(Copy, Clone)]
struct OpenNode {
    f: f32,
    g: f32,
    tile: Tile,
}

impl PartialEq for OpenNode {
    fn eq(&self, other: &Self) -> bool {
        self.f == other.f && self.g == other.g && self.tile == other.tile
    }
}
impl Eq for OpenNode {}
impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for OpenNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // BinaryHeap is a max-heap; reverse the f comparison (with a
        // deterministic tile tiebreak) so the smallest f pops first.
        other
            .f
            .partial_cmp(&self.f)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                other
                    .tile
                    .1
                    .cmp(&self.tile.1)
                    .then_with(|| other.tile.0.cmp(&self.tile.0))
            })
    }
}

/// Chebyshev-style heuristic from `pathfind.js`:
/// `h = dx + dy + (SQRT_2 - 2) * min(dx, dy)` (admissible for 8-way movement).
#[inline]
pub fn heuristic(node: Tile, goal: Tile) -> f32 {
    let dx = (node.0 as i32 - goal.0 as i32).abs() as f32;
    let dy = (node.1 as i32 - goal.1 as i32).abs() as f32;
    dx + dy + (SQRT_2 - 2.0) * dx.min(dy)
}

/// Callbacks the A* search needs from the world (implemented by `World`):
/// whether a tile blocks movement for the searching entity, and whether a
/// tile contains the search's target entity (goal test).
pub trait PathEnv {
    /// Is the tile at `(tx, ty)` passable for the mover? `ignore` lets the
    /// goal entity's own tile count as reachable.
    fn tile_passable(&self, tx: i32, ty: i32, ignore: Option<EntityId>) -> bool;
    /// True when the tile contains (or is adjacent to) the goal entity.
    fn tile_contains(&self, tx: i32, ty: i32, goal: EntityId) -> bool;
}

/// Runs A* from `start` toward `goal`, returning the path (including `start`
/// and the goal tile) or `None` when unreachable within the iteration budget.
///
/// The neighbor check applies the fixed diagonal rule: when moving diagonally
/// from `curr` to `next`, both orthogonal tiles `(curr.x, next.y)` and
/// `(next.x, curr.y)` must be passable — no corner clipping.
pub fn astar(
    env: &dyn PathEnv,
    start: Tile,
    goal: Tile,
    ignore: Option<EntityId>,
) -> Option<Vec<Tile>> {
    use std::collections::HashMap;

    let max_iterations = A_STAR_MAX_ITERATIONS;
    let mut open = BinaryHeap::new();
    // g-scores and parents, keyed by tile (deterministic content, never
    // iterated as unordered state).
    let mut g_score: HashMap<Tile, f32> = HashMap::new();
    let mut parent: HashMap<Tile, Tile> = HashMap::new();
    let mut closed: HashMap<Tile, ()> = HashMap::new();

    g_score.insert(start, 0.0);
    open.push(OpenNode {
        f: heuristic(start, goal),
        g: 0.0,
        tile: start,
    });

    let mut iterations = 0u32;
    while let Some(OpenNode {
        f: _,
        g,
        tile: curr,
    }) = open.pop()
    {
        if iterations >= max_iterations {
            break;
        }
        iterations += 1;

        if closed.contains_key(&curr) {
            continue;
        }
        closed.insert(curr, ());

        // Goal test: reached the goal tile, or a tile holding the goal entity.
        if curr == goal
            || env.tile_contains(curr.0 as i32, curr.1 as i32, ignore.unwrap_or(u64::MAX))
        {
            let mut path = vec![curr];
            let mut node = curr;
            while let Some(&p) = parent.get(&node) {
                path.push(p);
                node = p;
            }
            path.reverse();
            return Some(path);
        }

        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = curr.0 as i32 + dx;
                let ny = curr.1 as i32 + dy;
                if !crate::grid::in_bounds(nx, ny) {
                    continue;
                }
                let next = (nx as u16, ny as u16);

                let adx = (next.0 as i32 - curr.0 as i32).abs();
                let ady = (next.1 as i32 - curr.1 as i32).abs();

                // Legacy Bug Fix #1: real deltas, so diagonals are actually
                // detected (dx + dy == 2) and require both orthogonal
                // neighbors passable.
                if adx + ady == 2 {
                    let orth1 = env.tile_passable(curr.0 as i32, next.1 as i32, ignore);
                    let orth2 = env.tile_passable(next.0 as i32, curr.1 as i32, ignore);
                    if !orth1 || !orth2 {
                        continue;
                    }
                }

                if !env.tile_passable(nx, ny, ignore) {
                    continue;
                }
                if closed.contains_key(&next) {
                    continue;
                }

                let step_cost = if adx + ady == 2 { SQRT_2 } else { 1.0 };
                let tentative_g = g + step_cost;
                let better = match g_score.get(&next) {
                    Some(&existing) => tentative_g < existing,
                    None => true,
                };
                if better {
                    g_score.insert(next, tentative_g);
                    parent.insert(next, curr);
                    open.push(OpenNode {
                        f: tentative_g + heuristic(next, goal),
                        g: tentative_g,
                        tile: next,
                    });
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple env over a 20×20 passable grid with a set of blocked tiles.
    struct TestEnv {
        blocked: Vec<Tile>,
    }

    impl PathEnv for TestEnv {
        fn tile_passable(&self, tx: i32, ty: i32, _ignore: Option<EntityId>) -> bool {
            if !crate::grid::in_bounds(tx, ty) {
                return false;
            }
            !self.blocked.contains(&(tx as u16, ty as u16))
        }
        fn tile_contains(&self, _tx: i32, _ty: i32, _goal: EntityId) -> bool {
            false
        }
    }

    #[test]
    fn heuristic_is_chebyshev_style() {
        // Straight line: dx=3, dy=0 -> 3.
        assert_eq!(heuristic((0, 0), (3, 0)), 3.0);
        // Perfect diagonal: dx=dy=3 -> 6 - 0.586*3 ≈ 3*sqrt(2).
        let h = heuristic((0, 0), (3, 3));
        assert!((h - 3.0 * SQRT_2).abs() < 1e-4, "h = {h}");
    }

    #[test]
    fn astar_finds_straight_path() {
        let env = TestEnv { blocked: vec![] };
        let path = astar(&env, (5, 5), (8, 5), None).expect("path exists");
        assert_eq!(path.first(), Some(&(5, 5)));
        assert_eq!(path.last(), Some(&(8, 5)));
        // Monotone progress toward the goal.
        for pair in path.windows(2) {
            let d = (pair[1].0 as i32 - pair[0].0 as i32).abs()
                + (pair[1].1 as i32 - pair[0].1 as i32).abs();
            assert!(d == 1 || d == 2);
        }
    }

    /// **Legacy bug regression test:** a diagonal gap between two blocked
    /// orthogonal tiles must NOT be passable. With the legacy
    /// `neighbourTile.y - neighbourTile.y` bug the check always evaluated
    /// `dx + dy == 0` and clipped through.
    #[test]
    fn test_astar_no_diagonal_corner_clipping() {
        // Wall: column x=5 blocked at y=4 and row y=5 blocked at x=4 — a
        // diagonal "pinhole" at (5,5)/(4,4) corner.
        let env = TestEnv {
            blocked: vec![(5, 4), (4, 5), (5, 5)],
        };
        // Moving diagonally from (4,4) toward (6,6) must not step through
        // (5,5) while (5,4) and (4,5) are blocked.
        let path = astar(&env, (4, 4), (6, 6), None);
        assert!(path.is_some());
        for pair in path.expect("path exists").windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let adx = (b.0 as i32 - a.0 as i32).abs();
            let ady = (b.1 as i32 - a.1 as i32).abs();
            if adx == 1 && ady == 1 {
                // Both orthogonal neighbors of the diagonal step.
                let o1 = env.tile_passable(a.0 as i32, b.1 as i32, None);
                let o2 = env.tile_passable(b.0 as i32, a.1 as i32, None);
                assert!(
                    o1 && o2,
                    "diagonal step ({a:?})->({b:?}) clipped a blocked corner"
                );
            }
        }

        // And a fully-enclosed goal is unreachable.
        let env_walled = TestEnv {
            blocked: vec![
                (6, 5),
                (6, 6),
                (6, 7),
                (5, 7),
                (4, 7),
                (4, 6),
                (5, 5),
                (7, 5),
                (7, 6),
                (7, 7),
            ],
        };
        assert!(astar(&env_walled, (2, 2), (6, 6), None).is_none());
    }

    #[test]
    fn astar_routes_around_a_wall() {
        // Vertical wall x=5 from y=0..=8 with a gate at y=9.
        let mut blocked = vec![];
        for y in 0..=8 {
            blocked.push((5, y));
        }
        let env = TestEnv { blocked };
        let path = astar(&env, (2, 4), (8, 4), None).expect("path exists");
        assert!(
            path.contains(&(5, 9)) || path.iter().any(|&t| t.1 >= 9),
            "{path:?}"
        );
    }
}
