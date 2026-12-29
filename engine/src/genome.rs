use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VoidPattern {
    CenterCross,
    CornerNotches,
    TwinPillars,
    ArenaChasm,
}

impl VoidPattern {
    pub fn name(self) -> &'static str {
        match self {
            Self::CenterCross => "CenterCross",
            Self::CornerNotches => "CornerNotches",
            Self::TwinPillars => "TwinPillars",
            Self::ArenaChasm => "ArenaChasm",
        }
    }
    pub fn all() -> &'static [Self] {
        &[Self::CenterCross, Self::CornerNotches, Self::TwinPillars, Self::ArenaChasm]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Topology {
    HexGrid { radius: u8, center_void: bool },
    SquareVoidGrid { size: u8, void_pattern: VoidPattern, diag_adj: bool },
    ConcentricRings { rings: u8, spokes: u8, has_hub: bool },
    TriangularNetwork { layers: u8, cross_chords: bool },
}

impl Topology {
    pub fn family_name(self) -> &'static str {
        match self {
            Self::HexGrid { .. } => "HexGrid",
            Self::SquareVoidGrid { .. } => "SquareVoidGrid",
            Self::ConcentricRings { .. } => "ConcentricRings",
            Self::TriangularNetwork { .. } => "TriangularNetwork",
        }
    }

    pub fn describe(self) -> String {
        match self {
            Self::HexGrid { radius, center_void } => {
                format!("HexGrid(r={}, center_void={})", radius, center_void)
            }
            Self::SquareVoidGrid { size, void_pattern, diag_adj } => {
                format!("SquareVoidGrid({}x{}, {}, diag={})", size, size, void_pattern.name(), diag_adj)
            }
            Self::ConcentricRings { rings, spokes, has_hub } => {
                format!("ConcentricRings({}r x {}s, hub={})", rings, spokes, has_hub)
            }
            Self::TriangularNetwork { layers, cross_chords } => {
                format!("TriangularNetwork(L={}, chords={})", layers, cross_chords)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SetupMode {
    Empty,
    HomeRows,
    InterleavedRing,
    NexusAndVanguard,
}

impl SetupMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::HomeRows => "HomeRows",
            Self::InterleavedRing => "InterleavedRing",
            Self::NexusAndVanguard => "NexusAndVanguard",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacementRule {
    AnyEmpty,
    AdjacentToFriendly,
    NonAdjacentToEnemy,
    NearOwnOrHome,
}

impl PlacementRule {
    pub fn name(self) -> &'static str {
        match self {
            Self::AnyEmpty => "AnyEmpty",
            Self::AdjacentToFriendly => "AdjacentToFriendly",
            Self::NonAdjacentToEnemy => "NonAdjacentToEnemy",
            Self::NearOwnOrHome => "NearOwnOrHome",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoveType {
    None,
    StepOne,
    SlideRay { max_dist: u8 },
    LeapOverOne,
    SlideOrLeap { max_dist: u8 },
}

impl MoveType {
    pub fn describe(self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::StepOne => "StepOne".to_string(),
            Self::SlideRay { max_dist } => format!("SlideRay({})", max_dist),
            Self::LeapOverOne => "LeapOverOne".to_string(),
            Self::SlideOrLeap { max_dist } => format!("SlideOrLeap({})", max_dist),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StackRule {
    None,
    StackUpTo { max_height: u8 },
    PromoteAtFarZone,
}

impl StackRule {
    pub fn describe(self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::StackUpTo { max_height } => format!("StackUpTo({})", max_height),
            Self::PromoteAtFarZone => "PromoteAtFarZone".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DisplacementRule {
    None,
    PushOne { pitfall_ko: bool },
    PushChain { max_push: u8, pitfall_ko: bool },
    PullOnStep,
}

impl DisplacementRule {
    pub fn describe(self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::PushOne { pitfall_ko } => format!("PushOne(ko={})", pitfall_ko),
            Self::PushChain { max_push, pitfall_ko } => format!("PushChain({}, ko={})", max_push, pitfall_ko),
            Self::PullOnStep => "PullOnStep".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptureRule {
    None,
    CustodialSandwich,
    SurroundThreshold { needed_neighbors: u8 },
    LeapCapture,
    DisplacementReplace,
}

impl CaptureRule {
    pub fn describe(self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::CustodialSandwich => "CustodialSandwich".to_string(),
            Self::SurroundThreshold { needed_neighbors } => format!("Surround({})", needed_neighbors),
            Self::LeapCapture => "LeapCapture".to_string(),
            Self::DisplacementReplace => "DisplacementReplace".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChainReaction {
    None,
    OverloadCascade { threshold: u8 },
    CaptureShockwave,
    ConversionRipple,
}

impl ChainReaction {
    pub fn describe(self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::OverloadCascade { threshold } => format!("OverloadCascade({})", threshold),
            Self::CaptureShockwave => "CaptureShockwave".to_string(),
            Self::ConversionRipple => "ConversionRipple".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerritoryRule {
    None,
    SanctuaryControl { pts_per_turn: u8 },
    InfluenceRadiation,
}

impl TerritoryRule {
    pub fn describe(self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::SanctuaryControl { pts_per_turn } => format!("SanctuaryControl(+{}/t)", pts_per_turn),
            Self::InfluenceRadiation => "InfluenceRadiation".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PatternKind {
    TriangleTriad,
    StarFork,
    SanctuaryTriangle,
}

impl PatternKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::TriangleTriad => "TriangleTriad",
            Self::StarFork => "StarFork",
            Self::SanctuaryTriangle => "SanctuaryTriangle",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WinCondition {
    PathConnection,
    Encirclement { target_captures: u8 },
    PatternFormation { pattern: PatternKind },
    NexusCapture,
    ResourceThreshold { target_score: u16 },
    MobilityExhaustion { misere_stalemate_wins: bool },
}

impl WinCondition {
    pub fn family_name(self) -> &'static str {
        match self {
            Self::PathConnection => "PathConnection",
            Self::Encirclement { .. } => "Encirclement",
            Self::PatternFormation { .. } => "PatternFormation",
            Self::NexusCapture => "NexusCapture",
            Self::ResourceThreshold { .. } => "ResourceThreshold",
            Self::MobilityExhaustion { .. } => "MobilityExhaustion",
        }
    }

    pub fn describe(self) -> String {
        match self {
            Self::PathConnection => "PathConnection".to_string(),
            Self::Encirclement { target_captures } => format!("Encirclement(cap={})", target_captures),
            Self::PatternFormation { pattern } => format!("Pattern({})", pattern.name()),
            Self::NexusCapture => "NexusCapture".to_string(),
            Self::ResourceThreshold { target_score } => format!("ResourceThreshold({})", target_score),
            Self::MobilityExhaustion { misere_stalemate_wins } => {
                format!("MobilityExhaustion(misere={})", misere_stalemate_wins)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameGenome {
    pub id: String,
    pub generation: u32,
    pub parent_ids: Vec<String>,
    pub topology: Topology,
    pub setup: SetupMode,
    pub allow_placement: bool,
    pub placement_rule: PlacementRule,
    pub reserve_pieces: u8,
    pub move_type: MoveType,
    pub stacking: StackRule,
    pub displacement: DisplacementRule,
    pub capture: CaptureRule,
    pub chain_reaction: ChainReaction,
    pub territory: TerritoryRule,
    pub win_condition: WinCondition,
    /// Optional secondary capture threshold to add dual-tension & break stalemates cleanly (0 = disabled).
    pub secondary_capture_win: u8,
    pub anti_repetition: bool,
    pub pie_rule: bool,
    pub max_plies: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoveltyViolation {
    GomokuConnectNClone,
    OthelloReversiClone,
    CheckersClone,
    HexClone,
    NimClone,
    InsufficientMechanicalDepth,
    InvalidRuleCombination(String),
}

impl NoveltyViolation {
    pub fn label(&self) -> String {
        match self {
            Self::GomokuConnectNClone => "NoveltyReject:Gomoku/Connect-N-Clone".to_string(),
            Self::OthelloReversiClone => "NoveltyReject:Othello/Reversi-Clone".to_string(),
            Self::CheckersClone => "NoveltyReject:Checkers-Clone".to_string(),
            Self::HexClone => "NoveltyReject:Hex-Clone".to_string(),
            Self::NimClone => "NoveltyReject:Nim-Clone".to_string(),
            Self::InsufficientMechanicalDepth => "NoveltyReject:TooSimple".to_string(),
            Self::InvalidRuleCombination(r) => format!("InvalidCombo:{}", r),
        }
    }
}

impl GameGenome {
    /// Enforce explicit novelty constraints blocking trivial clones of Gomoku/Connect-N,
    /// Othello/Reversi, Checkers, Hex, and Nim, plus structural playability checks.
    pub fn check_novelty(&self) -> Result<(), NoveltyViolation> {
        // 1. Block Nim / removal-only degenerate games
        if !self.allow_placement && self.move_type == MoveType::None {
            return Err(NoveltyViolation::NimClone);
        }
        // 2. Block pure Hex clone: HexGrid + placement-only + PathConnection without displacement/capture/chain/stacking
        if matches!(self.topology, Topology::HexGrid { .. })
            && self.move_type == MoveType::None
            && self.win_condition == WinCondition::PathConnection
            && self.displacement == DisplacementRule::None
            && self.capture == CaptureRule::None
            && self.chain_reaction == ChainReaction::None
            && self.stacking == StackRule::None
        {
            return Err(NoveltyViolation::HexClone);
        }
        // 3. Block Othello/Reversi clone: SquareGrid + placement-only + CustodialSandwich + no movement/push/stacking/territory
        if matches!(self.topology, Topology::SquareVoidGrid { .. })
            && self.move_type == MoveType::None
            && self.capture == CaptureRule::CustodialSandwich
            && self.displacement == DisplacementRule::None
            && self.stacking == StackRule::None
            && self.territory == TerritoryRule::None
        {
            return Err(NoveltyViolation::OthelloReversiClone);
        }
        // 4. Block Checkers clone: SquareGrid + diag + HomeRows + LeapCapture + no placement/displacement/chain/territory
        if matches!(self.topology, Topology::SquareVoidGrid { diag_adj: true, .. })
            && !self.allow_placement
            && self.capture == CaptureRule::LeapCapture
            && self.displacement == DisplacementRule::None
            && self.chain_reaction == ChainReaction::None
            && self.territory == TerritoryRule::None
        {
            return Err(NoveltyViolation::CheckersClone);
        }
        // 5. Block Gomoku / Connect-N clone: SquareGrid + placement-only + pattern without movement/push/capture/chain
        if matches!(self.topology, Topology::SquareVoidGrid { .. })
            && self.move_type == MoveType::None
            && matches!(self.win_condition, WinCondition::PatternFormation { .. })
            && self.displacement == DisplacementRule::None
            && self.capture == CaptureRule::None
            && self.chain_reaction == ChainReaction::None
        {
            return Err(NoveltyViolation::GomokuConnectNClone);
        }

        // Playability invariants
        if self.setup == SetupMode::Empty && !self.allow_placement {
            return Err(NoveltyViolation::InvalidRuleCombination("EmptyBoardNoPlacement".into()));
        }
        if matches!(self.win_condition, WinCondition::NexusCapture)
            && self.setup != SetupMode::NexusAndVanguard
        {
            return Err(NoveltyViolation::InvalidRuleCombination("NexusWinWithoutNexusSetup".into()));
        }
        if matches!(self.win_condition, WinCondition::ResourceThreshold { .. })
            && self.territory == TerritoryRule::None
        {
            return Err(NoveltyViolation::InvalidRuleCombination("ResourceWinWithoutTerritory".into()));
        }
        if matches!(self.win_condition, WinCondition::Encirclement { .. })
            && self.capture == CaptureRule::None
            && !matches!(
                self.displacement,
                DisplacementRule::PushOne { pitfall_ko: true }
                    | DisplacementRule::PushChain { pitfall_ko: true, .. }
            )
        {
            return Err(NoveltyViolation::InvalidRuleCombination("EncirclementWithoutCaptureOrPitfall".into()));
        }
        if self.capture == CaptureRule::LeapCapture
            && !matches!(self.move_type, MoveType::LeapOverOne | MoveType::SlideOrLeap { .. })
        {
            return Err(NoveltyViolation::InvalidRuleCombination("LeapCaptureWithoutLeapMove".into()));
        }
        if matches!(
            self.displacement,
            DisplacementRule::PushOne { .. } | DisplacementRule::PushChain { .. } | DisplacementRule::PullOnStep
        ) && self.move_type == MoveType::None
        {
            return Err(NoveltyViolation::InvalidRuleCombination("DisplacementWithoutMovement".into()));
        }
        if matches!(self.win_condition, WinCondition::PatternFormation { pattern: PatternKind::TriangleTriad })
            && matches!(self.topology, Topology::SquareVoidGrid { diag_adj: false, .. })
        {
            return Err(NoveltyViolation::InvalidRuleCombination("TriangleTriadNeedsTriangles".into()));
        }
        if matches!(self.win_condition, WinCondition::PatternFormation { pattern: PatternKind::TriangleTriad })
            && matches!(self.topology, Topology::ConcentricRings { .. })
        {
            return Err(NoveltyViolation::InvalidRuleCombination("RingsHaveNoTriangles".into()));
        }

        // Minimum mechanical richness: require at least 2 active non-trivial mechanics
        let mut richness = 0;
        if self.allow_placement { richness += 1; }
        if self.move_type != MoveType::None { richness += 1; }
        if self.stacking != StackRule::None { richness += 1; }
        if self.displacement != DisplacementRule::None { richness += 1; }
        if self.capture != CaptureRule::None { richness += 1; }
        if self.chain_reaction != ChainReaction::None { richness += 1; }
        if self.territory != TerritoryRule::None { richness += 1; }
        if richness < 2 {
            return Err(NoveltyViolation::InsufficientMechanicalDepth);
        }
        Ok(())
    }

    /// Structural repair after crossover or mutation so offspring stay playable.
    pub fn repair(&mut self) {
        self.anti_repetition = true;
        if self.setup == SetupMode::Empty && !self.allow_placement {
            self.allow_placement = true;
            self.reserve_pieces = self.reserve_pieces.max(10);
        }
        if matches!(self.win_condition, WinCondition::NexusCapture) {
            self.setup = SetupMode::NexusAndVanguard;
            if self.move_type == MoveType::None {
                self.move_type = MoveType::SlideRay { max_dist: 2 };
            }
        }
        if matches!(self.win_condition, WinCondition::ResourceThreshold { .. })
            && self.territory == TerritoryRule::None
        {
            self.territory = TerritoryRule::SanctuaryControl { pts_per_turn: 2 };
        }
        if matches!(self.win_condition, WinCondition::Encirclement { .. })
            && self.capture == CaptureRule::None
            && !matches!(
                self.displacement,
                DisplacementRule::PushOne { pitfall_ko: true }
                    | DisplacementRule::PushChain { pitfall_ko: true, .. }
            )
        {
            self.capture = CaptureRule::SurroundThreshold { needed_neighbors: 3 };
        }
        if self.capture == CaptureRule::LeapCapture
            && !matches!(self.move_type, MoveType::LeapOverOne | MoveType::SlideOrLeap { .. })
        {
            self.move_type = MoveType::SlideOrLeap { max_dist: 2 };
        }
        if self.displacement != DisplacementRule::None && self.move_type == MoveType::None {
            self.move_type = MoveType::StepOne;
        }
        if matches!(self.win_condition, WinCondition::PatternFormation { pattern: PatternKind::TriangleTriad }) {
            if matches!(self.topology, Topology::SquareVoidGrid { diag_adj: false, .. }) {
                if let Topology::SquareVoidGrid { size, void_pattern, .. } = self.topology {
                    self.topology = Topology::SquareVoidGrid { size, void_pattern, diag_adj: true };
                }
            }
            if matches!(self.topology, Topology::ConcentricRings { .. }) {
                self.win_condition = WinCondition::PatternFormation { pattern: PatternKind::StarFork };
            }
        }
        if self.allow_placement && self.reserve_pieces < 4 {
            self.reserve_pieces = 8;
        }
    }

    /// Genetic operator 1: Parameter and mechanic mutation.
    pub fn mutate(&self, rng: &mut Rng, new_id: String, generation: u32) -> Self {
        let mut child = self.clone();
        child.id = new_id;
        child.generation = generation;
        child.parent_ids = vec![self.id.clone()];

        let roll = rng.next_usize(10);
        match roll {
            0 => {
                // Mutate displacement
                child.displacement = match rng.next_usize(5) {
                    0 => DisplacementRule::None,
                    1 => DisplacementRule::PushOne { pitfall_ko: true },
                    2 => DisplacementRule::PushOne { pitfall_ko: false },
                    3 => DisplacementRule::PushChain { max_push: 2, pitfall_ko: true },
                    _ => DisplacementRule::PullOnStep,
                };
            }
            1 => {
                // Mutate capture rule
                child.capture = match rng.next_usize(5) {
                    0 => CaptureRule::CustodialSandwich,
                    1 => CaptureRule::SurroundThreshold { needed_neighbors: 3 },
                    2 => CaptureRule::SurroundThreshold { needed_neighbors: 2 },
                    3 => CaptureRule::LeapCapture,
                    _ => CaptureRule::DisplacementReplace,
                };
            }
            2 => {
                // Mutate chain reaction
                child.chain_reaction = match rng.next_usize(4) {
                    0 => ChainReaction::None,
                    1 => ChainReaction::OverloadCascade { threshold: 3 },
                    2 => ChainReaction::CaptureShockwave,
                    _ => ChainReaction::ConversionRipple,
                };
            }
            3 => {
                // Mutate movement range / type
                child.move_type = match rng.next_usize(4) {
                    0 => MoveType::StepOne,
                    1 => MoveType::SlideRay { max_dist: if rng.chance(0.5) { 2 } else { 3 } },
                    2 => MoveType::LeapOverOne,
                    _ => MoveType::SlideOrLeap { max_dist: 2 },
                };
            }
            4 => {
                // Mutate stacking / promotion
                child.stacking = match rng.next_usize(4) {
                    0 => StackRule::None,
                    1 => StackRule::StackUpTo { max_height: 2 },
                    2 => StackRule::StackUpTo { max_height: 3 },
                    _ => StackRule::PromoteAtFarZone,
                };
            }
            5 => {
                // Mutate reserve count & placement rule
                child.reserve_pieces = (child.reserve_pieces as i32 + if rng.chance(0.5) { 2 } else { -2 }).clamp(5, 16) as u8;
                child.placement_rule = match rng.next_usize(4) {
                    0 => PlacementRule::AnyEmpty,
                    1 => PlacementRule::AdjacentToFriendly,
                    2 => PlacementRule::NonAdjacentToEnemy,
                    _ => PlacementRule::NearOwnOrHome,
                };
            }
            6 => {
                // Mutate win condition thresholds / secondary win
                match &mut child.win_condition {
                    WinCondition::Encirclement { target_captures } => {
                        *target_captures = (*target_captures as i32 + if rng.chance(0.5) { 1 } else { -1 }).clamp(3, 7) as u8;
                    }
                    WinCondition::ResourceThreshold { target_score } => {
                        *target_score = (*target_score as i32 + if rng.chance(0.5) { 3 } else { -3 }).clamp(12, 28) as u16;
                    }
                    _ => {
                        child.secondary_capture_win = match rng.next_usize(3) {
                            0 => 0,
                            1 => 5,
                            _ => 6,
                        };
                    }
                }
            }
            7 => {
                // Board-size scaling / topology perturbation
                child = child.scale_board(rng, child.id.clone(), generation);
            }
            8 => {
                // Pie-rule toggle
                child.pie_rule = !child.pie_rule;
            }
            _ => {
                // Territory rule tweak
                child.territory = match rng.next_usize(3) {
                    0 => TerritoryRule::None,
                    1 => TerritoryRule::SanctuaryControl { pts_per_turn: if rng.chance(0.5) { 1 } else { 2 } },
                    _ => TerritoryRule::InfluenceRadiation,
                };
            }
        }
        child.repair();
        child
    }

    /// Genetic operator 2: Mechanic crossover between two parent genomes.
    pub fn crossover(a: &Self, b: &Self, rng: &mut Rng, new_id: String, generation: u32) -> Self {
        let mut child = a.clone();
        child.id = new_id;
        child.generation = generation;
        child.parent_ids = vec![a.id.clone(), b.id.clone()];

        if rng.chance(0.5) { child.move_type = b.move_type; }
        if rng.chance(0.5) { child.displacement = b.displacement; }
        if rng.chance(0.5) { child.capture = b.capture; }
        if rng.chance(0.5) { child.chain_reaction = b.chain_reaction; }
        if rng.chance(0.5) { child.stacking = b.stacking; }
        if rng.chance(0.5) { child.territory = b.territory; }
        if rng.chance(0.4) { child.win_condition = b.win_condition; }
        if rng.chance(0.5) { child.pie_rule = b.pie_rule; }
        if rng.chance(0.5) { child.allow_placement = b.allow_placement; child.reserve_pieces = b.reserve_pieces; }
        child.repair();
        child
    }

    /// Genetic operator 3: Board-size scaling & topology variant toggle.
    pub fn scale_board(&self, rng: &mut Rng, new_id: String, generation: u32) -> Self {
        let mut child = self.clone();
        child.id = new_id;
        child.generation = generation;
        child.parent_ids = vec![self.id.clone()];
        child.topology = match self.topology {
            Topology::HexGrid { radius, center_void } => {
                if rng.chance(0.5) {
                    Topology::HexGrid { radius: if radius == 2 { 3 } else { 2 }, center_void }
                } else {
                    Topology::HexGrid { radius, center_void: !center_void }
                }
            }
            Topology::SquareVoidGrid { size, void_pattern, diag_adj } => {
                if rng.chance(0.4) {
                    Topology::SquareVoidGrid { size: if size == 5 { 6 } else { 5 }, void_pattern, diag_adj }
                } else {
                    let pats = VoidPattern::all();
                    let next_p = pats[rng.next_usize(pats.len())];
                    Topology::SquareVoidGrid { size, void_pattern: next_p, diag_adj }
                }
            }
            Topology::ConcentricRings { rings, spokes, has_hub } => {
                if rng.chance(0.5) {
                    Topology::ConcentricRings { rings: if rings == 2 { 3 } else { 2 }, spokes, has_hub }
                } else {
                    Topology::ConcentricRings { rings, spokes: if spokes == 6 { 8 } else { 6 }, has_hub }
                }
            }
            Topology::TriangularNetwork { layers, cross_chords } => {
                if rng.chance(0.5) {
                    Topology::TriangularNetwork { layers: if layers == 2 { 3 } else { 2 }, cross_chords }
                } else {
                    Topology::TriangularNetwork { layers, cross_chords: !cross_chords }
                }
            }
        };
        child.repair();
        child
    }

    /// Genetic operator 4: Pie-rule toggle.
    pub fn toggle_pie_rule(&self, new_id: String, generation: u32) -> Self {
        let mut child = self.clone();
        child.id = new_id;
        child.generation = generation;
        child.parent_ids = vec![self.id.clone()];
        child.pie_rule = !self.pie_rule;
        child
    }

    /// Compact signature string for deduplication & lab logs.
    pub fn signature(&self) -> String {
        format!(
            "{} | {} | place={:?}({}) | move={} | stack={} | disp={} | cap={} | chain={} | terr={} | win={} | pie={}",
            self.topology.describe(),
            self.setup.name(),
            self.allow_placement,
            self.reserve_pieces,
            self.move_type.describe(),
            self.stacking.describe(),
            self.displacement.describe(),
            self.capture.describe(),
            self.chain_reaction.describe(),
            self.territory.describe(),
            self.win_condition.describe(),
            self.pie_rule
        )
    }

    /// Serialize genome to clean JSON string.
    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{\"id\":\"{}\",\"generation\":{},\"parents\":[{}],\"topology\":\"{}\",\"topology_family\":\"{}\",",
                "\"setup\":\"{}\",\"allow_placement\":{},\"placement_rule\":\"{}\",\"reserve_pieces\":{},",
                "\"move_type\":\"{}\",\"stacking\":\"{}\",\"displacement\":\"{}\",\"capture\":\"{}\",",
                "\"chain_reaction\":\"{}\",\"territory\":\"{}\",\"win_condition\":\"{}\",\"win_family\":\"{}\",",
                "\"secondary_capture_win\":{},\"anti_repetition\":{},\"pie_rule\":{},\"max_plies\":{}}}"
            ),
            self.id,
            self.generation,
            self.parent_ids.iter().map(|p| format!("\"{}\"", p)).collect::<Vec<_>>().join(","),
            self.topology.describe(),
            self.topology.family_name(),
            self.setup.name(),
            self.allow_placement,
            self.placement_rule.name(),
            self.reserve_pieces,
            self.move_type.describe(),
            self.stacking.describe(),
            self.displacement.describe(),
            self.capture.describe(),
            self.chain_reaction.describe(),
            self.territory.describe(),
            self.win_condition.describe(),
            self.win_condition.family_name(),
            self.secondary_capture_win,
            self.anti_repetition,
            self.pie_rule,
            self.max_plies
        )
    }
}
