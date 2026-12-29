use std::fs;
use std::time::Instant;

use rule_forging::champions::champion_genomes;
use rule_forging::eval::{choose_move, run_mcts, BotTier};
use rule_forging::evolution::{evaluate_genome, run_evolution, select_top_3_distinct, CandidateRecord};
use rule_forging::rng::Rng;
use rule_forging::state::GameState;
use rule_forging::topology::BoardGraph;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("evolve");

    match cmd {
        "evolve" => cmd_evolve(&args),
        "verify" => cmd_verify(),
        "parity" => cmd_parity(),
        _ => {
            eprintln!("Usage: forge <evolve [gens] [offspring] [seed] | verify | parity>");
            std::process::exit(1);
        }
    }
}

fn cmd_evolve(args: &[String]) {
    let gens: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(6);
    let offspring: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(6);
    let seed: u64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2026_1229);

    let t0 = Instant::now();
    let records = run_evolution(gens, offspring, seed);
    let elapsed = t0.elapsed().as_secs_f64();

    let total_games: u32 = records.iter().map(|r| r.metrics.games_played).sum();
    let passed_count = records.iter().filter(|r| r.metrics.passed_all_gates).count();
    let novelty_rejects = records.iter().filter(|r| r.metrics.novelty_error.is_some()).count();

    eprintln!(
        "\n=== Evolution Finished in {:.1}s | Candidates: {} | Passed All Gates: {} | Novelty Rejects: {} | Total Games: {} ===",
        elapsed,
        records.len(),
        passed_count,
        novelty_rejects,
        total_games
    );

    let top3_initial = select_top_3_distinct(&records);
    eprintln!("\n=== High-Sample Confirmation (Stage 3) on Top 3 Distinct Champions ===");
    let mut confirmed: Vec<CandidateRecord> = Vec::new();
    for (idx, rec) in top3_initial.iter().enumerate() {
        let confirm_seed = seed ^ ((idx as u64 + 99) * 0xD1B5_4A32_D192_ED03);
        let m = evaluate_genome(&rec.genome, confirm_seed, true);
        eprintln!(
            "  CHAMP #{}: {:<22} [{} | {}] | pass={} | score={:.2} | H>R={:.1}% S>H={:.1}% D>S={:.1}% | P1={:.1}% (swap={:.1}%) | draw={:.1}% plies={:.1} cb={:.1}% lc={:.2} | fails={:?}",
            idx + 1,
            rec.genome.id,
            rec.genome.topology.family_name(),
            rec.genome.win_condition.family_name(),
            m.passed_all_gates,
            m.composite_score,
            m.heur_vs_rand * 100.0,
            m.shallow_vs_heur * 100.0,
            m.deep_vs_shallow * 100.0,
            m.deep_p1_win_rate * 100.0,
            m.deep_swap_rate * 100.0,
            m.draw_rate * 100.0,
            m.mean_plies,
            m.comeback_rate * 100.0,
            m.avg_lead_changes,
            m.failure_modes
        );
        confirmed.push(CandidateRecord {
            genome: rec.genome.clone(),
            metrics: m,
        });
    }

    // Write evolution/results.json and evolution/top3.json
    let all_json = format!(
        "{{\"elapsed_sec\":{:.2},\"generations\":{},\"total_candidates\":{},\"passed_count\":{},\"novelty_rejects\":{},\"total_games\":{},\"candidates\":[{}],\"top3_confirmed\":[{}]}}",
        elapsed,
        gens,
        records.len(),
        passed_count,
        novelty_rejects,
        total_games + confirmed.iter().map(|c| c.metrics.games_played).sum::<u32>(),
        records.iter().map(|r| r.to_json()).collect::<Vec<_>>().join(","),
        confirmed.iter().map(|c| c.to_json()).collect::<Vec<_>>().join(",")
    );

    let _ = fs::create_dir_all("../evolution");
    fs::write("../evolution/results.json", &all_json).expect("write results.json");

    // Also print Rust struct definitions for the top 3 so champions.rs can be updated cleanly
    eprintln!("\n=== Top 3 Debug Genomes ===");
    for (i, c) in confirmed.iter().enumerate() {
        eprintln!("Champion #{}: {:#?}", i + 1, c.genome);
    }
}

fn cmd_verify() {
    let champs = champion_genomes();
    for (idx, g) in champs.iter().enumerate() {
        let t0 = Instant::now();
        let m = evaluate_genome(g, 0xFACE_B00C + (idx as u64) * 777, true);
        let dt = t0.elapsed().as_secs_f64();
        println!(
            "Champion #{} ({}) verified in {:.1}s ({} games): pass={} | H>R={:.1}% S>H={:.1}% D>S={:.1}% | P1={:.1}% (swap={:.1}%) | draw={:.1}% plies={:.1} cb={:.1}% lc={:.2} | Elo(R/H/S/D)={:.0}/{:.0}/{:.0}/{:.0} | fails={:?}",
            idx + 1,
            g.id,
            dt,
            m.games_played,
            m.passed_all_gates,
            m.heur_vs_rand * 100.0,
            m.shallow_vs_heur * 100.0,
            m.deep_vs_shallow * 100.0,
            m.deep_p1_win_rate * 100.0,
            m.deep_swap_rate * 100.0,
            m.draw_rate * 100.0,
            m.mean_plies,
            m.comeback_rate * 100.0,
            m.avg_lead_changes,
            m.elo_random,
            m.elo_heuristic,
            m.elo_shallow,
            m.elo_deep,
            m.failure_modes
        );

        // Extract MCTS opening tactical analysis (3,000 sims from root!)
        let graph = BoardGraph::build(g.topology);
        let state = GameState::initial(g, &graph);
        let mut rng = Rng::new(4242 + idx as u64);
        let opening = run_mcts(&state, g, &graph, 3000, &mut rng);
        println!("  Opening MCTS Analysis (3000 sims) — P1 Win Prob: {:.1}%", opening.seat0_win_prob * 100.0);
        for st in opening.move_stats.iter().take(4) {
            let from_s = if st.mv.from() == 255 { "RES".to_string() } else { graph.labels[st.mv.from() as usize].clone() };
            let to_s = if st.mv.to() == 255 { "SWAP".to_string() } else { graph.labels[st.mv.to() as usize].clone() };
            println!(
                "    Top move: {} {}->{} | visits={} | win_rate={:.1}%",
                st.mv.kind().name(),
                from_s,
                to_s,
                st.visits,
                st.win_rate * 100.0
            );
        }
    }
}

/// Emit deterministic native Rust test vectors across all 3 champion games so Node.js
/// can verify 100% bit-exact parity against the compiled engine.wasm binary.
fn cmd_parity() {
    let champs = champion_genomes();
    let mut game_vecs = Vec::new();
    for (idx, g) in champs.iter().enumerate() {
        let graph = BoardGraph::build(g.topology);
        let mut state = GameState::initial(g, &graph);
        let mut steps = Vec::new();
        for step in 0..16u32 {
            if state.is_terminal() {
                break;
            }
            let ai_seed = 10000 + (idx as u32) * 1000 + step * 37;
            let mut rng = Rng::new(ai_seed as u64);
            let res = choose_move(&state, g, &graph, BotTier::ShallowMcts, Some(150), &mut rng);
            let legal_count = state.legal_moves(g, &graph).len;
            state.apply_move(res.best_move, g, &graph, None);
            let hash = state.board_hash(graph.num_nodes);
            steps.push(format!(
                "{{\"step\":{},\"seed\":{},\"legal_count\":{},\"move_code\":{},\"hash\":\"{:016x}\",\"ply\":{},\"scores\":[{},{}],\"captures\":[{},{}]}}",
                step, ai_seed, legal_count, res.best_move.code, hash, state.ply,
                state.scores[0], state.scores[1], state.captures[0], state.captures[1]
            ));
        }
        game_vecs.push(format!("{{\"game_idx\":{},\"id\":\"{}\",\"steps\":[{}]}}", idx, g.id, steps.join(",")));
    }
    println!("{{\"games\":[{}]}}", game_vecs.join(","));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rule_forging::genome::*;

    #[test]
    fn novelty_filter_blocks_classic_clones() {
        let seeds = rule_forging::evolution::initial_seed_population();
        assert_eq!(seeds[0].check_novelty(), Err(NoveltyViolation::HexClone));
        assert_eq!(seeds[1].check_novelty(), Err(NoveltyViolation::OthelloReversiClone));
        assert_eq!(seeds[2].check_novelty(), Err(NoveltyViolation::GomokuConnectNClone));
        for g in &seeds[3..] {
            assert!(g.check_novelty().is_ok(), "Seed {} should pass novelty: {:?}", g.id, g.check_novelty());
        }
    }

    #[test]
    fn pie_rule_swap_preserves_turn_alternation() {
        let seeds = rule_forging::evolution::initial_seed_population();
        let g = &seeds[3]; // G0-04-HEX-CASCADE (pie_rule = true)
        let graph = BoardGraph::build(g.topology);
        let mut s = GameState::initial(g, &graph);
        assert_eq!(s.active_seat(), 0);
        let m0 = s.legal_moves(g, &graph).moves[0];
        s.apply_move(m0, g, &graph, None);
        assert_eq!(s.ply, 1);
        assert_eq!(s.active_seat(), 1);
        let m1_list = s.legal_moves(g, &graph);
        let swap = m1_list.as_slice().iter().copied().find(|m| m.kind() == rule_forging::state::MoveKind::Swap);
        assert!(swap.is_some(), "Swap must be legal on ply 1");
        s.apply_move(swap.unwrap(), g, &graph, None);
        assert!(s.swapped);
        assert_eq!(s.ply, 2);
        assert_eq!(s.active_seat(), 0, "Seat 0 must respond as Color 1 after Seat 1 swaps");
        assert_eq!(s.current_color, 1);
    }
}
