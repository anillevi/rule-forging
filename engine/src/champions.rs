use crate::genome::*;

/// The 3 curated champion games promoted from multi-generation MCTS evolution.
/// Updated automatically after multi-generation evolution & high-sample confirmation.
pub fn champion_genomes() -> [GameGenome; 3] {
    [
        // Slot 0: HexGrid family champion (placeholder until evolution completes)
        GameGenome {
            id: "G0-04-HEX-CASCADE".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::HexGrid { radius: 2, center_void: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::NearOwnOrHome,
            reserve_pieces: 8,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushChain { max_push: 2, pitfall_ko: true },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::Encirclement { target_captures: 5 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // Slot 1: ConcentricRings family champion (placeholder until evolution completes)
        GameGenome {
            id: "G0-08-RING-ORBIT".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::ConcentricRings { rings: 3, spokes: 6, has_hub: true },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::NearOwnOrHome,
            reserve_pieces: 7,
            move_type: MoveType::SlideRay { max_dist: 3 },
            stacking: StackRule::StackUpTo { max_height: 2 },
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::CaptureShockwave,
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 2 },
            win_condition: WinCondition::ResourceThreshold { target_score: 20 },
            secondary_capture_win: 5,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
        // Slot 2: SquareVoidGrid / TriangularNetwork family champion (placeholder until evolution completes)
        GameGenome {
            id: "G0-06-SQ-CHASM-NEXUS".into(),
            generation: 0,
            parent_ids: vec![],
            topology: Topology::SquareVoidGrid { size: 5, void_pattern: VoidPattern::CenterCross, diag_adj: true },
            setup: SetupMode::NexusAndVanguard,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 6,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::PromoteAtFarZone,
            displacement: DisplacementRule::PushOne { pitfall_ko: true },
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::CaptureShockwave,
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::NexusCapture,
            secondary_capture_win: 5,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
    ]
}
