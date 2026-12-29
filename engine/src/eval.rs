use crate::genome::*;
use crate::rng::Rng;
use crate::state::*;
use crate::topology::{BoardGraph, NONE_NODE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotTier {
    Random,
    Heuristic,
    ShallowMcts,
    DeepMcts,
}

impl BotTier {
    pub fn name(self) -> &'static str {
        match self {
            Self::Random => "Random",
            Self::Heuristic => "Heuristic",
            Self::ShallowMcts => "ShallowMCTS",
            Self::DeepMcts => "DeepMCTS",
        }
    }

    pub fn default_sims(self) -> u32 {
        match self {
            Self::Random => 0,
            Self::Heuristic => 1,
            Self::ShallowMcts => 150,
            Self::DeepMcts => 1500,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MoveStat {
    pub mv: Move,
    pub visits: u32,
    pub win_rate: f64, // From active seat's perspective in [0, 1]
    pub score: f64,
}

#[derive(Clone, Debug)]
pub struct SearchResult {
    pub best_move: Move,
    /// Estimated probability that Seat 0 (P1) wins from this position, in [0.0, 1.0].
    pub seat0_win_prob: f64,
    pub total_sims: u32,
    pub move_stats: Vec<MoveStat>,
    pub pv: Vec<Move>,
}

/// Fast domain-general state evaluation from `seat`'s perspective, returning a value in [-1.0, 1.0].
pub fn evaluate_state(state: &GameState, genome: &GameGenome, graph: &BoardGraph, seat: u8) -> f64 {
    match state.outcome() {
        Outcome::WinSeat(w) => return if w == seat { 1.0 } else { -1.0 },
        Outcome::Draw => return 0.0,
        Outcome::Ongoing => {}
    }

    let my_color = state.color_of_seat(seat);
    let op_color = 1 - my_color;
    let n = graph.num_nodes;

    let mut score = 0.0f64;

    // 1. Material, stack power, centrality, and sanctuary presence
    let mut my_pieces = 0.0f64;
    let mut op_pieces = 0.0f64;
    let mut my_cent = 0.0f64;
    let mut op_cent = 0.0f64;
    let mut my_sanc = 0.0f64;
    let mut op_sanc = 0.0f64;
    let mut my_nexus_node: Option<usize> = None;
    let mut op_nexus_node: Option<usize> = None;

    for i in 0..n {
        let c = state.cells[i];
        if cell_empty(c) {
            continue;
        }
        let owner = cell_owner(c);
        let h = cell_height(c) as f64;
        let bonus = if cell_is_crowned(c) { 1.1 } else { 0.0 };
        let val = h + bonus;
        let cent = graph.centrality[i] as f64;
        let is_s = graph.is_sanctuary(i as u8);
        if owner == my_color {
            my_pieces += val;
            my_cent += cent;
            if is_s { my_sanc += 1.0; }
            if cell_is_nexus(c) { my_nexus_node = Some(i); }
        } else {
            op_pieces += val;
            op_cent += cent;
            if is_s { op_sanc += 1.0; }
            if cell_is_nexus(c) { op_nexus_node = Some(i); }
        }
    }

    let res_diff = (state.reserves[my_color as usize] as f64) - (state.reserves[op_color as usize] as f64);
    let cap_diff = (state.captures[my_color as usize] as f64) - (state.captures[op_color as usize] as f64);
    let pts_diff = (state.scores[my_color as usize] as f64) - (state.scores[op_color as usize] as f64);

    score += (my_pieces - op_pieces) * 0.24;
    score += res_diff * 0.06;
    score += (my_cent - op_cent) * 0.14;
    score += cap_diff * 0.35;

    // 2. Win-condition-specific strategic progress
    match genome.win_condition {
        WinCondition::ResourceThreshold { target_score } => {
            let norm = (target_score.max(6)) as f64;
            score += (pts_diff / norm) * 4.2;
            score += (my_sanc - op_sanc) * 0.45;
        }
        WinCondition::Encirclement { target_captures } => {
            let norm = (target_captures.max(2)) as f64;
            score += (cap_diff / norm) * 4.5;
        }
        WinCondition::NexusCapture => {
            if let Some(mn) = my_nexus_node {
                score += (graph.centrality[mn] as f64) * 0.6;
                score += (state.sanctum_hold[my_color as usize] as f64) * 1.4;
                // Danger penalty if enemies surround my Nexus
                let mut enemy_adj = 0.0;
                for k in 0..(graph.deg[mn] as usize) {
                    let nb = graph.neighbors[mn][k] as usize;
                    let nc = state.cells[nb];
                    if !cell_empty(nc) && cell_owner(nc) == op_color {
                        enemy_adj += 1.0;
                    }
                }
                score -= enemy_adj * 0.45;
            }
            if let Some(on) = op_nexus_node {
                score -= (graph.centrality[on] as f64) * 0.6;
                score -= (state.sanctum_hold[op_color as usize] as f64) * 1.4;
                let mut my_adj = 0.0;
                for k in 0..(graph.deg[on] as usize) {
                    let nb = graph.neighbors[on][k] as usize;
                    let nc = state.cells[nb];
                    if !cell_empty(nc) && cell_owner(nc) == my_color {
                        my_adj += 1.0;
                    }
                }
                score += my_adj * 0.45;
            }
        }
        WinCondition::PathConnection => {
            let my_span = connection_span(state, my_color, graph);
            let op_span = connection_span(state, op_color, graph);
            score += (my_span - op_span) * 1.6;
        }
        WinCondition::PatternFormation { pattern } => {
            match pattern {
                PatternKind::TriangleTriad => {
                    let (my_t3, my_t2) = triangle_progress(state, my_color, graph);
                    let (op_t3, op_t2) = triangle_progress(state, op_color, graph);
                    score += (my_t3 - op_t3) * 1.3 + (my_t2 - op_t2) * 0.25;
                }
                PatternKind::StarFork => {
                    let my_st = star_progress(state, my_color, graph);
                    let op_st = star_progress(state, op_color, graph);
                    score += (my_st - op_st) * 0.9;
                }
                PatternKind::SanctuaryTriangle => {
                    score += (my_sanc - op_sanc) * 1.1;
                }
            }
        }
        WinCondition::MobilityExhaustion { misere_stalemate_wins } => {
            let mut my_lib = 0.0;
            let mut op_lib = 0.0;
            for i in 0..n {
                let c = state.cells[i];
                if cell_empty(c) { continue; }
                let mut empty_adj = 0.0;
                for k in 0..(graph.deg[i] as usize) {
                    if cell_empty(state.cells[graph.neighbors[i][k] as usize]) {
                        empty_adj += 1.0;
                    }
                }
                if cell_owner(c) == my_color { my_lib += empty_adj; } else { op_lib += empty_adj; }
            }
            let dir = if misere_stalemate_wins { -1.0 } else { 1.0 };
            score += dir * (my_lib - op_lib) * 0.22;
        }
    }

    if genome.territory != TerritoryRule::None && !matches!(genome.win_condition, WinCondition::ResourceThreshold { .. }) {
        score += (my_sanc - op_sanc) * 0.25 + pts_diff * 0.08;
    }

    // Smooth squash into (-0.95, 0.95)
    (score * 0.45).tanh() * 0.95
}

fn connection_span(state: &GameState, color: u8, graph: &BoardGraph) -> f64 {
    // Measure largest connected component's normalized progress between zone A and zone B
    let mut owned = 0u64;
    for i in 0..graph.num_nodes {
        let c = state.cells[i];
        if !cell_empty(c) && cell_owner(c) == color {
            owned |= 1u64 << i;
        }
    }
    if owned == 0 {
        return 0.0;
    }
    let za = graph.conn_zone_a[color as usize];
    let zb = graph.conn_zone_b[color as usize];
    let mut visited = 0u64;
    let mut best = 0.0f64;
    for i in 0..graph.num_nodes {
        let bit = 1u64 << i;
        if (owned & bit) == 0 || (visited & bit) != 0 {
            continue;
        }
        let mut comp = bit;
        let mut front = bit;
        visited |= bit;
        let mut size = 0;
        let mut min_x = 10.0f32;
        let mut max_x = -10.0f32;
        let mut min_y = 10.0f32;
        let mut max_y = -10.0f32;
        while front != 0 {
            let u = front.trailing_zeros() as usize;
            front &= front - 1;
            size += 1;
            let (x, y) = graph.pos[u];
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            for k in 0..(graph.deg[u] as usize) {
                let nb = graph.neighbors[u][k] as usize;
                let nb_bit = 1u64 << nb;
                if (owned & nb_bit) != 0 && (visited & nb_bit) == 0 {
                    visited |= nb_bit;
                    comp |= nb_bit;
                    front |= nb_bit;
                }
            }
        }
        let touches_a = (comp & za) != 0;
        let touches_b = (comp & zb) != 0;
        let span = if color == 0 { (max_x - min_x) as f64 } else { (max_y - min_y) as f64 };
        let val = span * 0.7 + (size as f64) * 0.12 + if touches_a { 0.35 } else { 0.0 } + if touches_b { 0.35 } else { 0.0 };
        if val > best {
            best = val;
        }
    }
    best
}

fn triangle_progress(state: &GameState, color: u8, graph: &BoardGraph) -> (f64, f64) {
    let mut t3 = 0.0;
    let mut t2 = 0.0;
    for &[a, b, c] in &graph.triangles {
        let mut mine = 0;
        let mut emp = 0;
        for &n in &[a, b, c] {
            let cell = state.cells[n as usize];
            if cell_empty(cell) {
                emp += 1;
            } else if cell_owner(cell) == color {
                mine += 1;
            }
        }
        if mine == 3 {
            t3 += 1.0;
        } else if mine == 2 && emp == 1 {
            t2 += 1.0;
        }
    }
    (t3, t2)
}

fn star_progress(state: &GameState, color: u8, graph: &BoardGraph) -> f64 {
    let mut best = 0.0f64;
    for u in 0..graph.num_nodes {
        let c = state.cells[u];
        if cell_empty(c) || cell_owner(c) != color {
            continue;
        }
        let mut adj = 0.0;
        for k in 0..(graph.deg[u] as usize) {
            let nb = state.cells[graph.neighbors[u][k] as usize];
            if !cell_empty(nb) && cell_owner(nb) == color {
                adj += 1.0;
            }
        }
        if adj > best {
            best = adj;
        }
    }
    best
}

/// Choose a move using the requested BotTier (with optional custom sim count for MCTS).
pub fn choose_move(
    state: &GameState,
    genome: &GameGenome,
    graph: &BoardGraph,
    tier: BotTier,
    custom_sims: Option<u32>,
    rng: &mut Rng,
) -> SearchResult {
    let moves = state.legal_moves(genome, graph);
    if moves.len == 0 {
        return SearchResult {
            best_move: Move::default(),
            seat0_win_prob: 0.5,
            total_sims: 0,
            move_stats: Vec::new(),
            pv: Vec::new(),
        };
    }
    if moves.len == 1 {
        let m = moves.moves[0];
        let mut ns = *state;
        ns.apply_move(m, genome, graph, None);
        let p0 = (evaluate_state(&ns, genome, graph, 0) + 1.0) * 0.5;
        let my_wr = if state.active_seat() == 0 { p0 } else { 1.0 - p0 };
        return SearchResult {
            best_move: m,
            seat0_win_prob: p0,
            total_sims: 1,
            move_stats: vec![MoveStat { mv: m, visits: 1, win_rate: my_wr, score: my_wr }],
            pv: vec![m],
        };
    }

    match tier {
        BotTier::Random => {
            // Avoid random Swap unless only option? No, let Random even pick Swap uniformly if legal
            let idx = rng.next_usize(moves.len);
            let m = moves.moves[idx];
            SearchResult {
                best_move: m,
                seat0_win_prob: 0.5,
                total_sims: 0,
                move_stats: Vec::new(),
                pv: vec![m],
            }
        }
        BotTier::Heuristic => {
            let my_seat = state.active_seat();
            let mut best_m = moves.moves[0];
            let mut best_val = f64::NEG_INFINITY;
            let mut stats = Vec::with_capacity(moves.len);
            for i in 0..moves.len {
                let m = moves.moves[i];
                let mut ns = *state;
                ns.apply_move(m, genome, graph, None);
                let raw_val = evaluate_state(&ns, genome, graph, my_seat);
                let jitter = (rng.next_f64() - 0.5) * 0.002;
                let v = raw_val + jitter;
                let wr = (raw_val + 1.0) * 0.5;
                stats.push(MoveStat { mv: m, visits: 1, win_rate: wr, score: raw_val });
                if v > best_val {
                    best_val = v;
                    best_m = m;
                }
            }
            let seat0_p = if my_seat == 0 {
                (best_val.clamp(-1.0, 1.0) + 1.0) * 0.5
            } else {
                1.0 - (best_val.clamp(-1.0, 1.0) + 1.0) * 0.5
            };
            stats.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
            SearchResult {
                best_move: best_m,
                seat0_win_prob: seat0_p,
                total_sims: moves.len as u32,
                move_stats: stats,
                pv: vec![best_m],
            }
        }
        BotTier::ShallowMcts | BotTier::DeepMcts => {
            let sims = custom_sims.unwrap_or_else(|| tier.default_sims());
            run_mcts(state, genome, graph, sims, rng)
        }
    }
}

#[derive(Clone, Copy)]
struct MctsNode {
    parent: u32,
    first_child: u32,
    num_children: u16,
    expanded: bool,
    mv: Move,
    seat_just_moved: u8,
    visits: u32,
    wins: f64,
    prior_bonus: f32,
}

const NO_PARENT: u32 = u32::MAX;

/// High-speed UCT MCTS solver with tactical rollouts and PV extraction.
pub fn run_mcts(
    root_state: &GameState,
    genome: &GameGenome,
    graph: &BoardGraph,
    simulations: u32,
    rng: &mut Rng,
) -> SearchResult {
    let root_moves = root_state.legal_moves(genome, graph);
    let root_seat = root_state.active_seat();

    // Immediate tactical check: if any root move wins on the spot, take it!
    for i in 0..root_moves.len {
        let m = root_moves.moves[i];
        let mut ns = *root_state;
        ns.apply_move(m, genome, graph, None);
        if ns.outcome() == Outcome::WinSeat(root_seat) {
            let seat0_p = if root_seat == 0 { 0.99 } else { 0.01 };
            return SearchResult {
                best_move: m,
                seat0_win_prob: seat0_p,
                total_sims: 1,
                move_stats: vec![MoveStat { mv: m, visits: simulations.max(1), win_rate: 1.0, score: 1.0 }],
                pv: vec![m],
            };
        }
    }

    let mut nodes: Vec<MctsNode> = Vec::with_capacity((simulations as usize * 3).min(65536) + 256);
    nodes.push(MctsNode {
        parent: NO_PARENT,
        first_child: 0,
        num_children: 0,
        expanded: false,
        mv: Move::default(),
        seat_just_moved: 1 - root_seat,
        visits: 0,
        wins: 0.0,
        prior_bonus: 0.0,
    });

    // Expand root immediately
    expand_node(&mut nodes, 0, root_state, &root_moves, genome, graph);

    let c_uct: f64 = 1.15;
    let rollout_limit: u32 = 14;

    for _sim in 0..simulations {
        let mut idx = 0usize;
        let mut sim_state = *root_state;

        // 1. Selection
        while nodes[idx].expanded && nodes[idx].num_children > 0 {
            let fc = nodes[idx].first_child as usize;
            let nc = nodes[idx].num_children as usize;
            let parent_v = (nodes[idx].visits.max(1)) as f64;
            let ln_p = parent_v.ln();

            let mut best_c = fc;
            let mut best_uct = f64::NEG_INFINITY;

            for ci in fc..(fc + nc) {
                let child = &nodes[ci];
                let uct = if child.visits == 0 {
                    100.0 + (child.prior_bonus as f64) * 4.0 + rng.next_f64() * 0.35
                } else {
                    let q = child.wins / (child.visits as f64);
                    let u = c_uct * (ln_p / (child.visits as f64)).sqrt();
                    let pb = (child.prior_bonus as f64) / (child.visits as f64 + 1.0);
                    q + u + pb
                };
                if uct > best_uct {
                    best_uct = uct;
                    best_c = ci;
                }
            }

            let chosen_mv = nodes[best_c].mv;
            sim_state.apply_move_rollout(chosen_mv, genome, graph);
            idx = best_c;
            if sim_state.is_terminal() {
                break;
            }
        }

        // 2. Expansion
        if !sim_state.is_terminal() && !nodes[idx].expanded {
            let child_moves = sim_state.raw_legal_moves(genome, graph);
            if child_moves.len > 0 {
                expand_node(&mut nodes, idx, &sim_state, &child_moves, genome, graph);
                let fc = nodes[idx].first_child as usize;
                let nc = nodes[idx].num_children as usize;
                // On ply 1 (Pie Rule), prioritize testing Swap immediately so ply-0 search anticipates swaps!
                let pick = if sim_state.ply == 1 && nodes[fc].mv.kind() == MoveKind::Swap {
                    fc
                } else {
                    fc + rng.next_usize(nc)
                };
                sim_state.apply_move_rollout(nodes[pick].mv, genome, graph);
                idx = pick;
            } else {
                sim_state.resolve_no_moves(genome);
            }
        }

        // 3. Rollout (fast semi-tactical playout with heuristic leaf evaluation)
        let val_seat0 = rollout(&mut sim_state, genome, graph, rollout_limit, rng);

        // 4. Backpropagation
        let mut cur = idx;
        loop {
            let node = &mut nodes[cur];
            node.visits += 1;
            let v = if node.seat_just_moved == 0 {
                val_seat0
            } else {
                1.0 - val_seat0
            };
            node.wins += v;
            if node.parent == NO_PARENT {
                break;
            }
            cur = node.parent as usize;
        }
    }

    // Collect root move statistics
    let fc = nodes[0].first_child as usize;
    let nc = nodes[0].num_children as usize;
    let mut stats = Vec::with_capacity(nc);
    let mut best_child = fc;
    let mut best_visits = 0u32;
    let mut best_wr = -1.0f64;

    for ci in fc..(fc + nc) {
        let ch = &nodes[ci];
        let wr = if ch.visits > 0 { ch.wins / (ch.visits as f64) } else { 0.5 };
        stats.push(MoveStat {
            mv: ch.mv,
            visits: ch.visits,
            win_rate: wr,
            score: wr,
        });
        if ch.visits > best_visits || (ch.visits == best_visits && wr > best_wr) {
            best_visits = ch.visits;
            best_wr = wr;
            best_child = ci;
        }
    }

    let best_move = nodes[best_child].mv;
    let best_wr_active = if nodes[best_child].visits > 0 {
        nodes[best_child].wins / (nodes[best_child].visits as f64)
    } else {
        0.5
    };
    let seat0_win_prob = if root_seat == 0 {
        best_wr_active
    } else {
        1.0 - best_wr_active
    };

    // Extract Principal Variation up to 6 plies
    let mut pv = Vec::with_capacity(6);
    let mut pv_idx = best_child;
    for _ in 0..6 {
        pv.push(nodes[pv_idx].mv);
        if !nodes[pv_idx].expanded || nodes[pv_idx].num_children == 0 {
            break;
        }
        let c0 = nodes[pv_idx].first_child as usize;
        let cn = nodes[pv_idx].num_children as usize;
        let mut next_best = c0;
        let mut max_v = 0u32;
        for ci in c0..(c0 + cn) {
            if nodes[ci].visits > max_v {
                max_v = nodes[ci].visits;
                next_best = ci;
            }
        }
        if max_v < 2 {
            break;
        }
        pv_idx = next_best;
    }

    stats.sort_by(|a, b| b.visits.cmp(&a.visits).then_with(|| b.win_rate.partial_cmp(&a.win_rate).unwrap()));

    SearchResult {
        best_move,
        seat0_win_prob,
        total_sims: simulations,
        move_stats: stats,
        pv,
    }
}

fn expand_node(
    nodes: &mut Vec<MctsNode>,
    parent_idx: usize,
    state: &GameState,
    moves: &MoveList,
    genome: &GameGenome,
    graph: &BoardGraph,
) {
    let first_child = nodes.len() as u32;
    let active_seat = state.active_seat();
    let is_root = parent_idx == 0;
    for i in 0..moves.len {
        let m = moves.moves[i];
        let to = m.to();
        let mut prior = match m.kind() {
            MoveKind::Swap => 0.95,
            MoveKind::CaptureMove => 0.42,
            MoveKind::Push => 0.34,
            MoveKind::Leap => 0.26,
            MoveKind::StackMove | MoveKind::StackPlace => 0.24,
            MoveKind::Place | MoveKind::StepSlide => {
                if to != NONE_NODE && graph.is_sanctuary(to) {
                    0.32
                } else if to != NONE_NODE {
                    graph.centrality[to as usize] * 0.18
                } else {
                    0.0
                }
            }
        };
        if is_root && m.kind() != MoveKind::Swap {
            let mut ns = *state;
            ns.apply_move_rollout(m, genome, graph);
            let ev = evaluate_state(&ns, genome, graph, active_seat);
            prior += (ev as f32) * 0.45;
        }
        nodes.push(MctsNode {
            parent: parent_idx as u32,
            first_child: 0,
            num_children: 0,
            expanded: false,
            mv: m,
            seat_just_moved: active_seat,
            visits: 0,
            wins: 0.0,
            prior_bonus: prior,
        });
    }
    nodes[parent_idx].first_child = first_child;
    nodes[parent_idx].num_children = moves.len as u16;
    nodes[parent_idx].expanded = true;
}

/// Fast semi-tactical rollout returning Seat 0 value in [0.0, 1.0].
fn rollout(
    state: &mut GameState,
    genome: &GameGenome,
    graph: &BoardGraph,
    max_steps: u32,
    rng: &mut Rng,
) -> f64 {
    for _ in 0..max_steps {
        match state.outcome() {
            Outcome::WinSeat(0) => return 1.0,
            Outcome::WinSeat(_) => return 0.0,
            Outcome::Draw => return 0.5,
            Outcome::Ongoing => {}
        }
        let moves = state.raw_legal_moves(genome, graph);
        if moves.len == 0 {
            state.resolve_no_moves(genome);
            break;
        }
        // Lightweight epsilon-tactical selection: 45% sample 2 candidates preferring captures/pushes/sanctuaries
        let chosen = if moves.len > 2 && rng.chance(0.45) {
            let a = moves.moves[rng.next_usize(moves.len)];
            let b = moves.moves[rng.next_usize(moves.len)];
            if a.kind() == MoveKind::Swap {
                b
            } else if b.kind() == MoveKind::Swap {
                a
            } else if rollout_move_weight(a, graph) >= rollout_move_weight(b, graph) {
                a
            } else {
                b
            }
        } else {
            let mut m = moves.moves[rng.next_usize(moves.len)];
            if m.kind() == MoveKind::Swap && moves.len > 1 {
                m = moves.moves[1 + rng.next_usize(moves.len - 1)];
            }
            m
        };
        state.apply_move_rollout(chosen, genome, graph);
    }

    match state.outcome() {
        Outcome::WinSeat(0) => 1.0,
        Outcome::WinSeat(_) => 0.0,
        Outcome::Draw => 0.5,
        Outcome::Ongoing => {
            let e = evaluate_state(state, genome, graph, 0);
            ((e + 1.0) * 0.5).clamp(0.05, 0.95)
        }
    }
}

#[inline]
fn rollout_move_weight(m: Move, graph: &BoardGraph) -> u8 {
    let base = match m.kind() {
        MoveKind::CaptureMove => 6,
        MoveKind::Push => 5,
        MoveKind::Leap => 4,
        MoveKind::StackMove | MoveKind::StackPlace => 3,
        _ => 1,
    };
    let to = m.to();
    let sanc = if to != NONE_NODE && graph.is_sanctuary(to) { 2 } else { 0 };
    base + sanc
}
