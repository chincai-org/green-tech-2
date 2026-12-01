//! Spatial grid: 200×200 tile occupancy index + AABB / radius queries
//! (`SPEC.md` §4.1 Legacy Bug Fix #2 — replaces the broken kd-tree).

use smallvec::SmallVec;

use green_tech_protocol::{EntityId, GRID_HEIGHT, GRID_WIDTH, TILE_SIZE};

use crate::config::WORLD_SIZE;

/// One grid tile's occupancy list. Entities with a body occupying a tile are
/// registered here for O(1) neighbor lookups and fast AABB range queries.
pub type TileOccupancy = SmallVec<[EntityId; 4]>;

/// World-space coordinate -> tile index, clamped to the grid.
#[inline]
pub fn tile_of(x: f32, y: f32) -> (u16, u16) {
    let tx = ((x / TILE_SIZE) as i32).clamp(0, GRID_WIDTH as i32 - 1) as u16;
    let ty = ((y / TILE_SIZE) as i32).clamp(0, GRID_HEIGHT as i32 - 1) as u16;
    (tx, ty)
}

/// Tile center in world units.
#[inline]
pub fn tile_center(tx: u16, ty: u16) -> (f32, f32) {
    ((tx as f32 + 0.5) * TILE_SIZE, (ty as f32 + 0.5) * TILE_SIZE)
}

#[inline]
pub fn in_bounds(tx: i32, ty: i32) -> bool {
    tx >= 0 && ty >= 0 && tx < GRID_WIDTH as i32 && ty < GRID_HEIGHT as i32
}

/// The 200×200 tile occupancy grid.
#[derive(Clone)]
pub struct SpatialGrid {
    pub width: u16,
    pub height: u16,
    occupancy: Vec<TileOccupancy>,
    dirty: Vec<usize>,
}

impl SpatialGrid {
    pub fn new() -> Self {
        let tiles = GRID_WIDTH as usize * GRID_HEIGHT as usize;
        SpatialGrid {
            width: GRID_WIDTH,
            height: GRID_HEIGHT,
            occupancy: vec![TileOccupancy::new(); tiles],
            dirty: Vec::with_capacity(1024),
        }
    }

    #[inline]
    fn index(&self, tx: u16, ty: u16) -> usize {
        ty as usize * self.width as usize + tx as usize
    }

    /// Registers an entity as occupying a tile.
    pub fn insert(&mut self, tx: u16, ty: u16, id: EntityId) {
        let idx = self.index(tx, ty);
        if self.occupancy[idx].is_empty() {
            self.dirty.push(idx);
        }
        if !self.occupancy[idx].contains(&id) {
            self.occupancy[idx].push(id);
        }
    }
    /// Removes an entity from a tile (swap-remove; occupancy lists are
    /// order-insensitive because queries sort/dedupe by id).
    pub fn remove(&mut self, tx: u16, ty: u16, id: EntityId) {
        let idx = self.index(tx, ty);
        if let Some(pos) = self.occupancy[idx].iter().position(|&e| e == id) {
            self.occupancy[idx].swap_remove(pos);
        }
    }

    /// Entities occupying one tile.
    pub fn at(&self, tx: u16, ty: u16) -> &TileOccupancy {
        &self.occupancy[self.index(tx, ty)]
    }

    /// Entities occupying any tile intersecting the world-space AABB
    /// `(min_x, min_y)..(max_x, max_y)`. Result is deduplicated and sorted
    /// by id for deterministic downstream iteration.
    pub fn query_aabb(&self, min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Vec<EntityId> {
        let (tx0, ty0) = tile_of(min_x.min(max_x), min_y.min(max_y));
        let (tx1, ty1) = tile_of(max_x.max(min_x), max_y.max(min_y));
        let mut out: Vec<EntityId> = Vec::new();
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                for &id in self.at(tx, ty) {
                    if !out.contains(&id) {
                        out.push(id);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// Entities occupying tiles within `radius` world units of `(x, y)`
    /// (tile-level granularity, matches the legacy collide_range checks).
    pub fn query_radius(&self, x: f32, y: f32, radius: f32) -> Vec<EntityId> {
        self.query_aabb(x - radius, y - radius, x + radius, y + radius)
    }

    /// Rebuilds the grid from a set of `(id, x, y)` body positions.
    pub fn rebuild_from<'a>(&mut self, bodies: impl Iterator<Item = (EntityId, f32, f32)> + 'a) {
        for idx in self.dirty.drain(..) {
            self.occupancy[idx].clear();
        }
        for (id, x, y) in bodies {
            let (tx, ty) = tile_of(x, y);
            let idx = self.index(tx, ty);
            if self.occupancy[idx].is_empty() {
                self.dirty.push(idx);
            }
            self.occupancy[idx].push(id);
        }
    }

    pub fn tile_count(&self) -> usize {
        self.occupancy.len()
    }
}

impl Default for SpatialGrid {
    fn default() -> Self {
        Self::new()
    }
}

/// Clamps a world position to the play bounds `[radius, WORLD_SIZE - radius]`.
pub fn clamp_to_world(x: f32, y: f32, radius: f32) -> (f32, f32) {
    (
        x.clamp(radius, WORLD_SIZE - radius),
        y.clamp(radius, WORLD_SIZE - radius),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_insert_query_aabb_radius() {
        let mut g = SpatialGrid::new();
        g.insert(0, 0, 10);
        g.insert(1, 0, 11);
        g.insert(5, 5, 12);

        // AABB over tiles 0..1 in x covers ids 10 and 11.
        let found = g.query_aabb(0.0, 0.0, TILE_SIZE * 2.0, TILE_SIZE);
        assert_eq!(found, vec![10, 11]);

        // Radius query around tile (5,5) center.
        let (cx, cy) = tile_center(5, 5);
        let found = g.query_radius(cx, cy, TILE_SIZE);
        assert_eq!(found, vec![12]);

        // Remove then query again.
        g.remove(0, 0, 10);
        assert!(!g.at(0, 0).contains(&10));
    }

    #[test]
    fn query_deduplicates_entities_spanning_tiles() {
        let mut g = SpatialGrid::new();
        // An entity is registered in two adjacent tiles; an AABB covering both
        // must report it once.
        g.insert(3, 3, 42);
        g.insert(4, 3, 42);
        let found = g.query_aabb(
            TILE_SIZE * 3.0,
            TILE_SIZE * 3.0,
            TILE_SIZE * 5.0,
            TILE_SIZE * 4.0,
        );
        assert_eq!(found, vec![42]);
    }

    #[test]
    fn rebuild_from_clears_stale_entries() {
        let mut g = SpatialGrid::new();
        g.insert(0, 0, 1);
        g.rebuild_from(std::iter::once((2, 512.0, 512.0)));
        assert!(g.at(0, 0).is_empty());
        let (tx, ty) = tile_of(512.0, 512.0);
        assert_eq!(g.at(tx, ty).as_slice(), &[2]);
    }
}
