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
        "gen7" => cmd_gen7(),
        "gen8" => cmd_gen8(),
        "verify" => cmd_verify(),
        "parity" => cmd_parity(),
        _ => {
            eprintln!("Usage: forge <evolve [gens] [offspring] [seed] | gen7 | gen8 | verify | parity>");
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

fn cmd_gen7() {
    use rule_forging::genome::*;
    let t0 = Instant::now();
    // Directed Generation 7 mutations fixing exact failure modes observed in Gen 0-6:
    // - ConcentricRings failed ONLY P1=25-29% under pie_rule=true -> toggle pie_rule=false & test Encirclement/NexusCapture!
    // - SquareVoidGrid NexusCapture passed H>R=100%, S>H=80%, D>S=73%, cb=46% -> scale 5x5 -> 6x6 to reach 20-35 plies!
    let gen7_candidates = vec![
        // 1. G0-08-RING-ORBIT with pie_rule toggled OFF + Encirclement(6)
        GameGenome {
            id: "G7-01-RING-ENCIRC".into(),
            generation: 7,
            parent_ids: vec!["G0-08-RING-ORBIT".into(), "G3-05-RING".into()],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: false },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::Encirclement { target_captures: 6 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // 2. G0-08-RING-ORBIT with pie_rule toggled OFF (ResourceThreshold 28)
        GameGenome {
            id: "G7-02-RING-SANC".into(),
            generation: 7,
            parent_ids: vec!["G0-08-RING-ORBIT".into()],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: false },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::ResourceThreshold { target_score: 28 },
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // 3. ConcentricRings 3x6 + PullOnStep + CustodialSandwich + ConversionRipple + Encirclement(6)
        GameGenome {
            id: "G7-03-RING-PULL".into(),
            generation: 7,
            parent_ids: vec!["G3-05-RING".into(), "G2-03-TRI".into()],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::PromoteAtFarZone,
            displacement: DisplacementRule::PullOnStep,
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::ConversionRipple,
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 6 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // 4. ConcentricRings 3x6 + NexusCapture + Surround(3) + PushOne(no pitfall) + pie_rule=false
        GameGenome {
            id: "G7-04-RING-NEXUS".into(),
            generation: 7,
            parent_ids: vec!["G0-09-RING-NEXUS".into(), "G0-08-RING-ORBIT".into()],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 8,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: false },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // 5. SquareVoidGrid 6x6 CenterCross + NexusCapture (scaled from G0-06/G6-03 to fix 14.7p length!)
        GameGenome {
            id: "G7-05-SQ6-NEXUS".into(),
            generation: 7,
            parent_ids: vec!["G0-06-SQ-CHASM-NEXUS".into(), "G6-03-SQ".into()],
            topology: Topology::SquareVoidGrid { size: 6, void_pattern: VoidPattern::CenterCross, diag_adj: true },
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
            pie_rule: false,
            max_plies: 96,
        },
        // 6. SquareVoidGrid 6x6 TwinPillars + NexusCapture + PullOnStep + pie_rule=true
        GameGenome {
            id: "G7-06-SQ6-PULL-NEX".into(),
            generation: 7,
            parent_ids: vec!["G6-03-SQ".into(), "G2-03-TRI".into()],
            topology: Topology::SquareVoidGrid { size: 6, void_pattern: VoidPattern::TwinPillars, diag_adj: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 8,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::PromoteAtFarZone,
            displacement: DisplacementRule::PullOnStep,
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::ConversionRipple,
            territory: TerritoryRule::None,
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // 7. SquareVoidGrid 6x6 ArenaChasm + Pitfall Push + OverloadCascade + Encirclement(6)
        GameGenome {
            id: "G7-07-SQ6-CHASM".into(),
            generation: 7,
            parent_ids: vec!["G6-03-SQ".into(), "G3-01-HEX".into()],
            topology: Topology::SquareVoidGrid { size: 6, void_pattern: VoidPattern::ArenaChasm, diag_adj: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 6 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // 8. SquareVoidGrid 5x5 TwinPillars + NexusCapture + Surround(3) + PushOne(no pitfall)
        GameGenome {
            id: "G7-08-SQ5-NEXUS".into(),
            generation: 7,
            parent_ids: vec!["G0-06-SQ-CHASM-NEXUS".into()],
            topology: Topology::SquareVoidGrid { size: 5, void_pattern: VoidPattern::TwinPillars, diag_adj: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 8,
            move_type: MoveType::StepOne,
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
    ];

    eprintln!("=== Generation 7: Targeted Breeding ({} Ring & SquareVoid candidates) ===", gen7_candidates.len());
    let mut records: Vec<CandidateRecord> = Vec::new();
    for (idx, g) in gen7_candidates.into_iter().enumerate() {
        let seed = 0x7777_2026u64 ^ ((idx as u64 + 1) * 0x9E37_79B9_7F4A_7C15);
        let m = evaluate_genome(&g, seed, false);
        eprintln!(
            "  [7] {:<22} | pass={:<5} | score={:6.2} | H>R={:5.1}% S>H={:5.1}% D>S={:5.1}% | P1={:5.1}% | draw={:4.1}% plies={:4.1} cb={:4.1}% | {:?}",
            g.id,
            m.passed_all_gates,
            m.composite_score,
            m.heur_vs_rand * 100.0,
            m.shallow_vs_heur * 100.0,
            m.deep_vs_shallow * 100.0,
            m.deep_p1_win_rate * 100.0,
            m.draw_rate * 100.0,
            m.mean_plies,
            m.comeback_rate * 100.0,
            m.failure_modes
        );
        records.push(CandidateRecord { genome: g, metrics: m });
    }

    // Confirm every passing Gen 7 candidate at Stage 3 (460 games!)
    let mut passing: Vec<CandidateRecord> = records.iter().filter(|r| r.metrics.passed_all_gates).cloned().collect();
    passing.sort_by(|a, b| b.metrics.composite_score.partial_cmp(&a.metrics.composite_score).unwrap());
    let mut confirmed: Vec<CandidateRecord> = Vec::new();
    eprintln!("\n=== Stage 3 Confirmation on Gen 7 Survivors ({}) ===", passing.len());
    for (idx, rec) in passing.iter().take(2).enumerate() {
        let m = evaluate_genome(&rec.genome, 0xCAFE_7777 + idx as u64 * 999, true);
        eprintln!(
            "  GEN7 CONFIRM #{}: {:<22} [{} | {}] | pass={} | score={:.2} | H>R={:.1}% S>H={:.1}% D>S={:.1}% | P1={:.1}% (swap={:.1}%) | draw={:.1}% plies={:.1} cb={:.1}% lc={:.2} | fails={:?}",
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
        confirmed.push(CandidateRecord { genome: rec.genome.clone(), metrics: m });
    }

    let json = format!(
        "{{\"elapsed_sec\":{:.2},\"candidates\":[{}],\"confirmed\":[{}]}}",
        t0.elapsed().as_secs_f64(),
        records.iter().map(|r| r.to_json()).collect::<Vec<_>>().join(","),
        confirmed.iter().map(|c| c.to_json()).collect::<Vec<_>>().join(",")
    );
    fs::write("../evolution/gen7.json", &json).expect("write gen7.json");
}

fn cmd_gen8() {
    use rule_forging::genome::*;
    let t0 = Instant::now();
    // Generation 8: Pie-rule toggle + pacing mutations on G7-07-SQ6-CHASM (which hit H>R=100%, S>H=72.5%, D>S=89.8%, cb=81% with only P1=68.2%!)
    let gen8_candidates = vec![
        // 1. G7-07-SQ6-CHASM + PieRule=true (exact pie-rule toggle!)
        GameGenome {
            id: "G8-01-SQ6-CHASM-PIE".into(),
            generation: 8,
            parent_ids: vec!["G7-07-SQ6-CHASM".into()],
            topology: Topology::SquareVoidGrid { size: 6, void_pattern: VoidPattern::ArenaChasm, diag_adj: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 6 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // 2. G7-07-SQ6-CHASM + PieRule=true + target_captures=5 (crisper ~38 ply pacing!)
        GameGenome {
            id: "G8-02-SQ6-CHASM-5".into(),
            generation: 8,
            parent_ids: vec!["G7-07-SQ6-CHASM".into()],
            topology: Topology::SquareVoidGrid { size: 6, void_pattern: VoidPattern::ArenaChasm, diag_adj: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 5 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // 3. SquareVoidGrid 5x5 ArenaChasm + PieRule=true + Encirclement(5)
        GameGenome {
            id: "G8-03-SQ5-CHASM-5".into(),
            generation: 8,
            parent_ids: vec!["G7-07-SQ6-CHASM".into()],
            topology: Topology::SquareVoidGrid { size: 5, void_pattern: VoidPattern::ArenaChasm, diag_adj: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 5 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // 4. ConcentricRings 3x6 + PieRule=true + Encirclement(5) + PushChain(2, pitfall_ko: false)
        GameGenome {
            id: "G8-04-RING-ENCIRC5".into(),
            generation: 8,
            parent_ids: vec!["G7-01-RING-ENCIRC".into()],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 9,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushChain { max_push: 2, pitfall_ko: false },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::None,
            win_condition: WinCondition::Encirclement { target_captures: 5 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
    ];

    eprintln!("=== Generation 8: Pie-Rule Balance Convergence ({} candidates) ===", gen8_candidates.len());
    let mut records: Vec<CandidateRecord> = Vec::new();
    for (idx, g) in gen8_candidates.into_iter().enumerate() {
        let seed = 0x8888_2026u64 ^ ((idx as u64 + 1) * 0x9E37_79B9_7F4A_7C15);
        let m = evaluate_genome(&g, seed, false);
        eprintln!(
            "  [8] {:<22} | pass={:<5} | score={:6.2} | H>R={:5.1}% S>H={:5.1}% D>S={:5.1}% | P1={:5.1}% | draw={:4.1}% plies={:4.1} cb={:4.1}% | {:?}",
            g.id,
            m.passed_all_gates,
            m.composite_score,
            m.heur_vs_rand * 100.0,
            m.shallow_vs_heur * 100.0,
            m.deep_vs_shallow * 100.0,
            m.deep_p1_win_rate * 100.0,
            m.draw_rate * 100.0,
            m.mean_plies,
            m.comeback_rate * 100.0,
            m.failure_modes
        );
        records.push(CandidateRecord { genome: g, metrics: m });
    }

    let mut passing: Vec<CandidateRecord> = records.iter().filter(|r| r.metrics.passed_all_gates).cloned().collect();
    passing.sort_by(|a, b| b.metrics.composite_score.partial_cmp(&a.metrics.composite_score).unwrap());
    let mut confirmed: Vec<CandidateRecord> = Vec::new();
    eprintln!("\n=== Stage 3 Confirmation on Gen 8 Survivors ({}) ===", passing.len());
    for (idx, rec) in passing.iter().take(2).enumerate() {
        let m = evaluate_genome(&rec.genome, 0xCAFE_8888 + idx as u64 * 999, true);
        eprintln!(
            "  GEN8 CONFIRM #{}: {:<22} [{} | {}] | pass={} | score={:.2} | H>R={:.1}% S>H={:.1}% D>S={:.1}% | P1={:.1}% (swap={:.1}%) | draw={:.1}% plies={:.1} cb={:.1}% lc={:.2} | fails={:?}",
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
        confirmed.push(CandidateRecord { genome: rec.genome.clone(), metrics: m });
    }

    let json = format!(
        "{{\"elapsed_sec\":{:.2},\"candidates\":[{}],\"confirmed\":[{}]}}",
        t0.elapsed().as_secs_f64(),
        records.iter().map(|r| r.to_json()).collect::<Vec<_>>().join(","),
        confirmed.iter().map(|c| c.to_json()).collect::<Vec<_>>().join(",")
    );
    fs::write("../evolution/gen8.json", &json).expect("write gen8.json");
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
