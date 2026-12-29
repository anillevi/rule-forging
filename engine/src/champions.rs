use crate::genome::*;

/// The 3 curated champion games promoted from 9-generation (Gen 0-8) Rust MCTS evolution
/// and confirmed at Stage 3 (460 games each) across 3 distinct topologies and 3 win families:
///   0: TRUSSLINE (G2-03-TRI)        — TriangularNetwork | MobilityExhaustion
///   1: CHASMWELL (G8-02-SQ6-CHASM-5) — SquareVoidGrid    | Encirclement
///   2: HEXCRATER (G3-01-HEX)        — HexGrid           | ResourceThreshold
pub fn champion_genomes() -> [GameGenome; 3] {
    [
        // Champion #1: TRUSSLINE (G2-03-TRI) — Score 156.25
        GameGenome {
            id: "G2-03-TRI".into(),
            generation: 2,
            parent_ids: vec!["G1-02-TRI".into()],
            topology: Topology::TriangularNetwork {
                layers: 3,
                cross_chords: false,
            },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::AdjacentToFriendly,
            reserve_pieces: 10,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::PromoteAtFarZone,
            displacement: DisplacementRule::PullOnStep,
            capture: CaptureRule::CustodialSandwich,
            chain_reaction: ChainReaction::ConversionRipple,
            territory: TerritoryRule::None,
            win_condition: WinCondition::MobilityExhaustion {
                misere_stalemate_wins: false,
            },
            secondary_capture_win: 6,
            anti_repetition: true,
            pie_rule: false,
            max_plies: 96,
        },
        // Champion #2: CHASMWELL (G8-02-SQ6-CHASM-5) — Score 153.24
        GameGenome {
            id: "G8-02-SQ6-CHASM-5".into(),
            generation: 8,
            parent_ids: vec!["G7-07-SQ6-CHASM".into()],
            topology: Topology::SquareVoidGrid {
                size: 6,
                void_pattern: VoidPattern::ArenaChasm,
                diag_adj: true,
            },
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
        // Champion #3: HEXCRATER (G3-01-HEX) — Score 138.90
        GameGenome {
            id: "G3-01-HEX".into(),
            generation: 3,
            parent_ids: vec!["G1-05-HEX".into()],
            topology: Topology::HexGrid {
                radius: 2,
                center_void: true,
            },
            setup: SetupMode::HomeRows,
            allow_placement: true,
            placement_rule: PlacementRule::NearOwnOrHome,
            reserve_pieces: 10,
            move_type: MoveType::SlideRay { max_dist: 2 },
            stacking: StackRule::StackUpTo { max_height: 3 },
            displacement: DisplacementRule::PushOne { pitfall_ko: false },
            capture: CaptureRule::SurroundThreshold { needed_neighbors: 3 },
            chain_reaction: ChainReaction::OverloadCascade { threshold: 3 },
            territory: TerritoryRule::SanctuaryControl { pts_per_turn: 1 },
            win_condition: WinCondition::ResourceThreshold { target_score: 30 },
            secondary_capture_win: 0,
            anti_repetition: true,
            pie_rule: true,
            max_plies: 96,
        },
    ]
}
