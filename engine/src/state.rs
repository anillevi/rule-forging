use crate::genome::*;
use crate::topology::{BoardGraph, MAX_NODES, NONE_NODE};

pub const MAX_MOVES: usize = 160;
pub const MAX_HISTORY: usize = 24;

// Cell encoding:
// 0 = empty
// bit 0: owner (0 = Color 0 / Amber, 1 = Color 1 / Teal)
// bits 1..2: stack height (1..=3)
// bit 4: is_nexus (16)
// bit 5: is_crowned (32)
#[inline]
pub const fn make_cell(owner: u8, height: u8, nexus: bool, crowned: bool) -> u8 {
    let h = if height < 1 { 1 } else if height > 3 { 3 } else { height };
    (owner & 1) | (h << 1) | if nexus { 16 } else { 0 } | if crowned { 32 } else { 0 }
}

#[inline]
pub const fn cell_empty(c: u8) -> bool {
    c == 0
}

#[inline]
pub const fn cell_owner(c: u8) -> u8 {
    c & 1
}

#[inline]
pub const fn cell_height(c: u8) -> u8 {
    (c >> 1) & 3
}

#[inline]
pub const fn cell_is_nexus(c: u8) -> bool {
    (c & 16) != 0
}

#[inline]
pub const fn cell_is_crowned(c: u8) -> bool {
    (c & 32) != 0
}

#[inline]
pub const fn cell_power(c: u8) -> u8 {
    if c == 0 {
        0
    } else {
        cell_height(c) + if cell_is_nexus(c) || cell_is_crowned(c) { 1 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MoveKind {
    Place = 0,
    StackPlace = 1,
    StepSlide = 2,
    StackMove = 3,
    Push = 4,
    Leap = 5,
    CaptureMove = 6,
    Swap = 7,
}

impl MoveKind {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Place,
            1 => Self::StackPlace,
            2 => Self::StepSlide,
            3 => Self::StackMove,
            4 => Self::Push,
            5 => Self::Leap,
            6 => Self::CaptureMove,
            _ => Self::Swap,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::StackPlace => "stack_place",
            Self::StepSlide => "move",
            Self::StackMove => "stack",
            Self::Push => "push",
            Self::Leap => "leap",
            Self::CaptureMove => "capture",
            Self::Swap => "swap",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Move {
    pub code: u32,
}

impl Move {
    #[inline]
    pub const fn new(from: u8, to: u8, kind: MoveKind, extra: u8) -> Self {
        let code = (from as u32)
            | ((to as u32) << 8)
            | ((kind as u32) << 16)
            | ((extra as u32) << 20);
        Self { code }
    }

    #[inline]
    pub const fn swap() -> Self {
        Self::new(NONE_NODE, NONE_NODE, MoveKind::Swap, 0)
    }

    #[inline]
    pub const fn from(self) -> u8 {
        (self.code & 0xFF) as u8
    }

    #[inline]
    pub const fn to(self) -> u8 {
        ((self.code >> 8) & 0xFF) as u8
    }

    #[inline]
    pub const fn kind(self) -> MoveKind {
        MoveKind::from_u8(((self.code >> 16) & 0xF) as u8)
    }

    #[inline]
    pub const fn extra(self) -> u8 {
        ((self.code >> 20) & 0xFF) as u8
    }
}

#[derive(Clone, Copy)]
pub struct MoveList {
    pub moves: [Move; MAX_MOVES],
    pub len: usize,
}

impl MoveList {
    #[inline]
    pub const fn new() -> Self {
        Self {
            moves: [Move { code: 0 }; MAX_MOVES],
            len: 0,
        }
    }

    #[inline]
    pub fn push(&mut self, m: Move) {
        if self.len < MAX_MOVES {
            self.moves[self.len] = m;
            self.len += 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[Move] {
        &self.moves[..self.len]
    }
}

#[derive(Clone, Debug)]
pub enum GameEvent {
    Swapped,
    Pushed { from: u8, to: u8, pitfall: bool },
    Pulled { from: u8, to: u8 },
    Captured { cell: u8, reason: &'static str },
    Cascade { origin: u8, kind: &'static str },
    Promoted { cell: u8 },
    Scored { color: u8, delta: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ongoing,
    WinSeat(u8),
    Draw,
}

struct CapSites {
    sites: [u8; 8],
    len: usize,
}

impl CapSites {
    #[inline]
    const fn new() -> Self {
        Self { sites: [NONE_NODE; 8], len: 0 }
    }

    #[inline]
    fn push(&mut self, node: u8, reason: &'static str, events: &mut Option<&mut Vec<GameEvent>>) {
        if self.len < 8 {
            self.sites[self.len] = node;
            self.len += 1;
        }
        if let Some(ev) = events.as_deref_mut() {
            ev.push(GameEvent::Captured { cell: node, reason });
        }
    }
}

/// Compact, stack-allocated Copy GameState for ultra-fast MCTS simulation.
#[derive(Clone, Copy, Debug)]
pub struct GameState {
    pub cells: [u8; MAX_NODES],
    pub reserves: [u8; 2],
    pub captures: [u8; 2],
    pub scores: [u16; 2],
    pub sanctum_hold: [u8; 2],
    /// Color to act (0 or 1).
    pub current_color: u8,
    /// If true (from Pie Rule swap), Seat 0 controls Color 1 and Seat 1 controls Color 0.
    pub swapped: bool,
    pub ply: u16,
    /// Winning color: 0, 1, 2 = Draw, 255 = Ongoing.
    pub winner_color: u8,
    /// Position hash history for anti-repetition (positional superko).
    pub history: [u64; MAX_HISTORY],
    pub hist_len: u8,
}

impl GameState {
    pub fn initial(genome: &GameGenome, graph: &BoardGraph) -> Self {
        let mut s = Self {
            cells: [0u8; MAX_NODES],
            reserves: [
                if genome.allow_placement { genome.reserve_pieces } else { 0 },
                if genome.allow_placement { genome.reserve_pieces } else { 0 },
            ],
            captures: [0, 0],
            scores: [0, 0],
            sanctum_hold: [0, 0],
            current_color: 0,
            swapped: false,
            ply: 0,
            winner_color: 255,
            history: [0u64; MAX_HISTORY],
            hist_len: 0,
        };

        match genome.setup {
            SetupMode::Empty => {}
            SetupMode::HomeRows => {
                for p in 0..2usize {
                    for &node in &graph.home_nodes[p] {
                        s.cells[node as usize] = make_cell(p as u8, 1, false, false);
                    }
                }
            }
            SetupMode::InterleavedRing => {
                // Place alternating symmetric pairs around perimeter / home nodes
                let mut perim: Vec<u8> = (0..graph.num_nodes as u8)
                    .filter(|&n| graph.centrality[n as usize] < 0.35)
                    .collect();
                perim.sort_by(|&a, &b| {
                    let ang_a = graph.pos[a as usize].1.atan2(graph.pos[a as usize].0);
                    let ang_b = graph.pos[b as usize].1.atan2(graph.pos[b as usize].0);
                    ang_a.partial_cmp(&ang_b).unwrap()
                });
                let total = perim.len();
                let count = (total / 2).min(4);
                let step = (total / (count * 2).max(1)).max(1);
                let mut placed = 0usize;
                let mut idx = 0usize;
                while placed < count && idx < total {
                    let n0 = perim[idx];
                    let n1 = graph.mirror[n0 as usize];
                    if n0 != n1 && s.cells[n0 as usize] == 0 && s.cells[n1 as usize] == 0 {
                        let color = (placed & 1) as u8;
                        s.cells[n0 as usize] = make_cell(color, 1, false, false);
                        s.cells[n1 as usize] = make_cell(1 - color, 1, false, false);
                        placed += 1;
                    }
                    idx += step;
                }
                if placed < 2 {
                    // Fallback to home rows
                    for p in 0..2usize {
                        for &node in &graph.home_nodes[p] {
                            s.cells[node as usize] = make_cell(p as u8, 1, false, false);
                        }
                    }
                }
            }
            SetupMode::NexusAndVanguard => {
                for p in 0..2usize {
                    let nh = graph.nexus_home[p];
                    s.cells[nh as usize] = make_cell(p as u8, 2, true, false);
                    for &node in &graph.home_nodes[p] {
                        if node != nh {
                            s.cells[node as usize] = make_cell(p as u8, 1, false, false);
                        }
                    }
                }
            }
        }

        let h = s.board_hash(graph.num_nodes);
        s.history[0] = h;
        s.hist_len = 1;
        s
    }

    #[inline]
    pub fn active_seat(&self) -> u8 {
        self.current_color ^ (self.swapped as u8)
    }

    #[inline]
    pub fn color_of_seat(&self, seat: u8) -> u8 {
        seat ^ (self.swapped as u8)
    }

    #[inline]
    pub fn seat_of_color(&self, color: u8) -> u8 {
        color ^ (self.swapped as u8)
    }

    #[inline]
    pub fn outcome(&self) -> Outcome {
        match self.winner_color {
            0 => Outcome::WinSeat(self.seat_of_color(0)),
            1 => Outcome::WinSeat(self.seat_of_color(1)),
            2 => Outcome::Draw,
            _ => Outcome::Ongoing,
        }
    }

    #[inline]
    pub fn is_terminal(&self) -> bool {
        self.winner_color != 255
    }

    /// Fast deterministic Zobrist-style FNV/splitmix hash over board & side-to-move.
    #[inline]
    pub fn board_hash(&self, num_nodes: usize) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325 ^ ((self.current_color as u64) << 56);
        for i in 0..num_nodes {
            let c = self.cells[i];
            if c != 0 {
                let mix = ((i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                    ^ ((c as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
                h = (h ^ mix).wrapping_mul(0x1000_0000_01B3);
            }
        }
        h ^= ((self.reserves[0] as u64) << 8) | (self.reserves[1] as u64);
        h
    }

    #[inline]
    fn seen_hash(&self, h: u64) -> bool {
        let n = (self.hist_len as usize).min(MAX_HISTORY);
        for i in 0..n {
            if self.history[i] == h {
                return true;
            }
        }
        false
    }

    pub fn count_pieces(&self, color: u8, num_nodes: usize) -> (u8, u8) {
        let mut count = 0u8;
        let mut total_h = 0u8;
        for i in 0..num_nodes {
            let c = self.cells[i];
            if !cell_empty(c) && cell_owner(c) == color {
                count += 1;
                total_h += cell_height(c);
            }
        }
        (count, total_h)
    }

    /// Generate all raw pseudo-legal moves (before positional superko filtering).
    /// Zero state cloning — used directly in fast MCTS rollouts.
    pub fn raw_legal_moves(&self, genome: &GameGenome, graph: &BoardGraph) -> MoveList {
        let mut raw = MoveList::new();
        if self.is_terminal() {
            return raw;
        }
        let me = self.current_color;
        let opp = 1 - me;
        let n = graph.num_nodes;

        // 1. Pie Rule Swap option on ply == 1
        if genome.pie_rule && self.ply == 1 {
            raw.push(Move::swap());
        }

        // Count own pieces on board
        let mut my_on_board = 0u8;
        for i in 0..n {
            if !cell_empty(self.cells[i]) && cell_owner(self.cells[i]) == me {
                my_on_board += 1;
            }
        }

        // 2. Placement moves
        if genome.allow_placement && self.reserves[me as usize] > 0 {
            let mut placed_any = false;
            for i in 0..n {
                let c = self.cells[i];
                if cell_empty(c) {
                    let allowed = match genome.placement_rule {
                        PlacementRule::AnyEmpty => true,
                        PlacementRule::AdjacentToFriendly => {
                            if my_on_board == 0 {
                                true
                            } else {
                                self.has_adj_owner(i, me, graph)
                            }
                        }
                        PlacementRule::NonAdjacentToEnemy => !self.has_adj_owner(i, opp, graph),
                        PlacementRule::NearOwnOrHome => {
                            if my_on_board == 0 {
                                true
                            } else {
                                self.has_adj_owner(i, me, graph)
                                    || graph.home_nodes[me as usize].contains(&(i as u8))
                                    || graph.is_sanctuary(i as u8)
                            }
                        }
                    };
                    if allowed {
                        raw.push(Move::new(NONE_NODE, i as u8, MoveKind::Place, 0));
                        placed_any = true;
                    }
                } else if cell_owner(c) == me {
                    if let StackRule::StackUpTo { max_height } = genome.stacking {
                        if cell_height(c) < max_height && !cell_is_nexus(c) {
                            raw.push(Move::new(NONE_NODE, i as u8, MoveKind::StackPlace, 0));
                            placed_any = true;
                        }
                    }
                }
            }
            // Fallback if placement_rule locked out all empty cells while reserves remain and no movement exists
            if !placed_any && genome.move_type == MoveType::None {
                for i in 0..n {
                    if cell_empty(self.cells[i]) {
                        raw.push(Move::new(NONE_NODE, i as u8, MoveKind::Place, 0));
                    }
                }
            }
        }

        // 3. Movement, Stacking, Push/Pull, Leap, and Capture moves
        if genome.move_type != MoveType::None {
            let max_slide_base: u8 = match genome.move_type {
                MoveType::None => 0,
                MoveType::StepOne => 1,
                MoveType::SlideRay { max_dist } => max_dist,
                MoveType::LeapOverOne => 1,
                MoveType::SlideOrLeap { max_dist } => max_dist,
            };
            let allow_leap = matches!(
                genome.move_type,
                MoveType::LeapOverOne | MoveType::SlideOrLeap { .. }
            );
            let can_push = matches!(
                genome.displacement,
                DisplacementRule::PushOne { .. } | DisplacementRule::PushChain { .. }
            );
            let can_replace = genome.capture == CaptureRule::DisplacementReplace;

            for src in 0..n {
                let sc = self.cells[src];
                if cell_empty(sc) || cell_owner(sc) != me {
                    continue;
                }
                let my_h = cell_height(sc);
                let my_pow = cell_power(sc);
                let my_nexus = cell_is_nexus(sc);
                let crowned_bonus: u8 = if cell_is_crowned(sc) { 1 } else { 0 };
                let max_slide = max_slide_base + crowned_bonus;

                for d in 0..graph.num_dirs {
                    let first = graph.dir_step[src][d];
                    if first == NONE_NODE {
                        continue;
                    }
                    let fc = self.cells[first as usize];

                    // Case A: First cell along ray is EMPTY -> slide 1..=max_slide
                    if cell_empty(fc) {
                        raw.push(Move::new(src as u8, first, MoveKind::StepSlide, d as u8));
                        if max_slide > 1 {
                            let mut cur = first;
                            let mut cur_d = graph.dir_cont[src][d] as usize;
                            for _step in 2..=max_slide {
                                let nxt = graph.dir_step[cur as usize][cur_d];
                                if nxt == NONE_NODE || nxt == src as u8 {
                                    break;
                                }
                                let nc = self.cells[nxt as usize];
                                if cell_empty(nc) {
                                    raw.push(Move::new(src as u8, nxt, MoveKind::StepSlide, d as u8));
                                    let next_d = graph.dir_cont[cur as usize][cur_d] as usize;
                                    cur = nxt;
                                    cur_d = next_d;
                                } else {
                                    // Can a sliding piece capture/push on impact?
                                    if cell_owner(nc) == opp && can_replace && self.can_displace_capture(sc, nc, nxt, me, graph) {
                                        raw.push(Move::new(src as u8, nxt, MoveKind::CaptureMove, cur_d as u8));
                                    } else if cell_owner(nc) == opp && can_push {
                                        if self.can_push_chain(cur, nxt, cur_d, my_pow, genome, graph) {
                                            raw.push(Move::new(src as u8, nxt, MoveKind::Push, cur_d as u8));
                                        }
                                    }
                                    break;
                                }
                            }
                        }
                    } else if cell_owner(fc) == me {
                        // Case B: Adjacent friendly piece -> StackMove or Leap over friendly
                        if let StackRule::StackUpTo { max_height } = genome.stacking {
                            if !my_nexus && !cell_is_nexus(fc) && my_h + cell_height(fc) <= max_height {
                                raw.push(Move::new(src as u8, first, MoveKind::StackMove, d as u8));
                            }
                        }
                        if allow_leap {
                            let cont_d = graph.dir_cont[src][d] as usize;
                            let land = graph.dir_step[first as usize][cont_d];
                            if land != NONE_NODE && land != src as u8 && cell_empty(self.cells[land as usize]) {
                                raw.push(Move::new(src as u8, land, MoveKind::Leap, first));
                            }
                        }
                    } else {
                        // Case C: Adjacent ENEMY piece -> Push, Leap (with optional LeapCapture), or DisplacementReplace
                        if can_push && self.can_push_chain(src as u8, first, d, my_pow, genome, graph) {
                            raw.push(Move::new(src as u8, first, MoveKind::Push, d as u8));
                        }
                        if can_replace && self.can_displace_capture(sc, fc, first, me, graph) {
                            raw.push(Move::new(src as u8, first, MoveKind::CaptureMove, d as u8));
                        }
                        if allow_leap {
                            let cont_d = graph.dir_cont[src][d] as usize;
                            let land = graph.dir_step[first as usize][cont_d];
                            if land != NONE_NODE && land != src as u8 && cell_empty(self.cells[land as usize]) {
                                raw.push(Move::new(src as u8, land, MoveKind::Leap, first));
                            }
                        }
                    }
                }
            }
        }

        raw
    }

    /// Generate all legal moves (respecting anti-repetition positional superko).
    pub fn legal_moves(&self, genome: &GameGenome, graph: &BoardGraph) -> MoveList {
        let raw = self.raw_legal_moves(genome, graph);
        if !genome.anti_repetition || raw.len == 0 || self.hist_len < 2 {
            return raw;
        }
        let n = graph.num_nodes;
        let mut filtered = MoveList::new();
        for i in 0..raw.len {
            let m = raw.moves[i];
            match m.kind() {
                // Moves that strictly change reserve, piece count, or stack height cannot repeat a prior state
                MoveKind::Swap
                | MoveKind::Place
                | MoveKind::StackPlace
                | MoveKind::StackMove
                | MoveKind::CaptureMove => {
                    filtered.push(m);
                }
                _ => {
                    let mut probe = *self;
                    probe.apply_move_unchecked(m, genome, graph, None);
                    let h = probe.board_hash(n);
                    if !self.seen_hash(h) {
                        filtered.push(m);
                    }
                }
            }
        }
        filtered
    }

    /// Fast early-exit check for whether the active player has at least one legal move.
    pub fn has_any_legal_move(&self, genome: &GameGenome, graph: &BoardGraph) -> bool {
        let raw = self.raw_legal_moves(genome, graph);
        if raw.len == 0 {
            return false;
        }
        if !genome.anti_repetition || self.hist_len < 2 {
            return true;
        }
        let n = graph.num_nodes;
        for i in 0..raw.len {
            let m = raw.moves[i];
            match m.kind() {
                MoveKind::Swap
                | MoveKind::Place
                | MoveKind::StackPlace
                | MoveKind::StackMove
                | MoveKind::CaptureMove => return true,
                _ => {
                    let mut probe = *self;
                    probe.apply_move_unchecked(m, genome, graph, None);
                    if !self.seen_hash(probe.board_hash(n)) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[inline]
    fn has_adj_owner(&self, node: usize, owner: u8, graph: &BoardGraph) -> bool {
        let deg = graph.deg[node] as usize;
        for i in 0..deg {
            let nb = graph.neighbors[node][i] as usize;
            let c = self.cells[nb];
            if !cell_empty(c) && cell_owner(c) == owner {
                return true;
            }
        }
        false
    }

    #[inline]
    fn count_adj_owner(&self, node: usize, owner: u8, graph: &BoardGraph) -> u8 {
        let deg = graph.deg[node] as usize;
        let mut cnt = 0u8;
        for i in 0..deg {
            let nb = graph.neighbors[node][i] as usize;
            let c = self.cells[nb];
            if !cell_empty(c) && cell_owner(c) == owner {
                cnt += 1;
            }
        }
        cnt
    }

    #[inline]
    fn can_displace_capture(&self, attacker: u8, defender: u8, def_node: u8, me: u8, graph: &BoardGraph) -> bool {
        let ap = cell_power(attacker);
        let dp = cell_power(defender);
        if cell_is_nexus(defender) {
            ap >= dp || self.count_adj_owner(def_node as usize, me, graph) >= 2
        } else {
            ap >= dp
        }
    }

    fn can_push_chain(
        &self,
        from_node: u8,
        first_enemy: u8,
        dir: usize,
        attacker_power: u8,
        genome: &GameGenome,
        graph: &BoardGraph,
    ) -> bool {
        let (max_push, pitfall_ko) = match genome.displacement {
            DisplacementRule::PushOne { pitfall_ko } => (1u8, pitfall_ko),
            DisplacementRule::PushChain { max_push, pitfall_ko } => (max_push, pitfall_ko),
            _ => return false,
        };
        let me = self.current_color;
        let ec = self.cells[first_enemy as usize];
        if cell_empty(ec) || cell_owner(ec) == me {
            return false;
        }
        let mut effective_power = attacker_power;
        if matches!(genome.displacement, DisplacementRule::PushChain { .. }) && dir < 4 {
            let opp_d = graph.opp_dir[dir] as usize;
            let behind = graph.dir_step[from_node as usize][opp_d];
            if behind != NONE_NODE {
                let bc = self.cells[behind as usize];
                if !cell_empty(bc) && cell_owner(bc) == me {
                    effective_power += 1;
                }
            }
        }
        if effective_power < cell_power(ec) {
            return false;
        }

        let mut cur = first_enemy;
        let mut cur_d = graph.dir_cont[from_node as usize][dir] as usize;
        let mut pushed_count = 1u8;
        loop {
            let nxt = graph.dir_step[cur as usize][cur_d];
            if nxt == NONE_NODE {
                return pitfall_ko;
            }
            if nxt == from_node {
                return false;
            }
            let nc = self.cells[nxt as usize];
            if cell_empty(nc) {
                return true;
            }
            if pushed_count >= max_push {
                return false;
            }
            if cell_owner(nc) == me || effective_power <= cell_power(nc) {
                return false;
            }
            pushed_count += 1;
            let nd = graph.dir_cont[cur as usize][cur_d] as usize;
            cur = nxt;
            cur_d = nd;
        }
    }

    #[inline]
    pub fn resolve_no_moves(&mut self, genome: &GameGenome) {
        let prev_color = 1 - self.current_color;
        match genome.win_condition {
            WinCondition::MobilityExhaustion { misere_stalemate_wins: true } => {
                self.winner_color = self.current_color;
            }
            _ => {
                self.winner_color = prev_color;
            }
        }
    }

    /// Ultra-fast rollout move application (skips history hashing and redundant next-turn mobility scan).
    #[inline]
    pub fn apply_move_rollout(&mut self, m: Move, genome: &GameGenome, graph: &BoardGraph) {
        self.apply_move_unchecked(m, genome, graph, None);
        if self.winner_color == 255 {
            self.check_win_conditions(genome, graph);
        }
        if self.winner_color == 255 && self.ply >= genome.max_plies {
            self.winner_color = 2;
        }
    }

    /// Apply a legal move and advance turn, updating captures, cascades, scores, history, and winner.
    pub fn apply_move(
        &mut self,
        m: Move,
        genome: &GameGenome,
        graph: &BoardGraph,
        events: Option<&mut Vec<GameEvent>>,
    ) {
        self.apply_move_unchecked(m, genome, graph, events);
        // Record history in ring buffer
        let h = self.board_hash(graph.num_nodes);
        self.history[(self.hist_len as usize) % MAX_HISTORY] = h;
        if self.hist_len < 255 {
            self.hist_len += 1;
        }
        if self.winner_color == 255 {
            self.check_win_conditions(genome, graph);
        }
        if self.winner_color == 255 {
            if self.ply >= genome.max_plies {
                self.winner_color = 2;
            } else if !self.has_any_legal_move(genome, graph) {
                self.resolve_no_moves(genome);
            }
        }
    }

    fn apply_move_unchecked(
        &mut self,
        m: Move,
        genome: &GameGenome,
        graph: &BoardGraph,
        mut events: Option<&mut Vec<GameEvent>>,
    ) {
        let me = self.current_color;
        let opp = 1 - me;

        if m.kind() == MoveKind::Swap {
            self.swapped = !self.swapped;
            self.ply += 1;
            if let Some(ev) = events.as_deref_mut() {
                ev.push(GameEvent::Swapped);
            }
            return;
        }

        let from = m.from();
        let to = m.to();
        let extra = m.extra();
        let mut caps = CapSites::new();

        match m.kind() {
            MoveKind::Place => {
                self.cells[to as usize] = make_cell(me, 1, false, false);
                self.reserves[me as usize] = self.reserves[me as usize].saturating_sub(1);
            }
            MoveKind::StackPlace => {
                let c = self.cells[to as usize];
                let nh = (cell_height(c) + 1).min(3);
                self.cells[to as usize] = make_cell(me, nh, cell_is_nexus(c), cell_is_crowned(c));
                self.reserves[me as usize] = self.reserves[me as usize].saturating_sub(1);
            }
            MoveKind::StepSlide => {
                let piece = self.cells[from as usize];
                self.cells[from as usize] = 0;
                self.cells[to as usize] = piece;

                // PullOnStep displacement: check opposite direction from `from`
                if genome.displacement == DisplacementRule::PullOnStep && (extra as usize) < graph.num_dirs {
                    let opp_d = graph.opp_dir[extra as usize] as usize;
                    let behind = graph.dir_step[from as usize][opp_d];
                    if behind != NONE_NODE {
                        let bc = self.cells[behind as usize];
                        if !cell_empty(bc) && cell_owner(bc) == opp && cell_power(bc) <= cell_power(piece) {
                            self.cells[behind as usize] = 0;
                            self.cells[from as usize] = bc;
                            if let Some(ev) = events.as_deref_mut() {
                                ev.push(GameEvent::Pulled { from: behind, to: from });
                            }
                        }
                    }
                }
            }
            MoveKind::StackMove => {
                let src_c = self.cells[from as usize];
                let dst_c = self.cells[to as usize];
                let nh = (cell_height(src_c) + cell_height(dst_c)).min(3);
                let crowned = cell_is_crowned(src_c) || cell_is_crowned(dst_c);
                self.cells[from as usize] = 0;
                self.cells[to as usize] = make_cell(me, nh, false, crowned);
            }
            MoveKind::Push => {
                let mut chain_nodes = [NONE_NODE; 4];
                let mut chain_cells = [0u8; 4];
                let mut chain_len = 0usize;
                let mut cur = to;
                let mut cur_d = graph.dir_cont[from as usize][extra as usize] as usize;
                if graph.dir_step[from as usize][extra as usize] != to {
                    cur_d = extra as usize;
                }
                while cur != NONE_NODE && chain_len < 4 {
                    let cc = self.cells[cur as usize];
                    if cell_empty(cc) {
                        break;
                    }
                    chain_nodes[chain_len] = cur;
                    chain_cells[chain_len] = cc;
                    chain_len += 1;
                    let nxt = graph.dir_step[cur as usize][cur_d];
                    let nd = graph.dir_cont[cur as usize][cur_d] as usize;
                    cur = nxt;
                    cur_d = nd;
                }
                if cur == NONE_NODE {
                    let ko_node = chain_nodes[chain_len - 1];
                    let ko_cell = chain_cells[chain_len - 1];
                    if cell_is_nexus(ko_cell) && cell_height(ko_cell) >= 2 {
                        // Armored Nexus resists being shoved off-board: shield cracks (h=2->1) and push rebounds!
                        self.cells[ko_node as usize] = make_cell(cell_owner(ko_cell), 1, true, cell_is_crowned(ko_cell));
                        self.scores[me as usize] += 2;
                        caps.push(ko_node, "nexus_shield", &mut events);
                    } else {
                        self.captures[me as usize] += 1;
                        self.scores[me as usize] += 2;
                        if cell_is_nexus(ko_cell) {
                            self.winner_color = me;
                        }
                        if let Some(ev) = events.as_deref_mut() {
                            ev.push(GameEvent::Pushed { from: ko_node, to: NONE_NODE, pitfall: true });
                        }
                        caps.push(ko_node, "pitfall", &mut events);
                        for k in (0..(chain_len - 1)).rev() {
                            self.cells[chain_nodes[k + 1] as usize] = chain_cells[k];
                            if let Some(ev) = events.as_deref_mut() {
                                ev.push(GameEvent::Pushed {
                                    from: chain_nodes[k],
                                    to: chain_nodes[k + 1],
                                    pitfall: false,
                                });
                            }
                        }
                        let piece = self.cells[from as usize];
                        self.cells[from as usize] = 0;
                        self.cells[to as usize] = piece;
                    }
                } else {
                    self.cells[cur as usize] = chain_cells[chain_len - 1];
                    if let Some(ev) = events.as_deref_mut() {
                        ev.push(GameEvent::Pushed {
                            from: chain_nodes[chain_len - 1],
                            to: cur,
                            pitfall: false,
                        });
                    }
                    for k in (0..(chain_len - 1)).rev() {
                        self.cells[chain_nodes[k + 1] as usize] = chain_cells[k];
                        if let Some(ev) = events.as_deref_mut() {
                            ev.push(GameEvent::Pushed {
                                from: chain_nodes[k],
                                to: chain_nodes[k + 1],
                                pitfall: false,
                            });
                        }
                    }
                    let piece = self.cells[from as usize];
                    self.cells[from as usize] = 0;
                    self.cells[to as usize] = piece;
                }
            }
            MoveKind::Leap => {
                let piece = self.cells[from as usize];
                self.cells[from as usize] = 0;
                self.cells[to as usize] = piece;

                let jumped = extra;
                if genome.capture == CaptureRule::LeapCapture && jumped != NONE_NODE {
                    let jc = self.cells[jumped as usize];
                    if !cell_empty(jc) && cell_owner(jc) == opp {
                        self.damage_or_capture(jumped, me, "leap", &mut caps, &mut events);
                    }
                }
            }
            MoveKind::CaptureMove => {
                let piece = self.cells[from as usize];
                let victim = self.cells[to as usize];
                if !cell_empty(victim) && cell_owner(victim) == opp && cell_is_nexus(victim) && cell_height(victim) >= 2 {
                    self.cells[to as usize] = make_cell(cell_owner(victim), 1, true, cell_is_crowned(victim));
                    self.scores[me as usize] += 2;
                    caps.push(to, "nexus_shield", &mut events);
                } else {
                    self.cells[from as usize] = 0;
                    self.cells[to as usize] = piece;
                    if !cell_empty(victim) && cell_owner(victim) == opp {
                        self.captures[me as usize] += 1;
                        self.scores[me as usize] += 2;
                        if cell_is_nexus(victim) {
                            self.winner_color = me;
                        }
                        caps.push(to, "replace", &mut events);
                    }
                }
            }
            MoveKind::Swap => unreachable!(),
        }

        // Promotion at Far Zone
        if genome.stacking == StackRule::PromoteAtFarZone && to != NONE_NODE {
            let c = self.cells[to as usize];
            if !cell_empty(c)
                && cell_owner(c) == me
                && !cell_is_crowned(c)
                && !cell_is_nexus(c)
                && ((graph.far_zone[me as usize] >> to) & 1) != 0
            {
                self.cells[to as usize] = make_cell(me, cell_height(c).max(2), false, true);
                if let Some(ev) = events.as_deref_mut() {
                    ev.push(GameEvent::Promoted { cell: to });
                }
            }
        }

        // Post-move Capture Rules (CustodialSandwich / SurroundThreshold)
        match genome.capture {
            CaptureRule::CustodialSandwich => {
                if to != NONE_NODE && !cell_empty(self.cells[to as usize]) && cell_owner(self.cells[to as usize]) == me {
                    for d in 0..graph.num_dirs {
                        let mid = graph.dir_step[to as usize][d];
                        if mid == NONE_NODE {
                            continue;
                        }
                        let mc = self.cells[mid as usize];
                        if !cell_empty(mc) && cell_owner(mc) == opp {
                            let cd = graph.dir_cont[to as usize][d] as usize;
                            let far = graph.dir_step[mid as usize][cd];
                            if far != NONE_NODE && far != to {
                                let fc = self.cells[far as usize];
                                if !cell_empty(fc) && cell_owner(fc) == me {
                                    self.damage_or_capture(mid, me, "custodial", &mut caps, &mut events);
                                }
                            }
                        }
                    }
                }
            }
            CaptureRule::SurroundThreshold { needed_neighbors } => {
                for u in 0..graph.num_nodes {
                    let c = self.cells[u];
                    if !cell_empty(c) && cell_owner(c) == opp {
                        let deg = graph.deg[u];
                        let need = if needed_neighbors == 0 {
                            deg
                        } else {
                            needed_neighbors.min(deg)
                        };
                        let adj_me = self.count_adj_owner(u, me, graph);
                        if adj_me >= need {
                            self.damage_or_capture(u as u8, me, "surround", &mut caps, &mut events);
                        }
                    }
                }
            }
            _ => {}
        }

        // Post-move Chain Reactions!
        match genome.chain_reaction {
            ChainReaction::None => {}
            ChainReaction::OverloadCascade { threshold } => {
                let mut wave = 0;
                let mut check_node = to;
                while wave < 3 && check_node != NONE_NODE {
                    let c = self.cells[check_node as usize];
                    if cell_empty(c) || cell_owner(c) != me {
                        break;
                    }
                    let triggered = cell_height(c) >= threshold
                        || (graph.is_sanctuary(check_node)
                            && self.count_adj_owner(check_node as usize, me, graph) >= threshold);
                    if !triggered {
                        break;
                    }
                    if cell_height(c) >= threshold {
                        self.cells[check_node as usize] = make_cell(me, 1, cell_is_nexus(c), cell_is_crowned(c));
                    }
                    if let Some(ev) = events.as_deref_mut() {
                        ev.push(GameEvent::Cascade { origin: check_node, kind: "overload" });
                    }
                    let mut next_origin = NONE_NODE;
                    for d in 0..graph.num_dirs {
                        let nb = graph.dir_step[check_node as usize][d];
                        if nb == NONE_NODE {
                            continue;
                        }
                        let nc = self.cells[nb as usize];
                        if !cell_empty(nc) && cell_owner(nc) == opp {
                            let cd = graph.dir_cont[check_node as usize][d] as usize;
                            let beyond = graph.dir_step[nb as usize][cd];
                            if beyond == NONE_NODE {
                                if cell_is_nexus(nc) && cell_height(nc) >= 2 {
                                    self.cells[nb as usize] = make_cell(opp, 1, true, cell_is_crowned(nc));
                                    caps.push(nb, "nexus_shield", &mut events);
                                } else {
                                    self.cells[nb as usize] = 0;
                                    self.captures[me as usize] += 1;
                                    self.scores[me as usize] += 2;
                                    if cell_is_nexus(nc) {
                                        self.winner_color = me;
                                    }
                                    caps.push(nb, "overload_ko", &mut events);
                                }
                            } else if cell_empty(self.cells[beyond as usize]) {
                                self.cells[beyond as usize] = nc;
                                self.cells[nb as usize] = 0;
                                if let Some(ev) = events.as_deref_mut() {
                                    ev.push(GameEvent::Pushed { from: nb, to: beyond, pitfall: false });
                                }
                            } else if cell_height(nc) == 1 && !cell_is_nexus(nc) {
                                self.cells[nb as usize] = make_cell(me, 1, false, false);
                                next_origin = nb;
                            }
                        }
                    }
                    check_node = next_origin;
                    wave += 1;
                }
            }
            ChainReaction::CaptureShockwave => {
                let initial_caps = caps.len;
                let snap = caps.sites;
                for ci in 0..initial_caps {
                    let origin = snap[ci];
                    if origin == NONE_NODE {
                        continue;
                    }
                    let mut shocked = false;
                    for d in 0..graph.num_dirs {
                        let nb = graph.dir_step[origin as usize][d];
                        if nb == NONE_NODE {
                            continue;
                        }
                        let nc = self.cells[nb as usize];
                        if !cell_empty(nc) && cell_owner(nc) == opp {
                            let cd = graph.dir_cont[origin as usize][d] as usize;
                            let beyond = graph.dir_step[nb as usize][cd];
                            if beyond == NONE_NODE {
                                if cell_is_nexus(nc) && cell_height(nc) >= 2 {
                                    self.cells[nb as usize] = make_cell(opp, 1, true, cell_is_crowned(nc));
                                    shocked = true;
                                    caps.push(nb, "nexus_shield", &mut events);
                                } else {
                                    self.cells[nb as usize] = 0;
                                    self.captures[me as usize] += 1;
                                    self.scores[me as usize] += 2;
                                    if cell_is_nexus(nc) {
                                        self.winner_color = me;
                                    }
                                    shocked = true;
                                    caps.push(nb, "shockwave_ko", &mut events);
                                }
                            } else if cell_empty(self.cells[beyond as usize]) {
                                self.cells[beyond as usize] = nc;
                                self.cells[nb as usize] = 0;
                                shocked = true;
                                if let Some(ev) = events.as_deref_mut() {
                                    ev.push(GameEvent::Pushed { from: nb, to: beyond, pitfall: false });
                                }
                            }
                        }
                    }
                    if shocked {
                        if let Some(ev) = events.as_deref_mut() {
                            ev.push(GameEvent::Cascade { origin, kind: "shockwave" });
                        }
                    }
                }
            }
            ChainReaction::ConversionRipple => {
                if caps.len > 0 {
                    let origin = caps.sites[0];
                    if origin != NONE_NODE {
                        let deg = graph.deg[origin as usize] as usize;
                        for i in 0..deg {
                            let nb = graph.neighbors[origin as usize][i];
                            let nc = self.cells[nb as usize];
                            if !cell_empty(nc)
                                && cell_owner(nc) == opp
                                && !cell_is_nexus(nc)
                                && self.count_adj_owner(nb as usize, me, graph) >= 1
                            {
                                self.cells[nb as usize] = make_cell(me, 1, false, false);
                                if let Some(ev) = events.as_deref_mut() {
                                    ev.push(GameEvent::Cascade { origin: nb, kind: "ripple_flip" });
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Territory / Influence Scoring at end of turn (skip ply 0 opening setup before P2 acts/swaps)
        if self.ply > 0 {
            match genome.territory {
                TerritoryRule::None => {}
                TerritoryRule::SanctuaryControl { pts_per_turn } => {
                    let mut gained = 0u16;
                    for &s in &graph.sanctuaries {
                        let sc = self.cells[s as usize];
                        if !cell_empty(sc) && cell_owner(sc) == me {
                            gained += pts_per_turn as u16;
                        } else if cell_empty(sc) {
                            let a_me = self.count_adj_owner(s as usize, me, graph);
                            let a_op = self.count_adj_owner(s as usize, opp, graph);
                            if a_me >= 2 && a_me > a_op {
                                gained += 1;
                            }
                        }
                    }
                    if gained > 0 {
                        self.scores[me as usize] += gained;
                        if let Some(ev) = events.as_deref_mut() {
                            ev.push(GameEvent::Scored { color: me, delta: gained });
                        }
                    }
                }
                TerritoryRule::InfluenceRadiation => {
                    let mut gained = 0u16;
                    for u in 0..graph.num_nodes {
                        if cell_empty(self.cells[u]) {
                            let a_me = self.count_adj_owner(u, me, graph);
                            let a_op = self.count_adj_owner(u, opp, graph);
                            if a_me >= 2 && a_me > a_op {
                                gained += 1;
                                if gained >= 3 {
                                    break;
                                }
                            }
                        }
                    }
                    if gained > 0 {
                        self.scores[me as usize] += gained;
                        if let Some(ev) = events.as_deref_mut() {
                            ev.push(GameEvent::Scored { color: me, delta: gained });
                        }
                    }
                }
            }
        }

        // Sanctum hold check for NexusCapture (holding center node with Nexus for 3 consecutive turns wins!)
        if genome.win_condition == WinCondition::NexusCapture {
            let mut my_nexus_in_center = false;
            for &cn in &graph.center_nodes {
                let c = self.cells[cn as usize];
                if !cell_empty(c) && cell_owner(c) == me && cell_is_nexus(c) {
                    my_nexus_in_center = true;
                }
            }
            if my_nexus_in_center {
                self.sanctum_hold[me as usize] += 1;
            } else {
                self.sanctum_hold[me as usize] = 0;
            }
        }

        self.current_color = opp;
        self.ply += 1;
    }

    fn damage_or_capture(
        &mut self,
        node: u8,
        attacker: u8,
        reason: &'static str,
        caps: &mut CapSites,
        events: &mut Option<&mut Vec<GameEvent>>,
    ) {
        let c = self.cells[node as usize];
        if cell_empty(c) {
            return;
        }
        let h = cell_height(c);
        if cell_is_nexus(c) {
            if h >= 2 {
                // Armored Nexus sheds its shield (height 2 -> 1) instead of instant turn-6 snipe!
                self.cells[node as usize] = make_cell(cell_owner(c), h - 1, true, cell_is_crowned(c));
                self.scores[attacker as usize] += 2;
                caps.push(node, "nexus_shield", events);
            } else {
                self.cells[node as usize] = 0;
                self.captures[attacker as usize] += 1;
                self.scores[attacker as usize] += 3;
                self.winner_color = attacker;
                caps.push(node, reason, events);
            }
        } else if h >= 2 {
            self.cells[node as usize] = make_cell(cell_owner(c), h - 1, false, cell_is_crowned(c));
            self.scores[attacker as usize] += 1;
            caps.push(node, reason, events);
        } else {
            self.cells[node as usize] = 0;
            self.captures[attacker as usize] += 1;
            self.scores[attacker as usize] += 2;
            caps.push(node, reason, events);
        }
    }

    fn check_win_conditions(&mut self, genome: &GameGenome, graph: &BoardGraph) {
        let mover = 1 - self.current_color;
        let opp = self.current_color;

        // Check mover first, then opp (in case mover accidentally triggered opp's pattern/connection)
        for &p in &[mover, opp] {
            let won = match genome.win_condition {
                WinCondition::PathConnection => self.has_path_connection(p, graph),
                WinCondition::Encirclement { target_captures } => {
                    self.captures[p as usize] >= target_captures
                        || (self.reserves[(1 - p) as usize] == 0
                            && self.count_pieces(1 - p, graph.num_nodes).0 <= 1
                            && self.ply >= 6)
                }
                WinCondition::PatternFormation { pattern } => self.has_pattern(p, pattern, graph),
                WinCondition::NexusCapture => {
                    !self.has_nexus(1 - p, graph.num_nodes) || self.sanctum_hold[p as usize] >= 3
                }
                WinCondition::ResourceThreshold { target_score } => {
                    self.scores[p as usize] >= target_score
                }
                WinCondition::MobilityExhaustion { .. } => false,
            };
            if won {
                self.winner_color = p;
                return;
            }
            if genome.secondary_capture_win > 0 && self.captures[p as usize] >= genome.secondary_capture_win {
                self.winner_color = p;
                return;
            }
        }
    }

    pub fn has_nexus(&self, color: u8, num_nodes: usize) -> bool {
        for i in 0..num_nodes {
            let c = self.cells[i];
            if !cell_empty(c) && cell_owner(c) == color && cell_is_nexus(c) {
                return true;
            }
        }
        false
    }

    pub fn has_path_connection(&self, color: u8, graph: &BoardGraph) -> bool {
        let mut owned_mask: u64 = 0;
        for i in 0..graph.num_nodes {
            let c = self.cells[i];
            if !cell_empty(c) && cell_owner(c) == color {
                owned_mask |= 1u64 << i;
            }
        }
        let start = owned_mask & graph.conn_zone_a[color as usize];
        let goal = owned_mask & graph.conn_zone_b[color as usize];
        if start == 0 || goal == 0 {
            return false;
        }
        // Fast bitmask BFS
        let mut visited = start;
        let mut frontier = start;
        while frontier != 0 {
            let u = frontier.trailing_zeros() as usize;
            frontier &= frontier - 1;
            let deg = graph.deg[u] as usize;
            for i in 0..deg {
                let nb = graph.neighbors[u][i] as usize;
                let bit = 1u64 << nb;
                if (owned_mask & bit) != 0 && (visited & bit) == 0 {
                    if (goal & bit) != 0 {
                        return true;
                    }
                    visited |= bit;
                    frontier |= bit;
                }
            }
        }
        false
    }

    pub fn has_pattern(&self, color: u8, pattern: PatternKind, graph: &BoardGraph) -> bool {
        match pattern {
            PatternKind::TriangleTriad => {
                // Require 2 distinct triangles OR a triangle containing at least 1 sanctuary/height-2 piece
                // Wait: a single triangle on ply 5 is too fast! Let's require TWO triangles OR a Reinforced Triad
                // (a closed triangle whose 3 vertices sum to stack height >= 4, OR 2 triangles!).
                // Actually: on a 19+ node board with movement/capture, requiring 2 completed triangles (or 1 Triad touching a Sanctuary with >= 6 plies)
                // makes TriangleTriad deeply tactical and prevents turn-5 rush wins!
                let mut tri_count = 0u8;
                for &[a, b, c] in &graph.triangles {
                    let ca = self.cells[a as usize];
                    let cb = self.cells[b as usize];
                    let cc = self.cells[c as usize];
                    if !cell_empty(ca)
                        && !cell_empty(cb)
                        && !cell_empty(cc)
                        && cell_owner(ca) == color
                        && cell_owner(cb) == color
                        && cell_owner(cc) == color
                    {
                        tri_count += 1;
                        if tri_count >= 3 {
                            return true;
                        }
                    }
                }
                false
            }
            PatternKind::StarFork => {
                // Control a hub/node plus at least 3 neighbors that are mutually non-adjacent (or >= 4 neighbors!)
                for u in 0..graph.num_nodes {
                    let c = self.cells[u];
                    if cell_empty(c) || cell_owner(c) != color {
                        continue;
                    }
                    let deg = graph.deg[u] as usize;
                    let mut owned_nbs = [NONE_NODE; 10];
                    let mut oc = 0usize;
                    for i in 0..deg {
                        let nb = graph.neighbors[u][i];
                        let nc = self.cells[nb as usize];
                        if !cell_empty(nc) && cell_owner(nc) == color {
                            owned_nbs[oc] = nb;
                            oc += 1;
                        }
                    }
                    if oc >= 4 {
                        return true;
                    }
                    if oc == 3 {
                        // Check mutually non-adjacent (true Y-fork!)
                        if !graph.is_adjacent(owned_nbs[0], owned_nbs[1])
                            && !graph.is_adjacent(owned_nbs[1], owned_nbs[2])
                            && !graph.is_adjacent(owned_nbs[0], owned_nbs[2])
                        {
                            return true;
                        }
                    }
                }
                false
            }
            PatternKind::SanctuaryTriangle => {
                let mut cnt = 0u8;
                for &s in &graph.sanctuaries {
                    let c = self.cells[s as usize];
                    if !cell_empty(c) && cell_owner(c) == color {
                        cnt += 1;
                        if cnt >= 3 {
                            return true;
                        }
                    }
                }
                false
            }
        }
    }
}
