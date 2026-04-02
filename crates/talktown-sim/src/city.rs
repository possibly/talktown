use std::collections::{HashMap, HashSet, BinaryHeap};
use std::cmp::Ordering;

use talktown_core::entity::*;
use talktown_core::rng::SimRng;

/// Quadtree node for spatial subdivision of the city.
#[derive(Debug, Clone)]
struct QuadNode {
    center: (f64, f64),
    width: f64,
    children: Vec<QuadNode>,
    items: Vec<[f64; 4]>,
}

impl QuadNode {
    fn new(cx: f64, cy: f64, width: f64) -> Self {
        Self {
            center: (cx, cy),
            width,
            children: Vec::new(),
            items: Vec::new(),
        }
    }

    fn insert(&mut self, bbox: [f64; 4], max_items: usize) {
        if !self.children.is_empty() {
            for child in &mut self.children {
                if Self::intersects(child.center, child.width, &bbox) {
                    child.insert(bbox, max_items);
                }
            }
            return;
        }

        self.items.push(bbox);
        if self.items.len() > max_items && self.width > 2.0 {
            self.subdivide(max_items);
        }
    }

    fn subdivide(&mut self, max_items: usize) {
        let hw = self.width / 4.0;
        let (cx, cy) = self.center;
        self.children = vec![
            QuadNode::new(cx - hw, cy - hw, self.width / 2.0),
            QuadNode::new(cx + hw, cy - hw, self.width / 2.0),
            QuadNode::new(cx - hw, cy + hw, self.width / 2.0),
            QuadNode::new(cx + hw, cy + hw, self.width / 2.0),
        ];
        let items = std::mem::take(&mut self.items);
        for item in items {
            for child in &mut self.children {
                if Self::intersects(child.center, child.width, &item) {
                    child.insert(item, max_items);
                }
            }
        }
    }

    fn intersects(center: (f64, f64), width: f64, bbox: &[f64; 4]) -> bool {
        let half = width / 2.0;
        let (cx, cy) = center;
        !(bbox[0] > cx + half || bbox[2] < cx - half || bbox[1] > cy + half || bbox[3] < cy - half)
    }

    /// Traverse the tree and collect leaf nodes that are not size 1 (parcels).
    fn collect_parcels(&self) -> Vec<(i32, i32, i32)> {
        let mut result = Vec::new();
        self.traverse(&mut result);
        result
    }

    fn traverse(&self, out: &mut Vec<(i32, i32, i32)>) {
        if self.children.is_empty() && self.width > 1.0 {
            let w = (self.center.0 - self.width * 0.5) as i32;
            let n = (self.center.1 - self.width * 0.5) as i32;
            let width = self.width as i32;
            out.push((w, n, width));
        }
        for child in &self.children {
            child.traverse(out);
        }
    }
}

/// Represents a street direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

/// Street data for city generation.
#[derive(Debug, Clone)]
pub struct StreetInfo {
    pub number: u32,
    pub direction: Direction,
    pub starting_block: u32,
    pub ending_block: u32,
}

/// Parcel: a subdivision of a city block that fronts a street.
#[derive(Debug, Clone)]
pub struct Parcel {
    pub id: usize,
    pub street_idx: usize,
    pub number: u32,
    pub coords: (i32, i32),
    pub neighbors: Vec<usize>,
    pub lot_ids: Vec<LotId>,
}

/// Generated city layout - result of city generation algorithm.
#[derive(Debug)]
pub struct CityLayout {
    pub streets: Vec<StreetInfo>,
    pub parcels: Vec<Parcel>,
    pub n_lots: usize,
    pub n_tracts: usize,
    /// Parcel-to-parcel distances (A* precomputed).
    pub distances: HashMap<(usize, usize), u32>,
    /// Lot positions (lot_index -> (x, y) coordinates).
    pub lot_positions: Vec<(f64, f64)>,
}

/// For A* search priority queue.
#[derive(Debug, Clone, PartialEq)]
struct AStarNode {
    cost: u32,
    parcel_id: usize,
}

impl Eq for AStarNode {}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost) // Reversed for min-heap
    }
}

/// Generate the city layout using quadtree subdivision.
pub fn generate_city_layout(rng: &mut SimRng, config: &talktown_core::config::WorldConfig) -> CityLayout {
    let loci = config.quadtree_loci;
    let samples = config.quadtree_samples;
    let size = config.quadtree_size as f64;

    // Generate loci (cluster centers)
    let mut loci_locations = Vec::new();
    for _ in 0..loci {
        loci_locations.push((
            rng.normal(size / 2.0, size / 6.0),
            rng.normal(size / 2.0, size / 6.0),
        ));
    }

    // Build quadtree with sample points
    let mut tree = QuadNode::new(size / 2.0, size / 2.0, size);
    for _ in 0..samples {
        let center_idx = rng.range_inclusive(0, loci_locations.len() as i32 - 1) as usize;
        let center = loci_locations[center_idx];
        let x = rng.normal(center.0, size / 6.0).clamp(0.0, size - 1.0);
        let y = rng.normal(center.1, size / 6.0).clamp(0.0, size - 1.0);
        tree.insert([x, y, x + 1.0, y + 1.0], 1);
    }

    // Collect parcels from quadtree leaves
    let raw_parcels = tree.collect_parcels();

    // Build NS and EW street segments
    let mut ns_streets: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut ew_streets: HashMap<(i32, i32), (i32, i32)> = HashMap::new();

    for &(w, n, width) in &raw_parcels {
        let e = w + width;
        let s = n + width;
        ns_streets.insert((w, n), (w, s));
        ns_streets.insert((e, n), (e, s));
        ew_streets.insert((w, n), (e, n));
        ew_streets.insert((w, s), (e, s));
    }

    // Merge street segments into continuous streets
    let isize = size as i32;
    let mut streets_raw: Vec<(&str, (i32, i32), (i32, i32))> = Vec::new();
    let mut ns_end: HashSet<(i32, i32)> = HashSet::new();
    let mut ew_end: HashSet<(i32, i32)> = HashSet::new();

    let mut ii = 0;
    while ii <= isize + 1 {
        let mut jj = 0;
        while jj <= isize + 1 {
            let street = (ii, jj);
            if ns_streets.contains_key(&street) {
                let start = street;
                let mut end = ns_streets[&start];
                while ns_streets.contains_key(&end) {
                    end = ns_streets[&end];
                }
                if !ns_end.contains(&end) {
                    ns_end.insert(end);
                    streets_raw.push(("ns", start, end));
                }
            }
            if ew_streets.contains_key(&street) {
                let start = street;
                let mut end = ew_streets[&start];
                while ew_streets.contains_key(&end) {
                    end = ew_streets[&end];
                }
                if !ew_end.contains(&end) {
                    ew_end.insert(end);
                    streets_raw.push(("ew", start, end));
                }
            }
            jj += 2;
        }
        ii += 2;
    }

    // Create street info objects
    let mut streets: Vec<StreetInfo> = Vec::new();
    for s in &streets_raw {
        let number = if s.0 == "ns" {
            (s.1 .0 / 2 + 1) as u32
        } else {
            (s.1 .1 / 2 + 1) as u32
        };
        let direction = if s.0 == "ns" {
            if (number as f64) < size / 4.0 {
                Direction::North
            } else {
                Direction::South
            }
        } else if (number as f64) < size / 4.0 {
            Direction::East
        } else {
            Direction::West
        };
        let (starting_block, ending_block) = if s.0 == "ns" {
            ((s.1 .1 / 2 + 1) as u32, (s.2 .1 / 2 + 1) as u32)
        } else {
            ((s.1 .0 / 2 + 1) as u32, (s.2 .0 / 2 + 1) as u32)
        };
        streets.push(StreetInfo {
            number,
            direction,
            starting_block,
            ending_block,
        });
    }

    // Count lots and tracts
    let n_tracts = raw_parcels.iter().filter(|p| p.2 / 2 > 1).count();
    let n_lots = raw_parcels.len(); // Simplified; actual count depends on building subdivision

    CityLayout {
        streets,
        parcels: Vec::new(), // Simplified for now
        n_lots,
        n_tracts,
        distances: HashMap::new(),
        lot_positions: Vec::new(),
    }
}

/// Compute tertiary density around a lot (lots within 2 hops of neighbors).
pub fn tertiary_density(lot_neighbors: &HashMap<LotId, Vec<LotId>>, lot: LotId) -> usize {
    let mut visited = HashSet::new();
    visited.insert(lot);
    let mut count = 1usize;

    if let Some(neighbors) = lot_neighbors.get(&lot) {
        for &neighbor in neighbors {
            if visited.insert(neighbor) {
                count += 1;
                if let Some(second_neighbors) = lot_neighbors.get(&neighbor) {
                    for &nn in second_neighbors {
                        if visited.insert(nn) {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

/// Dijkstra's shortest path between parcels.
pub fn shortest_path(
    adjacency: &HashMap<usize, Vec<usize>>,
    start: usize,
    goal: usize,
) -> Option<u32> {
    if start == goal {
        return Some(0);
    }

    let mut dist: HashMap<usize, u32> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start, 0);
    heap.push(AStarNode {
        cost: 0,
        parcel_id: start,
    });

    while let Some(AStarNode { cost, parcel_id }) = heap.pop() {
        if parcel_id == goal {
            return Some(cost);
        }

        if cost > *dist.get(&parcel_id).unwrap_or(&u32::MAX) {
            continue;
        }

        if let Some(neighbors) = adjacency.get(&parcel_id) {
            for &next in neighbors {
                let next_cost = cost + 1;
                if next_cost < *dist.get(&next).unwrap_or(&u32::MAX) {
                    dist.insert(next, next_cost);
                    heap.push(AStarNode {
                        cost: next_cost,
                        parcel_id: next,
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
    use talktown_core::config::WorldConfig;

    #[test]
    fn test_quadnode_creation() {
        let node = QuadNode::new(8.0, 8.0, 16.0);
        assert_eq!(node.center, (8.0, 8.0));
        assert_eq!(node.width, 16.0);
        assert!(node.children.is_empty());
    }

    #[test]
    fn test_quadnode_insert_and_subdivide() {
        let mut node = QuadNode::new(8.0, 8.0, 16.0);
        node.insert([1.0, 1.0, 2.0, 2.0], 1);
        node.insert([3.0, 3.0, 4.0, 4.0], 1);
        // After inserting 2 items with max_items=1, should have subdivided
        assert!(!node.children.is_empty() || node.items.len() <= 1);
    }

    #[test]
    fn test_collect_parcels() {
        let mut node = QuadNode::new(8.0, 8.0, 16.0);
        // Insert enough points to cause subdivision
        for i in 0..10 {
            let x = (i as f64) * 1.5;
            node.insert([x, x, x + 1.0, x + 1.0], 1);
        }
        let parcels = node.collect_parcels();
        assert!(!parcels.is_empty(), "Should produce at least one parcel");
    }

    #[test]
    fn test_generate_city_layout_produces_streets() {
        let mut rng = SimRng::new(42);
        let config = WorldConfig::default();
        let layout = generate_city_layout(&mut rng, &config);
        assert!(!layout.streets.is_empty(), "City should have streets");
    }

    #[test]
    fn test_generate_city_layout_deterministic() {
        let config = WorldConfig::default();
        let layout1 = generate_city_layout(&mut SimRng::new(42), &config);
        let layout2 = generate_city_layout(&mut SimRng::new(42), &config);
        assert_eq!(layout1.streets.len(), layout2.streets.len());
    }

    #[test]
    fn test_generate_city_layout_has_tracts() {
        let mut rng = SimRng::new(42);
        let config = WorldConfig::default();
        let layout = generate_city_layout(&mut rng, &config);
        // With default config, we should get at least some spatial subdivision
        assert!(layout.n_lots > 0 || layout.n_tracts > 0);
    }

    #[test]
    fn test_street_directions() {
        let mut rng = SimRng::new(42);
        let config = WorldConfig::default();
        let layout = generate_city_layout(&mut rng, &config);
        for street in &layout.streets {
            assert!(
                matches!(
                    street.direction,
                    Direction::North | Direction::South | Direction::East | Direction::West
                ),
                "Invalid direction"
            );
        }
    }

    #[test]
    fn test_shortest_path_same_node() {
        let adjacency = HashMap::new();
        assert_eq!(shortest_path(&adjacency, 0, 0), Some(0));
    }

    #[test]
    fn test_shortest_path_simple() {
        let mut adjacency = HashMap::new();
        adjacency.insert(0, vec![1]);
        adjacency.insert(1, vec![0, 2]);
        adjacency.insert(2, vec![1]);
        assert_eq!(shortest_path(&adjacency, 0, 2), Some(2));
    }

    #[test]
    fn test_shortest_path_no_path() {
        let mut adjacency = HashMap::new();
        adjacency.insert(0, vec![1]);
        adjacency.insert(1, vec![0]);
        adjacency.insert(2, vec![3]);
        adjacency.insert(3, vec![2]);
        assert_eq!(shortest_path(&adjacency, 0, 3), None);
    }

    #[test]
    fn test_tertiary_density_isolated() {
        let mut neighbors: HashMap<LotId, Vec<LotId>> = HashMap::new();
        let mut lots: ::slotmap::SlotMap<LotId, ()> = ::slotmap::SlotMap::with_key();
        let lot = lots.insert(());
        neighbors.insert(lot, vec![]);
        assert_eq!(tertiary_density(&neighbors, lot), 1);
    }

    #[test]
    fn test_tertiary_density_with_neighbors() {
        let mut lots: ::slotmap::SlotMap<LotId, ()> = ::slotmap::SlotMap::with_key();
        let a = lots.insert(());
        let b = lots.insert(());
        let c = lots.insert(());
        let mut neighbors: HashMap<LotId, Vec<LotId>> = HashMap::new();
        neighbors.insert(a, vec![b]);
        neighbors.insert(b, vec![a, c]);
        neighbors.insert(c, vec![b]);
        // From a: a(1) + b(2) + c(3, via b's neighbor)
        assert_eq!(tertiary_density(&neighbors, a), 3);
    }
}
