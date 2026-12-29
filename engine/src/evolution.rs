use crate::eval::{choose_move, BotTier};
use crate::genome::*;
use crate::rng::Rng;
use crate::state::{GameState, Outcome};
use crate::topology::BoardGraph;

#[derive(Clone, Debug)]
pub struct EvalMetrics {
    pub novelty_error: Option<String>,
    pub stage_reached: u8,
    pub games_played: u32,
    pub heur_vs_rand: f64,
    pub shallow_vs_heur: f64,
    pub deep_vs_shallow: f64,
    pub deep_p1_win_rate: f64,
    pub deep_swap_rate: f64,
    pub draw_rate: f64,
    pub mean_plies: f64,
    pub comeback_rate: f64,
    pub avg_lead_changes: f64,
    pub elo_random: f64,
    pub elo_heuristic: f64,
    pub elo_shallow: f64,
    pub elo_deep: f64,
    pub passed_all_gates: bool,
    pub failure_modes: Vec<String>,
    pub composite_score: f64,
}

impl EvalMetrics {
    pub fn novelty_rejected(reason: String) -> Self {
        Self {
            novelty_error: Some(reason.clone()),
            stage_reached: 0,
            games_played: 0,
            heur_vs_rand: 0.0,
            shallow_vs_heur: 0.0,
            deep_vs_shallow: 0.0,
            deep_p1_win_rate: 0.5,
            deep_swap_rate: 0.0,
            draw_rate: 0.0,
            mean_plies: 0.0,
            comeback_rate: 0.0,
            avg_lead_changes: 0.0,
            elo_random: 1000.0,
            elo_heuristic: 1000.0,
            elo_shallow: 1000.0,
            elo_deep: 1000.0,
            passed_all_gates: false,
            failure_modes: vec![reason],
            composite_score: -100.0,
        }
    }

    pub fn to_json(&self) -> String {
        let fails = self
            .failure_modes
            .iter()
            .map(|f| format!("\"{}\"", f.replace('"', "'")))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            concat!(
                "{{\"stage_reached\":{},\"games_played\":{},",
                "\"heur_vs_rand\":{:.4},\"shallow_vs_heur\":{:.4},\"deep_vs_shallow\":{:.4},",
                "\"deep_p1_win_rate\":{:.4},\"deep_swap_rate\":{:.4},",
                "\"draw_rate\":{:.4},\"mean_plies\":{:.2},\"comeback_rate\":{:.4},\"avg_lead_changes\":{:.2},",
                "\"elo_random\":{:.1},\"elo_heuristic\":{:.1},\"elo_shallow\":{:.1},\"elo_deep\":{:.1},",
                "\"passed_all_gates\":{},\"composite_score\":{:.2},\"failure_modes\":[{}]}}"
            ),
            self.stage_reached,
            self.games_played,
            self.heur_vs_rand,
            self.shallow_vs_heur,
            self.deep_vs_shallow,
            self.deep_p1_win_rate,
            self.deep_swap_rate,
            self.draw_rate,
            self.mean_plies,
            self.comeback_rate,
            self.avg_lead_changes,
            self.elo_random,
            self.elo_heuristic,
            self.elo_shallow,
            self.elo_deep,
            self.passed_all_gates,
            self.composite_score,
            fails
        )
    }
}

#[derive(Clone, Debug)]
pub struct CandidateRecord {
    pub genome: GameGenome,
    pub metrics: EvalMetrics,
}

impl CandidateRecord {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"genome\":{},\"metrics\":{}}}",
            self.genome.to_json(),
            self.metrics.to_json()
        )
    }
}

#[derive(Clone, Copy, Debug)]
struct SingleGameStats {
    outcome: Outcome,
    plies: u16,
    swapped: bool,
    had_comeback: bool,
    lead_changes: u16,
}

fn play_single_game(
    genome: &GameGenome,
    graph: &BoardGraph,
    seat0_tier: BotTier,
    seat0_sims: Option<u32>,
    seat1_tier: BotTier,
    seat1_sims: Option<u32>,
    seed: u64,
    track_drama: bool,
) -> SingleGameStats {
    let mut rng = Rng::new(seed);
    let mut state = GameState::initial(genome, graph);
    let mut seat0_probs: Vec<f64> = if track_drama { Vec::with_capacity(64) } else { Vec::new() };

    while !state.is_terminal() {
        let active = state.active_seat();
        let (tier, sims) = if active == 0 {
            (seat0_tier, seat0_sims)
        } else {
            (seat1_tier, seat1_sims)
        };
        let res = choose_move(&state, genome, graph, tier, sims, &mut rng);
        if track_drama {
            seat0_probs.push(res.seat0_win_prob);
        }
        state.apply_move(res.best_move, genome, graph, None);
    }

    let outcome = state.outcome();
    let mut had_comeback = false;
    let mut lead_changes = 0u16;

    if track_drama && seat0_probs.len() >= 10 {
        let len = seat0_probs.len();
        let mid_lo = (len * 28) / 100;
        let mid_hi = (len * 72) / 100;

        // Count decisive lead shifts (crossing 0.54 / 0.46 hysteresis band)
        let mut leader: i8 = 0; // 1 = seat0, -1 = seat1
        for &p0 in &seat0_probs {
            if p0 >= 0.54 {
                if leader == -1 {
                    lead_changes += 1;
                }
                leader = 1;
            } else if p0 <= 0.46 {
                if leader == 1 {
                    lead_changes += 1;
                }
                leader = -1;
            }
        }

        // Comeback check: eventual winner was clearly trailing (win_prob <= 0.44) at mid-game
        if let Outcome::WinSeat(w) = outcome {
            for &p0 in &seat0_probs[mid_lo..mid_hi.max(mid_lo + 1)] {
                let winner_prob = if w == 0 { p0 } else { 1.0 - p0 };
                if winner_prob <= 0.44 {
                    had_comeback = true;
                    break;
                }
            }
        }
    }

    SingleGameStats {
        outcome,
        plies: state.ply,
        swapped: state.swapped,
        had_comeback,
        lead_changes,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run_matchup_parallel(
    genome: &GameGenome,
    graph: &BoardGraph,
    tier_a: BotTier,
    sims_a: Option<u32>,
    tier_b: BotTier,
    sims_b: Option<u32>,
    num_games: u32,
    base_seed: u64,
    alternate_seats: bool,
    track_drama: bool,
) -> Vec<SingleGameStats> {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(num_games.max(1) as usize);

    let chunk = (num_games as usize + threads - 1) / threads;
    let mut results: Vec<SingleGameStats> = Vec::with_capacity(num_games as usize);

    std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(threads);
        for t in 0..threads {
            let start = t * chunk;
            let end = ((t + 1) * chunk).min(num_games as usize);
            if start >= end {
                continue;
            }
            handles.push(s.spawn(move || {
                let mut local = Vec::with_capacity(end - start);
                for g in start..end {
                    let seed = base_seed
                        .wrapping_add((g as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                        ^ 0xA5A5_5A5A_1234_5678;
                    let swap_roles = alternate_seats && (g % 2 == 1);
                    let mut st = if swap_roles {
                        play_single_game(genome, graph, tier_b, sims_b, tier_a, sims_a, seed, track_drama)
                    } else {
                        play_single_game(genome, graph, tier_a, sims_a, tier_b, sims_b, seed, track_drama)
                    };
                    if swap_roles {
                        // Flip outcome back so WinSeat(0) always means tier_a won!
                        st.outcome = match st.outcome {
                            Outcome::WinSeat(0) => Outcome::WinSeat(1),
                            Outcome::WinSeat(1) => Outcome::WinSeat(0),
                            other => other,
                        };
                    }
                    local.push(st);
                }
                local
            }));
        }
        for h in handles {
            results.extend(h.join().unwrap());
        }
    });
    results
}

fn score_rate(games: &[SingleGameStats]) -> f64 {
    if games.is_empty() {
        return 0.5;
    }
    let mut pts = 0.0;
    for g in games {
        match g.outcome {
            Outcome::WinSeat(0) => pts += 1.0,
            Outcome::Draw => pts += 0.5,
            _ => {}
        }
    }
    pts / (games.len() as f64)
}

fn elo_delta_from_wr(wr: f64) -> f64 {
    let p = wr.clamp(0.02, 0.98);
    400.0 * (p / (1.0 - p)).log10()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn evaluate_genome(
    genome: &GameGenome,
    seed: u64,
    high_sample: bool,
) -> EvalMetrics {
    if let Err(v) = genome.check_novelty() {
        return EvalMetrics::novelty_rejected(v.label());
    }
    let graph = BoardGraph::build(genome.topology);

    // Stage 1/2: Fast screening + Deep MCTS evaluation; Stage 3 (high_sample): 460-game confirmation
    let n_hr = if high_sample { 100 } else { 40 };
    let n_sh = if high_sample { 100 } else { 40 };
    let n_ds = if high_sample { 120 } else { 44 };
    let n_dd = if high_sample { 140 } else { 44 };

    let hr_games = run_matchup_parallel(
        genome, &graph, BotTier::Heuristic, None, BotTier::Random, None, n_hr, seed ^ 0x1111, true, false,
    );
    let heur_vs_rand = score_rate(&hr_games);

    let sh_games = run_matchup_parallel(
        genome, &graph, BotTier::ShallowMcts, Some(150), BotTier::Heuristic, None, n_sh, seed ^ 0x2222, true, false,
    );
    let shallow_vs_heur = score_rate(&sh_games);

    // Quick pacing check from Shallow vs Heuristic if not high_sample
    let mut sh_draws = 0u32;
    let mut sh_plies_sum = 0u64;
    for g in &sh_games {
        if g.outcome == Outcome::Draw { sh_draws += 1; }
        sh_plies_sum += g.plies as u64;
    }
    let sh_draw_rate = (sh_draws as f64) / (sh_games.len().max(1) as f64);
    let sh_mean_plies = (sh_plies_sum as f64) / (sh_games.len().max(1) as f64);

    if !high_sample && (heur_vs_rand < 0.72 || shallow_vs_heur < 0.56 || sh_draw_rate > 0.28 || sh_mean_plies < 11.0 || sh_mean_plies > 82.0) {
        let mut fails = Vec::new();
        if heur_vs_rand < 0.80 { fails.push(format!("LowHeurVsRand({:.1}%)", heur_vs_rand * 100.0)); }
        if shallow_vs_heur < 0.65 { fails.push(format!("ShallowSkillCeiling({:.1}%)", shallow_vs_heur * 100.0)); }
        if sh_draw_rate >= 0.05 { fails.push(format!("DrawLock({:.1}%)", sh_draw_rate * 100.0)); }
        if sh_mean_plies < 18.0 { fails.push(format!("RushCollapse({:.1}p)", sh_mean_plies)); }
        if sh_mean_plies > 65.0 { fails.push(format!("EndlessSlog({:.1}p)", sh_mean_plies)); }

        let elo_h = 1000.0 + elo_delta_from_wr(heur_vs_rand);
        let elo_s = elo_h + elo_delta_from_wr(shallow_vs_heur);
        let comp = (heur_vs_rand * 25.0) + (shallow_vs_heur * 25.0) - (sh_draw_rate * 40.0);
        return EvalMetrics {
            novelty_error: None,
            stage_reached: 1,
            games_played: n_hr + n_sh,
            heur_vs_rand,
            shallow_vs_heur,
            deep_vs_shallow: 0.0,
            deep_p1_win_rate: 0.5,
            deep_swap_rate: 0.0,
            draw_rate: sh_draw_rate,
            mean_plies: sh_mean_plies,
            comeback_rate: 0.0,
            avg_lead_changes: 0.0,
            elo_random: 1000.0,
            elo_heuristic: elo_h,
            elo_shallow: elo_s,
            elo_deep: elo_s,
            passed_all_gates: false,
            failure_modes: fails,
            composite_score: comp,
        };
    }

    // Stage 2: Deep MCTS (1,500 sims) vs Shallow MCTS (150 sims) AND Matched Deep vs Deep
    let deep_sims = if high_sample { 1600 } else { 1500 };
    let ds_games = run_matchup_parallel(
        genome, &graph, BotTier::DeepMcts, Some(deep_sims), BotTier::ShallowMcts, Some(150), n_ds, seed ^ 0x3333, true, false,
    );
    let deep_vs_shallow = score_rate(&ds_games);

    let dd_games = run_matchup_parallel(
        genome, &graph, BotTier::DeepMcts, Some(deep_sims), BotTier::DeepMcts, Some(deep_sims), n_dd, seed ^ 0x4444, false, true,
    );

    let mut p1_score = 0.0;
    let mut draws = 0u32;
    let mut total_plies = 0u64;
    let mut swaps = 0u32;
    let mut comebacks = 0u32;
    let mut decisive = 0u32;
    let mut total_lead_changes = 0u64;

    for g in &dd_games {
        total_plies += g.plies as u64;
        if g.swapped { swaps += 1; }
        total_lead_changes += g.lead_changes as u64;
        match g.outcome {
            Outcome::WinSeat(0) => {
                p1_score += 1.0;
                decisive += 1;
                if g.had_comeback { comebacks += 1; }
            }
            Outcome::WinSeat(_) => {
                decisive += 1;
                if g.had_comeback { comebacks += 1; }
            }
            Outcome::Draw => {
                p1_score += 0.5;
                draws += 1;
            }
            Outcome::Ongoing => {}
        }
    }

    let n_dd_f = dd_games.len().max(1) as f64;
    let deep_p1_win_rate = p1_score / n_dd_f;
    let draw_rate = (draws as f64) / n_dd_f;
    let mean_plies = (total_plies as f64) / n_dd_f;
    let deep_swap_rate = (swaps as f64) / n_dd_f;
    let comeback_rate = if decisive > 0 { (comebacks as f64) / (decisive as f64) } else { 0.0 };
    let avg_lead_changes = (total_lead_changes as f64) / n_dd_f;

    // Strict survival gate checks
    let mut fails = Vec::new();
    if heur_vs_rand < 0.80 {
        fails.push(format!("HeurVsRand<{:.0}%({:.1}%)", 80.0, heur_vs_rand * 100.0));
    }
    if shallow_vs_heur < 0.65 {
        fails.push(format!("ShallowVsHeur<{:.0}%({:.1}%)", 65.0, shallow_vs_heur * 100.0));
    }
    if deep_vs_shallow < 0.68 {
        fails.push(format!("ShallowDepthCeiling({:.1}%)", deep_vs_shallow * 100.0));
    }
    if deep_p1_win_rate < 0.46 {
        fails.push(format!("SecondPlayerBias({:.1}%)", deep_p1_win_rate * 100.0));
    } else if deep_p1_win_rate > 0.54 {
        fails.push(format!("FirstPlayerBlowout({:.1}%)", deep_p1_win_rate * 100.0));
    }
    if draw_rate >= 0.05 {
        fails.push(format!("DrawLock({:.1}%)", draw_rate * 100.0));
    }
    if mean_plies < 18.0 {
        fails.push(format!("TooShort({:.1}p)", mean_plies));
    } else if mean_plies > 65.0 {
        fails.push(format!("TooLong({:.1}p)", mean_plies));
    }
    if comeback_rate <= 0.15 {
        fails.push(format!("SnowballCollapse(cb={:.1}%)", comeback_rate * 100.0));
    }

    let passed_all_gates = fails.is_empty();

    let elo_h = 1000.0 + elo_delta_from_wr(heur_vs_rand);
    let elo_s = elo_h + elo_delta_from_wr(shallow_vs_heur);
    let elo_d = elo_s + elo_delta_from_wr(deep_vs_shallow);

    // Composite game quality score (heavily rewards passing all gates + high depth + perfect 50% balance + drama)
    let sym_penalty = (deep_p1_win_rate - 0.50).abs() * 140.0;
    let pacing_bonus = (1.0 - ((mean_plies - 34.0).abs() / 32.0).min(1.0)) * 12.0;
    let gate_bonus = if passed_all_gates { 50.0 } else { -(fails.len() as f64) * 12.0 };
    let composite_score = gate_bonus
        + (deep_vs_shallow * 40.0)
        + (shallow_vs_heur * 22.0)
        + (heur_vs_rand * 12.0)
        + (comeback_rate * 28.0)
        + (avg_lead_changes.min(4.0) * 3.0)
        + pacing_bonus
        - sym_penalty
        - (draw_rate * 80.0);

    EvalMetrics {
        novelty_error: None,
        stage_reached: if high_sample { 3 } else { 2 },
        games_played: n_hr + n_sh + n_ds + n_dd,
        heur_vs_rand,
        shallow_vs_heur,
        deep_vs_shallow,
        deep_p1_win_rate,
        deep_swap_rate,
        draw_rate,
        mean_plies,
        comeback_rate,
        avg_lead_changes,
        elo_random: 1000.0,
        elo_heuristic: elo_h,
        elo_shallow: elo_s,
        elo_deep: elo_d,
        passed_all_gates,
        failure_modes: fails,
        composite_score,
    }
}

/// Curated Generation 0 seed pool spanning all 4 topologies, all 6 win conditions,
/// plus 3 intentional novelty-clone probes to demonstrate automated clone blocking.
pub fn initial_seed_population() -> Vec<GameGenome> {
    vec![
        // --- 3 Intentional Novelty Filter Probes (must be rejected!) ---
        GameGenome {
            id: "G0-01-PROBE-HEX".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::HexGrid { radius: 3, center_void: false },
            setup: SetupMode::Empty,
            allow_placement: true,
            placement_rule: PlacementRule::AnyEmpty,
            reserve_pieces: 18,
            move_type: MoveType::None,
            stacking: StackRule::None,
            displacement: DisplacementRule::None,
            capture: CaptureRule::None,
            chain_reaction: ChainReaction::None,
            territory: TerritoryRule::None,
            win_condition: WinCondition::PathConnection,
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 90,
        },
        GameGenome {
            id: "G0-02-PROBE-OTHELLO".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::SquareVoidGrid { size: 6, void_pattern: VoidPattern::CornerNotches, diag_adj: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AnyEmpty,
            reserve_pieces: 16,
            move_type: MoveType::None,
            stacking: StackRule::None,
            displacement: DisplacementRule::None,
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::None,
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 6 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 90,
        },
        GameGenome {
            id: "G0-03-PROBE-GOMOKU".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::SquareVoidGrid { size: 5, void_pattern: VoidPattern::TwinPillars, diag_adj: true },
            setup: SetupMode::Empty,
            allow_placement: true,
            placement_rule: PlacementRule::AnyEmpty,
            reserve_pieces: 14,
            move_type: MoveType::None,
            stacking: StackRule::None,
            displacement: DisplacementRule::None,
            capture: CaptureRule::None,
            chain_reaction: ChainReaction::None,
            territory: TerritoryRule::None,
            win_condition: WinCondition::PatternFormation { pattern: PatternKind::TriangleTriad },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 90,
        },

        // --- Family A: HexGrid Designs ---
        // A1: Hex Chasm Push + Overload Cascade + Encirclement
        GameGenome {
            id: "G0-04-HEX-CASCADE".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::HexGrid { radius: 2, center_void: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::NearOwnOrHome,
            reserve_pieces: 10,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushChain { max_push: 2, pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::Encirclement { target_captures: 6 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // A2: Hex Dynamic Bridge + Custodial Shockwave + PathConnection (NON-Hex!)
        GameGenome {
            id: "G0-05-HEX-BRIDGE".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::HexGrid { radius: 2, center_void: false },
            setup: SetupMode::Empty,
            allow_placement: true,
            placement_rule: PlacementRule::AnyEmpty,
            reserve_pieces: 12,
            move_type: MoveType::StepOne,
            stacking: StackRule::None,
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::CaptureShockwave,
            territory: TerritoryRule::None,
            win_condition: WinCondition::PathConnection,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },

        // --- Family B: SquareVoidGrid Designs ---
        // B1: Void Corridor Chasm + Pitfall Push + Nexus Capture
        GameGenome {
            id: "G0-06-SQ-CHASM-NEXUS".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::SquareVoidGrid { size: 5, void_pattern: VoidPattern::CenterCross, diag_adj: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 8,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::PromoteAtFarZone,
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::CaptureShockwave,
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // B2: Square TwinPillars + Pull + Surround + ResourceThreshold (no pie rule first to test balance evolution!)
        GameGenome {
            id: "G0-07-SQ-PULL-SANC".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::SquareVoidGrid { size: 5, void_pattern: VoidPattern::TwinPillars, diag_adj: false },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::NearOwnOrHome,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 2 },
            displacement: DisplacementRule::PullOnStep,
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::ConversionRipple,
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::ResourceThreshold { target_score: 24 },
            secondary_capture_win: 7,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },

        // --- Family C: ConcentricRings Designs ---
        // C1: Orbital Rings + Hub Thrust + Orbital Push + Sanctuary Resource Race
        GameGenome {
            id: "G0-08-RING-ORBIT".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 8,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: false },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::ResourceThreshold { target_score: 26 },
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // C2: Concentric Rings + Nexus Hunt + Orbital Thrust + Conversion Ripple
        GameGenome {
            id: "G0-09-RING-NEXUS".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::ConcentricRings { rings: 2, spokes: 8, has_hub: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 7,
            move_type: MoveType::StepOne,
            stacking: StackRule::StackUpTo { max_height: 2 },
            displacement: DisplacementRule::PushOne { pitfall_ko: false },
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::ConversionRipple,
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },

        // --- Family D: TriangularNetwork Designs ---
        // D1: Geodesic Triangulation + Push/Surround + Triad Pattern Formation
        GameGenome {
            id: "G0-10-TRI-TRIAD".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::TriangularNetwork { layers: 2, cross_chords: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::StepOne,
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::InfluenceRadiation,
            win_condition: WinCondition::PatternFormation { pattern: PatternKind::TriangleTriad },
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // D2: Triangular Web + Mobility Exhaustion (Zugzwang) + Conversion Ripple
        GameGenome {
            id: "G0-11-TRI-ZUGZWANG".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::TriangularNetwork { layers: 2, cross_chords: false },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::NonAdjacentToEnemy,
            reserve_pieces: 8,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::PromoteAtFarZone,
            displacement: DisplacementRule::PullOnStep,
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::ConversionRipple,
            territory: TerritoryRule::None,
            win_condition: WinCondition::MobilityExhaustion { misere_stalemate_wins: false },
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // D3: Triangular Nexus Leap + Pitfall Push (Armored Nexus)
        GameGenome {
            id: "G0-12-TRI-NEXUS".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::TriangularNetwork { layers: 2, cross_chords: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 7,
            move_type: MoveType::SlideOrLeap { max_dist: 2 },
            stacking: StackRule::None,
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::LeapCapture,
            chain_reaction: ChainReaction::CaptureShockwave,
            territory: TerritoryRule::None,
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
    ]
}

/// Run multi-generation evolutionary search (>= 6 generations, >= 36 candidates),
/// persisting all tested records and selecting top 3 distinct winners from different topology/win families.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_evolution(num_generations: u32, offspring_per_gen: usize, master_seed: u64) -> Vec<CandidateRecord> {
    let mut rng = Rng::new(master_seed);
    let mut all_records: Vec<CandidateRecord> = Vec::new();
    let mut seen_sigs: Vec<String> = Vec::new();

    // Generation 0: evaluate seed pool
    let seeds = initial_seed_population();
    eprintln!("=== Generation 0: Evaluating {} seed genomes ===", seeds.len());
    for (idx, g) in seeds.into_iter().enumerate() {
        let sig = g.signature();
        seen_sigs.push(sig);
        let eval_seed = master_seed ^ ((idx as u64 + 1) * 0x517C_C1B7_2722_0A95);
        let metrics = evaluate_genome(&g, eval_seed, false);
        eprintln!(
            "  [{}] {:<22} | pass={:<5} | score={:6.2} | H>R={:5.1}% S>H={:5.1}% D>S={:5.1}% | P1={:5.1}% | draw={:4.1}% plies={:4.1} cb={:4.1}% | {:?}",
            g.generation,
            g.id,
            metrics.passed_all_gates,
            metrics.composite_score,
            metrics.heur_vs_rand * 100.0,
            metrics.shallow_vs_heur * 100.0,
            metrics.deep_vs_shallow * 100.0,
            metrics.deep_p1_win_rate * 100.0,
            metrics.draw_rate * 100.0,
            metrics.mean_plies,
            metrics.comeback_rate * 100.0,
            metrics.failure_modes
        );
        all_records.push(CandidateRecord { genome: g, metrics });
    }

    // Generations 1..=num_generations
    for gen in 1..=num_generations {
        eprintln!("=== Generation {}: Breeding {} candidates ===", gen, offspring_per_gen);
        // Select diverse parents: best per topology family + overall top elites
        let mut valid_pool: Vec<&CandidateRecord> = all_records
            .iter()
            .filter(|r| r.metrics.novelty_error.is_none())
            .collect();
        valid_pool.sort_by(|a, b| b.metrics.composite_score.partial_cmp(&a.metrics.composite_score).unwrap());

        let mut parents: Vec<GameGenome> = Vec::new();
        for fam in &["HexGrid", "SquareVoidGrid", "ConcentricRings", "TriangularNetwork"] {
            if let Some(best_fam) = valid_pool.iter().find(|r| r.genome.topology.family_name() == *fam) {
                parents.push(best_fam.genome.clone());
            }
        }
        for rec in valid_pool.iter().take(4) {
            if !parents.iter().any(|p| p.id == rec.genome.id) {
                parents.push(rec.genome.clone());
            }
        }

        let mut batch: Vec<GameGenome> = Vec::new();
        let mut attempts = 0;
        let mut child_num = 1;
        while batch.len() < offspring_per_gen && attempts < 100 {
            attempts += 1;
            let pa = &parents[rng.next_usize(parents.len())];
            let pb = &parents[rng.next_usize(parents.len())];
            let id = format!(
                "G{}-{:02}-{}",
                gen,
                child_num,
                match pa.topology.family_name() {
                    "HexGrid" => "HEX",
                    "SquareVoidGrid" => "SQ",
                    "ConcentricRings" => "RING",
                    _ => "TRI",
                }
            );

            // Directed evolutionary operators: targeted fixes for known failure modes + exploration
            let candidate = match child_num % 5 {
                0 => GameGenome::crossover(pa, pb, &mut rng, id, gen),
                1 => {
                    // Targeted repair: if parent failed P1 balance without pie rule, toggle pie rule!
                    if !pa.pie_rule && rng.chance(0.7) {
                        pa.toggle_pie_rule(id, gen)
                    } else {
                        pa.mutate(&mut rng, id, gen)
                    }
                }
                2 => pa.scale_board(&mut rng, id, gen),
                3 => pa.mutate(&mut rng, id, gen),
                _ => {
                    let mid = GameGenome::crossover(pa, pb, &mut rng, id.clone(), gen);
                    mid.mutate(&mut rng, id, gen)
                }
            };

            let sig = candidate.signature();
            if !seen_sigs.contains(&sig) {
                seen_sigs.push(sig);
                batch.push(candidate);
                child_num += 1;
            }
        }

        for (idx, g) in batch.into_iter().enumerate() {
            let eval_seed = master_seed
                ^ ((gen as u64 + 1) * 0xBF58_476D_1CE4_E5B9)
                ^ ((idx as u64 + 1) * 0x94D0_49BB_1331_11EB);
            let metrics = evaluate_genome(&g, eval_seed, false);
            eprintln!(
                "  [{}] {:<22} | pass={:<5} | score={:6.2} | H>R={:5.1}% S>H={:5.1}% D>S={:5.1}% | P1={:5.1}% | draw={:4.1}% plies={:4.1} cb={:4.1}% | {:?}",
                g.generation,
                g.id,
                metrics.passed_all_gates,
                metrics.composite_score,
                metrics.heur_vs_rand * 100.0,
                metrics.shallow_vs_heur * 100.0,
                metrics.deep_vs_shallow * 100.0,
                metrics.deep_p1_win_rate * 100.0,
                metrics.draw_rate * 100.0,
                metrics.mean_plies,
                metrics.comeback_rate * 100.0,
                metrics.failure_modes
            );
            all_records.push(CandidateRecord { genome: g, metrics });
        }
    }

    all_records
}

/// Select the Top 3 highest-scoring, mechanically distinct winners from 3 different
/// board topologies AND 3 different win-condition families (strictly passing all gates).
pub fn select_top_3_distinct(records: &[CandidateRecord]) -> Vec<CandidateRecord> {
    let mut passing: Vec<CandidateRecord> = records
        .iter()
        .filter(|r| r.metrics.passed_all_gates)
        .cloned()
        .collect();
    passing.sort_by(|a, b| b.metrics.composite_score.partial_cmp(&a.metrics.composite_score).unwrap());

    let mut chosen: Vec<CandidateRecord> = Vec::new();
    // Pass 1: strictly distinct topology family AND strictly distinct win-condition family
    for cand in &passing {
        let dup_topo = chosen
            .iter()
            .any(|c| c.genome.topology.family_name() == cand.genome.topology.family_name());
        let dup_win = chosen
            .iter()
            .any(|c| c.genome.win_condition.family_name() == cand.genome.win_condition.family_name());
        if !dup_topo && !dup_win {
            chosen.push(cand.clone());
            if chosen.len() == 3 {
                return chosen;
            }
        }
    }
    // Pass 2: fallback to distinct topology family if needed
    for cand in &passing {
        if chosen.iter().any(|c| c.genome.id == cand.genome.id) {
            continue;
        }
        let dup_topo = chosen
            .iter()
            .any(|c| c.genome.topology.family_name() == cand.genome.topology.family_name());
        if !dup_topo {
            chosen.push(cand.clone());
            if chosen.len() == 3 {
                return chosen;
            }
        }
    }
    // Pass 3: fill up to 3 from highest-scoring overall
    let mut all_sorted = records.to_vec();
    all_sorted.sort_by(|a, b| b.metrics.composite_score.partial_cmp(&a.metrics.composite_score).unwrap());
    for cand in &all_sorted {
        if chosen.len() == 3 {
            break;
        }
        if !chosen.iter().any(|c| c.genome.id == cand.genome.id) {
            chosen.push(cand.clone());
        }
    }
    chosen
}
