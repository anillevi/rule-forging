use crate::genome::{Topology, VoidPattern};

pub const MAX_NODES: usize = 40;
pub const MAX_DIRS: usize = 8;
pub const NONE_NODE: u8 = 255;

/// Precomputed spatial, topological, and directional graph for any board topology.
#[derive(Clone, Debug)]
pub struct BoardGraph {
    pub num_nodes: usize,
    pub num_dirs: usize,
    /// Directional step table: `dir_step[u][d]` = neighbor of `u` in direction `d` (or NONE_NODE).
    pub dir_step: [[u8; MAX_DIRS]; MAX_NODES],
    /// When moving from `u` in direction `d`, the continuation direction from the destination node.
    /// Usually `d`, except when thrusting through a ConcentricRings hub!
    pub dir_cont: [[u8; MAX_DIRS]; MAX_NODES],
    /// Opposite direction index for each direction `d`.
    pub opp_dir: [u8; MAX_DIRS],
    /// Deduplicated adjacency list for fast iteration.
    pub neighbors: [[u8; 10]; MAX_NODES],
    pub deg: [u8; MAX_NODES],
    /// Normalized 2D rendering coordinates in roughly [-1.0, 1.0].
    pub pos: [(f32, f32); MAX_NODES],
    /// Human-readable short coordinate label for each node (e.g., "A1", "C3", "H0").
    pub labels: Vec<String>,
    /// Void/chasm positions (for visual rendering on SquareVoidGrid / HexGrid center void).
    pub voids: Vec<(f32, f32)>,
    /// Explicit undirected edges `(u, v)` with `u < v` for rendering graphs.
    pub edges: Vec<(u8, u8)>,
    /// Explicit triangular faces `[a, b, c]` for Triad pattern detection & planar rendering.
    pub triangles: Vec<[u8; 3]>,
    /// Sanctuary / Nexus-well nodes (symmetric high-value control nodes).
    pub sanctuaries: Vec<u8>,
    /// Central node(s) closest to origin (used for Sanctum / Apex win checks & heuristic centrality).
    pub center_nodes: Vec<u8>,
    /// Connection zones for PathConnection: `conn_zone_a[p]` must connect to `conn_zone_b[p]`.
    pub conn_zone_a: [u64; 2],
    pub conn_zone_b: [u64; 2],
    /// Far/promotion zones for each player (`far_zone[0]` = P1's target rim, `far_zone[1]` = P2's target rim).
    pub far_zone: [u64; 2],
    /// Symmetric starting positions for HomeRows / InterleavedRing / NexusAndVanguard setups.
    pub home_nodes: [Vec<u8>; 2],
    /// Dedicated starting node for each player's Sovereign Nexus piece.
    pub nexus_home: [u8; 2],
    /// Precomputed 180-degree symmetric mirror node for each node (useful for symmetry checks).
    pub mirror: [u8; MAX_NODES],
    /// Node centrality score in [0.0, 1.0].
    pub centrality: [f32; MAX_NODES],
    /// Cell radius hint for SVG rendering.
    pub cell_radius: f32,
}

impl BoardGraph {
    pub fn build(topology: Topology) -> Self {
        match topology {
            Topology::HexGrid { radius, center_void } => build_hex(radius, center_void),
            Topology::SquareVoidGrid { size, void_pattern, diag_adj } => {
                build_square_void(size, void_pattern, diag_adj)
            }
            Topology::ConcentricRings { rings, spokes, has_hub } => {
                build_concentric_rings(rings, spokes, has_hub)
            }
            Topology::TriangularNetwork { layers, cross_chords } => {
                build_triangular_network(layers, cross_chords)
            }
        }
    }

    #[inline]
    pub fn is_adjacent(&self, a: u8, b: u8) -> bool {
        let d = self.deg[a as usize] as usize;
        for i in 0..d {
            if self.neighbors[a as usize][i] == b {
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn is_sanctuary(&self, n: u8) -> bool {
        self.sanctuaries.contains(&n)
    }

    #[inline]
    pub fn is_center(&self, n: u8) -> bool {
        self.center_nodes.contains(&n)
    }

    fn empty(num_dirs: usize) -> Self {
        let mut dir_cont = [[0u8; MAX_DIRS]; MAX_NODES];
        for i in 0..MAX_NODES {
            for d in 0..MAX_DIRS {
                dir_cont[i][d] = d as u8;
            }
        }
        Self {
            num_nodes: 0,
            num_dirs,
            dir_step: [[NONE_NODE; MAX_DIRS]; MAX_NODES],
            dir_cont,
            opp_dir: [0; MAX_DIRS],
            neighbors: [[NONE_NODE; 10]; MAX_NODES],
            deg: [0; MAX_NODES],
            pos: [(0.0, 0.0); MAX_NODES],
            labels: Vec::new(),
            voids: Vec::new(),
            edges: Vec::new(),
            triangles: Vec::new(),
            sanctuaries: Vec::new(),
            center_nodes: Vec::new(),
            conn_zone_a: [0; 2],
            conn_zone_b: [0; 2],
            far_zone: [0; 2],
            home_nodes: [Vec::new(), Vec::new()],
            nexus_home: [0, 0],
            mirror: [0; MAX_NODES],
            centrality: [0.0; MAX_NODES],
            cell_radius: 0.14,
        }
    }

    fn finalize_derived(&mut self) {
        // Build deduplicated neighbor list and undirected edges from dir_step
        self.edges.clear();
        for u in 0..self.num_nodes {
            self.deg[u] = 0;
            for d in 0..self.num_dirs {
                let v = self.dir_step[u][d];
                if v != NONE_NODE && (v as usize) < self.num_nodes {
                    self.add_neighbor(u, v);
                }
            }
        }
        // Symmetrize adjacency (important for ring hub connections)
        for u in 0..self.num_nodes {
            let deg_u = self.deg[u] as usize;
            let mut copy = [NONE_NODE; 10];
            copy[..deg_u].copy_from_slice(&self.neighbors[u][..deg_u]);
            for i in 0..deg_u {
                let v = copy[i] as usize;
                self.add_neighbor(v, u as u8);
            }
        }
        // Collect unique undirected edges
        for u in 0..self.num_nodes {
            for i in 0..(self.deg[u] as usize) {
                let v = self.neighbors[u][i] as usize;
                if u < v {
                    self.edges.push((u as u8, v as u8));
                }
            }
        }
        // Discover all triangles (a < b < c mutually adjacent)
        self.triangles.clear();
        for a in 0..self.num_nodes {
            let da = self.deg[a] as usize;
            for i in 0..da {
                let b = self.neighbors[a][i] as usize;
                if b <= a {
                    continue;
                }
                for j in (i + 1)..da {
                    let c = self.neighbors[a][j] as usize;
                    if c <= a {
                        continue;
                    }
                    let (lo, hi) = if b < c { (b, c) } else { (c, b) };
                    if self.is_adjacent(lo as u8, hi as u8) {
                        let tri = [a as u8, lo as u8, hi as u8];
                        if !self.triangles.contains(&tri) {
                            self.triangles.push(tri);
                        }
                    }
                }
            }
        }
        // Compute mirror map (180-degree point reflection around origin) and centrality
        let mut max_dist = 0.001f32;
        for u in 0..self.num_nodes {
            let (x, y) = self.pos[u];
            let dist = (x * x + y * y).sqrt();
            if dist > max_dist {
                max_dist = dist;
            }
            // Find closest node to (-x, -y)
            let mut best = u;
            let mut best_d2 = f32::MAX;
            for v in 0..self.num_nodes {
                let dx = self.pos[v].0 + x;
                let dy = self.pos[v].1 + y;
                let d2 = dx * dx + dy * dy;
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = v;
                }
            }
            self.mirror[u] = best as u8;
        }
        for u in 0..self.num_nodes {
            let (x, y) = self.pos[u];
            let dist = (x * x + y * y).sqrt();
            self.centrality[u] = (1.0 - (dist / (max_dist + 0.05))).clamp(0.0, 1.0);
        }
    }

    fn add_neighbor(&mut self, u: usize, v: u8) {
        let d = self.deg[u] as usize;
        for i in 0..d {
            if self.neighbors[u][i] == v {
                return;
            }
        }
        if d < 10 {
            self.neighbors[u][d] = v;
            self.deg[u] = (d + 1) as u8;
        }
    }
}

fn build_hex(radius: u8, center_void: bool) -> BoardGraph {
    let r_i = radius.clamp(2, 3) as i32;
    let mut g = BoardGraph::empty(6);
    g.opp_dir = [3, 4, 5, 0, 1, 2, 0, 0];

    let mut coords: Vec<(i32, i32)> = Vec::new();
    for r in -r_i..=r_i {
        for q in -r_i..=r_i {
            let s = -q - r;
            if q.abs().max(r.abs()).max(s.abs()) <= r_i {
                if center_void && q == 0 && r == 0 {
                    continue;
                }
                coords.push((q, r));
            }
        }
    }
    let scale = 1.0 / ((r_i as f32) * 1.95);
    g.cell_radius = if r_i == 2 { 0.165 } else { 0.118 };
    let sqrt3 = 1.7320508f32;
    if center_void {
        g.voids.push((0.0, 0.0));
    }

    g.num_nodes = coords.len();
    for (idx, &(q, r)) in coords.iter().enumerate() {
        // Pointy-top axial to 2D
        let x = sqrt3 * (q as f32 + (r as f32) * 0.5) * scale;
        let y = 1.5 * (r as f32) * scale;
        g.pos[idx] = (x, y);
        let row_char = (b'A' + (r + r_i) as u8) as char;
        let col_num = (q + r_i + 1) as u8;
        g.labels.push(format!("{}{}", row_char, col_num));
    }

    let dirs: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];
    for (idx, &(q, r)) in coords.iter().enumerate() {
        for (d, &(dq, dr)) in dirs.iter().enumerate() {
            if let Some(nidx) = coords.iter().position(|&(nq, nr)| nq == q + dq && nr == r + dr) {
                g.dir_step[idx][d] = nidx as u8;
            }
        }
    }

    // Connection zones: P1 connects West (q == -R) to East (q == +R);
    // P2 connects North-West (r == -R) to South-East (r == +R).
    for (idx, &(q, r)) in coords.iter().enumerate() {
        let bit = 1u64 << idx;
        if q == -r_i {
            g.conn_zone_a[0] |= bit;
            g.far_zone[1] |= bit;
        }
        if q == r_i {
            g.conn_zone_b[0] |= bit;
            g.far_zone[0] |= bit;
        }
        if r == -r_i {
            g.conn_zone_a[1] |= bit;
        }
        if r == r_i {
            g.conn_zone_b[1] |= bit;
        }
    }

    // Sanctuaries: 3 or 5 symmetric axial nodes
    let sanc_coords: Vec<(i32, i32)> = if center_void {
        vec![(1, 0), (-1, 0), (0, 1), (0, -1)]
    } else if r_i == 2 {
        vec![(0, 0), (1, -1), (-1, 1), (-1, 0), (1, 0)]
    } else {
        vec![(0, 0), (2, -1), (-2, 1), (-1, -1), (1, 1)]
    };
    for (sq, sr) in sanc_coords {
        if let Some(i) = coords.iter().position(|&c| c == (sq, sr)) {
            g.sanctuaries.push(i as u8);
        }
    }

    // Center nodes
    for (idx, &(q, r)) in coords.iter().enumerate() {
        let dist = q.abs().max(r.abs()).max((-q - r).abs());
        if (!center_void && dist == 0) || (center_void && dist == 1) {
            g.center_nodes.push(idx as u8);
        }
    }

    // Symmetric home setups: P1 on West-North-West, P2 exact 180-deg opposite
    let p1_home: Vec<(i32, i32)> = if r_i == 2 {
        vec![(-2, 0), (-2, 1), (-1, -1), (-1, 2)]
    } else {
        vec![(-3, 0), (-3, 1), (-3, 2), (-2, -1), (-2, 3)]
    };
    for &(q, r) in &p1_home {
        if let Some(i) = coords.iter().position(|&c| c == (q, r)) {
            g.home_nodes[0].push(i as u8);
        }
        if let Some(j) = coords.iter().position(|&c| c == (-q, -r)) {
            g.home_nodes[1].push(j as u8);
        }
    }
    g.nexus_home[0] = coords.iter().position(|&c| c == (-r_i, 0)).unwrap_or(0) as u8;
    g.nexus_home[1] = coords.iter().position(|&c| c == (r_i, 0)).unwrap_or(g.num_nodes - 1) as u8;

    g.finalize_derived();
    g
}

fn build_square_void(size: u8, void_pattern: VoidPattern, diag_adj: bool) -> BoardGraph {
    let n = size.clamp(5, 6) as i32;
    let num_dirs = if diag_adj { 8 } else { 4 };
    let mut g = BoardGraph::empty(num_dirs);
    if diag_adj {
        g.opp_dir = [4, 5, 6, 7, 0, 1, 2, 3];
    } else {
        g.opp_dir = [2, 3, 0, 1, 0, 0, 0, 0];
    }

    let is_void = |r: i32, c: i32| -> bool {
        match void_pattern {
            VoidPattern::CenterCross => {
                if n == 5 {
                    (r == 1 && c == 2) || (r == 3 && c == 2) || (r == 2 && c == 1) || (r == 2 && c == 3)
                } else {
                    (r == 1 && c == 2) || (r == 4 && c == 3) || (r == 2 && c == 4) || (r == 3 && c == 1)
                }
            }
            VoidPattern::CornerNotches => {
                let corner = (r == 0 || r == n - 1) && (c == 0 || c == n - 1);
                let mid = if n == 5 { r == 2 && c == 2 } else { (r == 2 && c == 2) || (r == 3 && c == 3) };
                corner || mid
            }
            VoidPattern::TwinPillars => {
                if n == 5 {
                    (r == 1 && c == 1) || (r == 3 && c == 3) || (r == 1 && c == 3) || (r == 3 && c == 1)
                } else {
                    (r == 1 && c == 1) || (r == 4 && c == 4) || (r == 1 && c == 4) || (r == 4 && c == 1)
                        || (r == 2 && c == 2) || (r == 3 && c == 3)
                }
            }
            VoidPattern::ArenaChasm => {
                if n == 5 {
                    (r == 0 && c == 2) || (r == 4 && c == 2) || (r == 2 && c == 0) || (r == 2 && c == 4)
                } else {
                    (r == 2 || r == 3) && (c == 2 || c == 3)
                }
            }
        }
    };

    let mut coords: Vec<(i32, i32)> = Vec::new();
    let half = (n - 1) as f32 * 0.5;
    let step = 1.68 / (n as f32);
    g.cell_radius = step * 0.44;

    for r in 0..n {
        for c in 0..n {
            let x = (c as f32 - half) * step;
            let y = (r as f32 - half) * step;
            if is_void(r, c) {
                g.voids.push((x, y));
            } else {
                coords.push((r, c));
            }
        }
    }

    g.num_nodes = coords.len();
    for (idx, &(r, c)) in coords.iter().enumerate() {
        let x = (c as f32 - half) * step;
        let y = (r as f32 - half) * step;
        g.pos[idx] = (x, y);
        let col_char = (b'A' + c as u8) as char;
        g.labels.push(format!("{}{}", col_char, r + 1));
    }

    let dirs4: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let dirs8: [(i32, i32); 8] = [
        (0, 1), (1, 1), (1, 0), (1, -1),
        (0, -1), (-1, -1), (-1, 0), (-1, 1),
    ];

    for (idx, &(r, c)) in coords.iter().enumerate() {
        for d in 0..num_dirs {
            let (dr, dc) = if diag_adj { dirs8[d] } else { dirs4[d] };
            if let Some(nidx) = coords.iter().position(|&(nr, nc)| nr == r + dr && nc == c + dc) {
                g.dir_step[idx][d] = nidx as u8;
            }
        }
    }

    // Connection zones: P1 connects Left (c==0) to Right (c==n-1), P2 connects Top (r==0) to Bottom (r==n-1)
    for (idx, &(r, c)) in coords.iter().enumerate() {
        let bit = 1u64 << idx;
        if c == 0 {
            g.conn_zone_a[0] |= bit;
        }
        if c == n - 1 {
            g.conn_zone_b[0] |= bit;
        }
        if r == 0 {
            g.conn_zone_a[1] |= bit;
            g.far_zone[1] |= bit;
        }
        if r == n - 1 {
            g.conn_zone_b[1] |= bit;
            g.far_zone[0] |= bit;
        }
    }

    // Sanctuaries: symmetric interior nodes
    let mut ranked: Vec<(usize, f32)> = (0..g.num_nodes)
        .map(|i| {
            let (x, y) = g.pos[i];
            (i, x * x + y * y)
        })
        .collect();
    ranked.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    let num_sanc = if g.num_nodes >= 24 { 5 } else { 4 };
    for &(i, d2) in ranked.iter().take(num_sanc) {
        g.sanctuaries.push(i as u8);
        if d2 < 0.16 {
            g.center_nodes.push(i as u8);
        }
    }
    if g.center_nodes.is_empty() && !ranked.is_empty() {
        g.center_nodes.push(ranked[0].0 as u8);
    }

    // Symmetric home nodes: P1 top row (r==0), P2 bottom row (r==n-1)
    for (idx, &(r, _c)) in coords.iter().enumerate() {
        if r == 0 {
            g.home_nodes[0].push(idx as u8);
        } else if r == n - 1 {
            g.home_nodes[1].push(idx as u8);
        }
    }
    // Reverse P2 home nodes so indices match 180-deg reflection
    g.home_nodes[1].reverse();

    // Trim to at most 4 starting pieces each (symmetric)
    while g.home_nodes[0].len() > 4 {
        g.home_nodes[0].pop();
        g.home_nodes[1].pop();
    }
    let mid_idx = g.home_nodes[0].len() / 2;
    g.nexus_home[0] = g.home_nodes[0][mid_idx];
    g.nexus_home[1] = g.home_nodes[1][mid_idx];

    g.finalize_derived();
    g
}

fn build_concentric_rings(rings: u8, spokes: u8, has_hub: bool) -> BoardGraph {
    let num_rings = rings.clamp(2, 3) as usize;
    let num_spokes = if spokes >= 8 { 8usize } else { 6usize };
    // Directions on ring nodes: 0 = CW, 1 = Outward, 2 = CCW, 3 = Inward
    // On hub (if present), directions 0..num_spokes radiate outward to ring 0 spoke `d`!
    let num_dirs = if has_hub { num_spokes } else { 4 };
    let mut g = BoardGraph::empty(num_dirs);
    // Opposite for ring directions 0..4: 0<->2, 1<->3; for hub directions 0..num_spokes: (d + S/2) % S
    g.opp_dir = [2, 3, 0, 1, 0, 0, 0, 0];

    let hub_idx: Option<usize> = if has_hub { Some(0) } else { None };
    let offset = if has_hub { 1 } else { 0 };
    g.num_nodes = offset + num_rings * num_spokes;
    g.cell_radius = if num_rings == 3 && num_spokes == 8 { 0.095 } else { 0.125 };

    if let Some(h) = hub_idx {
        g.pos[h] = (0.0, 0.0);
        g.labels.push("H0".to_string());
        g.center_nodes.push(h as u8);
        g.sanctuaries.push(h as u8);
    } else {
        g.voids.push((0.0, 0.0));
    }

    let node_of = |ring: usize, spoke: usize| -> usize { offset + ring * num_spokes + spoke };

    for r in 0..num_rings {
        let rad = if has_hub {
            0.30 + (r as f32) * (0.58 / ((num_rings - 1).max(1) as f32))
        } else {
            0.36 + (r as f32) * (0.52 / ((num_rings - 1).max(1) as f32))
        };
        for s in 0..num_spokes {
            let idx = node_of(r, s);
            let angle = (s as f32) * std::f32::consts::TAU / (num_spokes as f32) - std::f32::consts::FRAC_PI_2;
            g.pos[idx] = (rad * angle.cos(), rad * angle.sin());
            g.labels.push(format!("R{}{}", r + 1, s + 1));
        }
    }

    for r in 0..num_rings {
        for s in 0..num_spokes {
            let u = node_of(r, s);
            let cw = node_of(r, (s + 1) % num_spokes);
            let ccw = node_of(r, (s + num_spokes - 1) % num_spokes);
            g.dir_step[u][0] = cw as u8;
            g.dir_cont[u][0] = 0;
            g.dir_step[u][2] = ccw as u8;
            g.dir_cont[u][2] = 2;

            // Outward
            if r + 1 < num_rings {
                let out = node_of(r + 1, s);
                g.dir_step[u][1] = out as u8;
                g.dir_cont[u][1] = 1;
            }
            // Inward
            if r > 0 {
                let inn = node_of(r - 1, s);
                g.dir_step[u][3] = inn as u8;
                g.dir_cont[u][3] = 3;
            } else if let Some(h) = hub_idx {
                g.dir_step[u][3] = h as u8;
                // Continuing straight through the hub exits to the opposite spoke!
                let opp_spoke = (s + num_spokes / 2) % num_spokes;
                g.dir_cont[u][3] = opp_spoke as u8;
            }
        }
    }

    if let Some(h) = hub_idx {
        for s in 0..num_spokes {
            let target = node_of(0, s);
            g.dir_step[h][s] = target as u8;
            // After exiting the hub onto ring 0 spoke s, continuing goes Outward (dir 1)!
            g.dir_cont[h][s] = 1;
        }
    } else {
        // Inner ring nodes are center nodes
        for s in 0..num_spokes {
            g.center_nodes.push(node_of(0, s) as u8);
        }
    }

    // Sanctuaries: hub (if any) + alternating middle/inner ring nodes
    let mid_r = num_rings / 2;
    for s in (0..num_spokes).step_by(2) {
        g.sanctuaries.push(node_of(mid_r, s) as u8);
    }

    // Connection zones:
    // P1 connects North-arc outer rim (spokes 0..1) to South-arc outer rim (spokes S/2..S/2+1)
    // P2 connects East-arc outer rim to West-arc outer rim (rotated by 90 deg!)
    let outer = num_rings - 1;
    let half_s = num_spokes / 2;
    let q_s = num_spokes / 4; // 1 for 6 spokes, 2 for 8 spokes
    for k in 0..2 {
        let a0 = node_of(outer, k % num_spokes);
        let b0 = node_of(outer, (half_s + k) % num_spokes);
        g.conn_zone_a[0] |= 1u64 << a0;
        g.conn_zone_b[0] |= 1u64 << b0;
        g.far_zone[0] |= 1u64 << b0;
        g.far_zone[1] |= 1u64 << a0;

        let a1 = node_of(outer, (q_s + 1 + k) % num_spokes);
        let b1 = node_of(outer, (half_s + q_s + 1 + k) % num_spokes);
        g.conn_zone_a[1] |= 1u64 << a1;
        g.conn_zone_b[1] |= 1u64 << b1;
    }

    // Home setups: symmetric opposite arcs across middle & outer rings
    let mid_ring = if num_rings >= 3 { 1 } else { 0 };
    for k in 0..(half_s.min(3)) {
        let s0 = k;
        let s1 = (k + half_s) % num_spokes;
        let r_use = if k == 0 { mid_ring } else { outer };
        g.home_nodes[0].push(node_of(r_use, s0) as u8);
        g.home_nodes[1].push(node_of(r_use, s1) as u8);
    }
    g.nexus_home[0] = node_of(mid_ring, 0) as u8;
    g.nexus_home[1] = node_of(mid_ring, half_s) as u8;

    g.finalize_derived();
    g
}

fn build_triangular_network(layers: u8, cross_chords: bool) -> BoardGraph {
    // Planar triangular geodesic diamond / lozenge web with explicit triangle faces!
    // Constructed on an equilateral triangular lattice with a symmetric lozenge + trimmed corners
    // so vertices clearly form crisp triangular facets (distinct from hex tile boards).
    let mut g = BoardGraph::empty(6);
    g.opp_dir = [3, 4, 5, 0, 1, 2, 0, 0];

    let rows: Vec<Vec<i32>> = if layers <= 2 {
        // 19-vertex rhombic star triangulation: rows of [2, 4, 5, 4, 2] + 2 apex peaks = 19
        vec![
            vec![0],
            vec![-1, 0, 1],
            vec![-2, -1, 0, 1, 2],
            vec![-2, -1, 0, 1], // adjusted below using axial coords
        ]
    } else {
        vec![]
    };
    let _ = rows;

    // Clean axial triangular lattice coordinates (u, v) where basis vectors are:
    // e1 = (1, 0), e2 = (0.5, sqrt(3)/2).
    // Shape: symmetric diamond-star (distinct elongated planar truss)
    let mut coords: Vec<(i32, i32)> = Vec::new();
    let max_r = if layers <= 2 { 2i32 } else { 3i32 };
    for v in -max_r..=max_r {
        for u in -max_r..=max_r {
            // Elongated diamond/lozenge filter: |u| <= max_r, |v| <= max_r, |u+v| <= max_r + 1
            // and trim extreme sharp tips if layers == 3 to stay <= 30 nodes
            let s = u + v;
            let keep = if max_r == 2 {
                // 19-node stretched triangular web (lozenge)
                s.abs() <= 2 || (u.abs() == 2 && v == 0) || (v.abs() == 2 && u == 0)
            } else {
                // 27-node geodesic triangular web
                s.abs() <= 3 && (u.abs() + v.abs() <= 4)
            };
            if keep {
                coords.push((u, v));
            }
        }
    }

    // Remove two symmetric inner nodes if cross_chords is false and max_r == 3? No, keep full triangulation
    // and let cross_chords add bridge chords across outer diamond facets!
    g.num_nodes = coords.len();
    let sqrt3 = 1.7320508f32;
    let mut max_coord = 0.001f32;
    let mut raw_pos: Vec<(f32, f32)> = Vec::with_capacity(coords.len());
    for &(u, v) in &coords {
        let x = (u as f32) + 0.5 * (v as f32);
        let y = (sqrt3 * 0.5) * (v as f32);
        max_coord = max_coord.max(x.abs()).max(y.abs());
        raw_pos.push((x, y));
    }
    let scale = 0.88 / max_coord;
    g.cell_radius = if g.num_nodes <= 21 { 0.115 } else { 0.092 };

    for (idx, &(rx, ry)) in raw_pos.iter().enumerate() {
        g.pos[idx] = (rx * scale, ry * scale);
        g.labels.push(format!("T{}", idx + 1));
    }

    // 6 triangular lattice axes: (+1,0), (0,+1), (-1,+1), (-1,0), (0,-1), (+1,-1)
    let dirs: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];
    for (idx, &(u, v)) in coords.iter().enumerate() {
        for (d, &(du, dv)) in dirs.iter().enumerate() {
            if let Some(nidx) = coords.iter().position(|&(nu, nv)| nu == u + du && nv == v + dv) {
                g.dir_step[idx][d] = nidx as u8;
            }
        }
    }

    // If cross_chords is enabled, add 4 symmetric outer perimeter chords linking corner tips
    // (purely via neighbor list after finalize, or as extra edges)
    g.finalize_derived();

    if cross_chords {
        // Connect symmetric distant perimeter tips to create fast tactical bypass arcs
        let chord_pairs = [
            ((-max_r, 0), (0, -max_r)),
            ((max_r, 0), (0, max_r)),
            ((-max_r, max_r), (0, max_r)),
            ((max_r, -max_r), (0, -max_r)),
        ];
        for &(a, b) in &chord_pairs {
            if let (Some(ia), Some(ib)) = (
                coords.iter().position(|&c| c == a),
                coords.iter().position(|&c| c == b),
            ) {
                g.add_neighbor(ia, ib as u8);
                g.add_neighbor(ib, ia as u8);
                let (lo, hi) = if ia < ib { (ia as u8, ib as u8) } else { (ib as u8, ia as u8) };
                if !g.edges.contains(&(lo, hi)) {
                    g.edges.push((lo, hi));
                }
            }
        }
    }

    // Connection zones: P1 West (u == -max_r) to East (u == +max_r); P2 South (v == -max_r) to North (v == +max_r)
    for (idx, &(u, v)) in coords.iter().enumerate() {
        let bit = 1u64 << idx;
        if u == -max_r {
            g.conn_zone_a[0] |= bit;
            g.far_zone[1] |= bit;
        }
        if u == max_r {
            g.conn_zone_b[0] |= bit;
            g.far_zone[0] |= bit;
        }
        if v == -max_r {
            g.conn_zone_a[1] |= bit;
        }
        if v == max_r {
            g.conn_zone_b[1] |= bit;
        }
    }

    // Sanctuaries: center + 4 symmetric star hubs
    let sanc_pts = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
    for &p in &sanc_pts {
        if let Some(i) = coords.iter().position(|&c| c == p) {
            g.sanctuaries.push(i as u8);
        }
    }
    if let Some(c) = coords.iter().position(|&p| p == (0, 0)) {
        g.center_nodes.push(c as u8);
    }

    // Home setups: symmetric opposite corners
    let p1_pts = [(-max_r, 0), (-max_r, 1), (-max_r + 1, -1), (-max_r + 1, 1)];
    for &p in &p1_pts {
        if let Some(i) = coords.iter().position(|&c| c == p) {
            g.home_nodes[0].push(i as u8);
        }
        if let Some(j) = coords.iter().position(|&c| c == (-p.0, -p.1)) {
            g.home_nodes[1].push(j as u8);
        }
    }
    g.nexus_home[0] = coords.iter().position(|&c| c == (-max_r, 0)).unwrap_or(0) as u8;
    g.nexus_home[1] = coords.iter().position(|&c| c == (max_r, 0)).unwrap_or(g.num_nodes - 1) as u8;

    g
}
