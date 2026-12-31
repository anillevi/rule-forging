use std::sync::{Mutex, OnceLock};

use crate::champions::champion_genomes;
use crate::eval::{choose_move, run_mcts, BotTier};
use crate::genome::GameGenome;
use crate::rng::Rng;
use crate::state::*;
use crate::topology::{BoardGraph, NONE_NODE};

struct Session {
    game_idx: usize,
    genome: GameGenome,
    graph: BoardGraph,
    state: GameState,
    move_log: Vec<Move>,
    last_events: Vec<GameEvent>,
    out_buf: Vec<u8>,
}

impl Session {
    fn new(game_idx: usize) -> Self {
        let champs = champion_genomes();
        let idx = game_idx.min(champs.len() - 1);
        let genome = champs[idx].clone();
        let graph = BoardGraph::build(genome.topology);
        let state = GameState::initial(&genome, &graph);
        Self {
            game_idx: idx,
            genome,
            graph,
            state,
            move_log: Vec::new(),
            last_events: Vec::new(),
            out_buf: Vec::new(),
        }
    }

    fn set_output(&mut self, s: String) -> usize {
        self.out_buf = s.into_bytes();
        self.out_buf.len()
    }

    fn board_meta_json(&self) -> String {
        let g = &self.graph;
        let nodes: Vec<String> = (0..g.num_nodes)
            .map(|i| {
                let is_sanc = g.is_sanctuary(i as u8);
                let is_cent = g.is_center(i as u8);
                let za0 = ((g.conn_zone_a[0] >> i) & 1) != 0;
                let zb0 = ((g.conn_zone_b[0] >> i) & 1) != 0;
                let za1 = ((g.conn_zone_a[1] >> i) & 1) != 0;
                let zb1 = ((g.conn_zone_b[1] >> i) & 1) != 0;
                let f0 = ((g.far_zone[0] >> i) & 1) != 0;
                let f1 = ((g.far_zone[1] >> i) & 1) != 0;
                format!(
                    "{{\"id\":{},\"x\":{:.4},\"y\":{:.4},\"label\":\"{}\",\"sanctuary\":{},\"center\":{},\"za0\":{},\"zb0\":{},\"za1\":{},\"zb1\":{},\"far0\":{},\"far1\":{}}}",
                    i, g.pos[i].0, g.pos[i].1, g.labels[i], is_sanc, is_cent, za0, zb0, za1, zb1, f0, f1
                )
            })
            .collect();
        let edges: Vec<String> = g.edges.iter().map(|&(a, b)| format!("[{},{}]", a, b)).collect();
        let tris: Vec<String> = g
            .triangles
            .iter()
            .map(|&[a, b, c]| format!("[{},{},{}]", a, b, c))
            .collect();
        let voids: Vec<String> = g
            .voids
            .iter()
            .map(|&(x, y)| format!("[{:.4},{:.4}]", x, y))
            .collect();

        format!(
            "{{\"game_idx\":{},\"genome\":{},\"cell_radius\":{:.4},\"nodes\":[{}],\"edges\":[{}],\"triangles\":[{}],\"voids\":[{}]}}",
            self.game_idx,
            self.genome.to_json(),
            g.cell_radius,
            nodes.join(","),
            edges.join(","),
            tris.join(","),
            voids.join(",")
        )
    }

    fn state_json(&self) -> String {
        let s = &self.state;
        let g = &self.graph;
        let cells: Vec<String> = (0..g.num_nodes)
            .map(|i| {
                let c = s.cells[i];
                if cell_empty(c) {
                    "null".to_string()
                } else {
                    format!(
                        "{{\"o\":{},\"h\":{},\"n\":{},\"c\":{}}}",
                        cell_owner(c),
                        cell_height(c),
                        cell_is_nexus(c),
                        cell_is_crowned(c)
                    )
                }
            })
            .collect();

        let fmt_ev = |ev: &GameEvent| -> String {
            match ev {
                GameEvent::Swapped => "{\"type\":\"swapped\"}".to_string(),
                GameEvent::Pushed { from, to, pitfall } => format!(
                    "{{\"type\":\"pushed\",\"from\":{},\"to\":{},\"pitfall\":{}}}",
                    from,
                    if *to == NONE_NODE { -1 } else { *to as i32 },
                    pitfall
                ),
                GameEvent::Pulled { from, to } => {
                    format!("{{\"type\":\"pulled\",\"from\":{},\"to\":{}}}", from, to)
                }
                GameEvent::Captured { cell, reason } => {
                    format!("{{\"type\":\"captured\",\"cell\":{},\"reason\":\"{}\"}}", cell, reason)
                }
                GameEvent::Cascade { origin, kind } => {
                    format!("{{\"type\":\"cascade\",\"origin\":{},\"kind\":\"{}\"}}", origin, kind)
                }
                GameEvent::Promoted { cell } => {
                    format!("{{\"type\":\"promoted\",\"cell\":{}}}", cell)
                }
                GameEvent::Scored { color, delta } => {
                    format!("{{\"type\":\"scored\",\"color\":{},\"delta\":{}}}", color, delta)
                }
            }
        };

        let moves = s.legal_moves(&self.genome, g);
        let me = s.current_color as usize;
        let my_seat = s.active_seat();
        let moves_json: Vec<String> = moves
            .as_slice()
            .iter()
            .map(|m| {
                let mut probe = *s;
                let mut pev: Vec<GameEvent> = Vec::new();
                probe.apply_move(*m, &self.genome, g, Some(&mut pev));
                let wins = probe.outcome() == Outcome::WinSeat(my_seat);
                let cap_delta = probe.captures[me].saturating_sub(s.captures[me]);
                let score_delta = probe.scores[me].saturating_sub(s.scores[me]);
                let pev_json: Vec<String> = pev.iter().map(&fmt_ev).collect();
                format!(
                    "{{\"code\":{},\"from\":{},\"to\":{},\"kind\":\"{}\",\"extra\":{},\"preview\":{{\"wins\":{},\"cap_delta\":{},\"score_delta\":{},\"events\":[{}]}}}}",
                    m.code,
                    if m.from() == NONE_NODE { -1 } else { m.from() as i32 },
                    if m.to() == NONE_NODE { -1 } else { m.to() as i32 },
                    m.kind().name(),
                    m.extra(),
                    wins,
                    cap_delta,
                    score_delta,
                    pev_json.join(",")
                )
            })
            .collect();

        let events_json: Vec<String> = self.last_events.iter().map(&fmt_ev).collect();

        let outcome_str = match s.outcome() {
            Outcome::Ongoing => "ongoing",
            Outcome::WinSeat(0) => "win_p1",
            Outcome::WinSeat(_) => "win_p2",
            Outcome::Draw => "draw",
        };
        let hash = s.board_hash(g.num_nodes);

        format!(
            concat!(
                "{{\"ply\":{},\"current_color\":{},\"active_seat\":{},\"swapped\":{},",
                "\"reserves\":[{},{}],\"captures\":[{},{}],\"scores\":[{},{}],\"sanctum_hold\":[{},{}],",
                "\"outcome\":\"{}\",\"winner_color\":{},\"hash\":\"{:016x}\",",
                "\"cells\":[{}],\"legal_moves\":[{}],\"events\":[{}]}}"
            ),
            s.ply,
            s.current_color,
            s.active_seat(),
            s.swapped,
            s.reserves[0],
            s.reserves[1],
            s.captures[0],
            s.captures[1],
            s.scores[0],
            s.scores[1],
            s.sanctum_hold[0],
            s.sanctum_hold[1],
            outcome_str,
            if s.winner_color == 255 { -1 } else { s.winner_color as i32 },
            hash,
            cells.join(","),
            moves_json.join(","),
            events_json.join(",")
        )
    }

    fn search_result_json(&self, res: &crate::eval::SearchResult) -> String {
        let stats: Vec<String> = res
            .move_stats
            .iter()
            .take(28)
            .map(|st| {
                format!(
                    "{{\"code\":{},\"from\":{},\"to\":{},\"kind\":\"{}\",\"visits\":{},\"win_rate\":{:.4}}}",
                    st.mv.code,
                    if st.mv.from() == NONE_NODE { -1 } else { st.mv.from() as i32 },
                    if st.mv.to() == NONE_NODE { -1 } else { st.mv.to() as i32 },
                    st.mv.kind().name(),
                    st.visits,
                    st.win_rate
                )
            })
            .collect();

        // Build per-node visit heatmap (aggregating visits by target node `to`)
        let mut cell_visits = vec![0u32; self.graph.num_nodes];
        let mut cell_best_wr = vec![0.0f64; self.graph.num_nodes];
        let mut max_v = 1u32;
        for st in &res.move_stats {
            let to = st.mv.to() as usize;
            if to < self.graph.num_nodes {
                cell_visits[to] += st.visits;
                if st.win_rate > cell_best_wr[to] {
                    cell_best_wr[to] = st.win_rate;
                }
                if cell_visits[to] > max_v {
                    max_v = cell_visits[to];
                }
            }
        }
        let heat: Vec<String> = (0..self.graph.num_nodes)
            .map(|i| {
                format!(
                    "{{\"v\":{},\"n\":{:.3},\"wr\":{:.3}}}",
                    cell_visits[i],
                    (cell_visits[i] as f64) / (max_v as f64),
                    cell_best_wr[i]
                )
            })
            .collect();

        let pv_json: Vec<String> = res
            .pv
            .iter()
            .map(|m| {
                let from_lbl = if m.from() == NONE_NODE {
                    "".to_string()
                } else {
                    self.graph.labels[m.from() as usize].clone()
                };
                let to_lbl = if m.to() == NONE_NODE {
                    "SWAP".to_string()
                } else {
                    self.graph.labels[m.to() as usize].clone()
                };
                format!(
                    "{{\"code\":{},\"from\":{},\"to\":{},\"kind\":\"{}\",\"from_label\":\"{}\",\"to_label\":\"{}\"}}",
                    m.code,
                    if m.from() == NONE_NODE { -1 } else { m.from() as i32 },
                    if m.to() == NONE_NODE { -1 } else { m.to() as i32 },
                    m.kind().name(),
                    from_lbl,
                    to_lbl
                )
            })
            .collect();

        format!(
            "{{\"best_move\":{},\"seat0_win_prob\":{:.4},\"total_sims\":{},\"move_stats\":[{}],\"cell_heat\":[{}],\"pv\":[{}]}}",
            res.best_move.code,
            res.seat0_win_prob,
            res.total_sims,
            stats.join(","),
            heat.join(","),
            pv_json.join(",")
        )
    }
}

static SESSION: OnceLock<Mutex<Session>> = OnceLock::new();

fn with_session<F, R>(f: F) -> R
where
    F: FnOnce(&mut Session) -> R,
{
    let m = SESSION.get_or_init(|| Mutex::new(Session::new(0)));
    let mut guard = m.lock().unwrap();
    f(&mut guard)
}

#[no_mangle]
pub extern "C" fn wasm_output_ptr() -> *const u8 {
    with_session(|s| s.out_buf.as_ptr())
}

#[no_mangle]
pub extern "C" fn wasm_output_len() -> usize {
    with_session(|s| s.out_buf.len())
}

#[no_mangle]
pub extern "C" fn wasm_init_game(game_idx: u32) -> usize {
    with_session(|s| {
        *s = Session::new(game_idx as usize);
        let json = s.board_meta_json();
        s.set_output(json)
    })
}

#[no_mangle]
pub extern "C" fn wasm_get_state() -> usize {
    with_session(|s| {
        let json = s.state_json();
        s.set_output(json)
    })
}

#[no_mangle]
pub extern "C" fn wasm_apply_move(move_code: u32) -> i32 {
    with_session(|s| {
        let legal = s.state.legal_moves(&s.genome, &s.graph);
        let found = legal.as_slice().iter().copied().find(|m| m.code == move_code);
        if let Some(m) = found {
            s.last_events.clear();
            s.state.apply_move(m, &s.genome, &s.graph, Some(&mut s.last_events));
            s.move_log.push(m);
            let json = s.state_json();
            s.set_output(json) as i32
        } else {
            -1
        }
    })
}

#[no_mangle]
pub extern "C" fn wasm_replay_moves(ptr: *const u32, count: usize) -> usize {
    let codes: Vec<u32> = if count == 0 || ptr.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr, count).to_vec() }
    };
    with_session(|s| {
        s.state = GameState::initial(&s.genome, &s.graph);
        s.move_log.clear();
        s.last_events.clear();
        for code in codes {
            let m = Move { code };
            s.last_events.clear();
            s.state.apply_move(m, &s.genome, &s.graph, Some(&mut s.last_events));
            s.move_log.push(m);
        }
        let json = s.state_json();
        s.set_output(json)
    })
}

#[no_mangle]
pub extern "C" fn wasm_alloc_u32(count: usize) -> *mut u32 {
    let mut v: Vec<u32> = Vec::with_capacity(count);
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    ptr
}

#[no_mangle]
pub extern "C" fn wasm_free_u32(ptr: *mut u32, count: usize) {
    if !ptr.is_null() {
        unsafe {
            let _ = Vec::from_raw_parts(ptr, 0, count);
        }
    }
}

/// Run AI tier (0=Random, 1=Heuristic, 2=ShallowMCTS, 3=DeepMCTS) without mutating state.
#[no_mangle]
pub extern "C" fn wasm_run_ai(tier: u32, sims: u32, seed: u32) -> usize {
    with_session(|s| {
        let bot = match tier {
            0 => BotTier::Random,
            1 => BotTier::Heuristic,
            2 => BotTier::ShallowMcts,
            _ => BotTier::DeepMcts,
        };
        let custom = if sims > 0 { Some(sims) } else { None };
        let mut rng = Rng::new(seed as u64);
        let res = choose_move(&s.state, &s.genome, &s.graph, bot, custom, &mut rng);
        let json = s.search_result_json(&res);
        s.set_output(json)
    })
}

/// Run Grandmaster X-Ray MCTS analysis from current state without mutating state.
#[no_mangle]
pub extern "C" fn wasm_analyze_xray(sims: u32, seed: u32) -> usize {
    with_session(|s| {
        if s.state.is_terminal() {
            let p0 = match s.state.outcome() {
                Outcome::WinSeat(0) => 1.0,
                Outcome::WinSeat(_) => 0.0,
                _ => 0.5,
            };
            let json = format!(
                "{{\"best_move\":0,\"seat0_win_prob\":{:.4},\"total_sims\":0,\"move_stats\":[],\"cell_heat\":[],\"pv\":[]}}",
                p0
            );
            return s.set_output(json);
        }
        let mut rng = Rng::new(seed as u64);
        let res = run_mcts(&s.state, &s.genome, &s.graph, sims.max(150), &mut rng);
        let json = s.search_result_json(&res);
        s.set_output(json)
    })
}
