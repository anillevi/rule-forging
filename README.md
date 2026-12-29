# Rule Forging

**Autonomous abstract strategy game inventor, high-speed Rust MCTS self-play balance prover, and zero-build WebAssembly playable arena & AI Observatory.**

Across **9 evolutionary generations (`Gen 0` – `Gen 8`)**, **54 candidate rule genomes**, and **10,312 Rust MCTS self-play games**, Rule Forging autonomously explored composable board topologies, displacement/capture mechanics, chain-reaction triggers, and victory conditions — enforcing explicit novelty constraints (blocking Gomoku/Connect-N, Othello/Reversi, Checkers, Hex, and Nim clones) and 7 strict mathematical survival gates — to discover and verify **3 mechanically distinct abstract strategy games**.

---

## The 3 Surviving Champion Games

Every champion was confirmed via **460-game Stage-3 verification** (up to 1,600 MCTS simulations/move) across 3 different board topologies and 3 different win-condition families:

| Rank | Title | Genome ID | Board Topology | Win Condition Family | H>R (≥80%) | S>H (≥65%) | D>S (≥68%) | Deep P1 (46–54%) | Pie Swap | Draws (<5%) | Mean Plies (18–65) | Comeback (>15%) | Elo Ladder (R→H→S→D) | Score |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| **#1** | [**Trussline**](games/TRUSSLINE.md) | `G2-03-TRI` | 31-Vertex Geodesic Triangular Truss | Mobility Exhaustion (Zugzwang) + 6 Caps | 95.0% | 84.0% | **97.1%** | **49.3%** | Off | 2.9% | 41.9 | **70.6%** | `1000 → 1512 → 1800 → 2409` | **156.25** |
| **#2** | [**Chasmwell**](games/CHASMWELL.md) | `G8-02-SQ6-CHASM-5` | 6×6 Arena Chasm Void Grid (8-way) | Encirclement (First to 5 Captures) | **100.0%** | 82.0% | **89.6%** | **51.1%** | 61.4% | 2.1% | 49.2 | **79.6%** | `1000 → 1676 → 1940 → 2313` | **153.24** |
| **#3** | [**Hexcrater**](games/HEXCRATER.md) | `G3-01-HEX` | 18-Cell Hexagonal Caldera Ring | Resource Threshold (30 Influence) | 97.0% | **94.0%** | **72.5%** | **52.9%** | 62.9% | **0.0%** | 20.6 | **45.0%** | `1000 → 1604 → 2082 → 2250` | **138.90** |

### Game Highlights
- **[Trussline](games/TRUSSLINE.md):** Slide 1–2 steps along a 31-vertex triangular truss while exerting a **magnetic pull** on trailing enemies, dragging them into **custodial sandwich traps** that ignite **Conversion Ripples** and far-rim promotions — naturally balanced (`49.3%`) with no Pie Rule required.
- **[Chasmwell](games/CHASMWELL.md):** Brawl around a sunken 2×2 **Arena Chasm** on a 6×6 board. Shove foes into the void for instant **Pitfall KOs**, surround enemies from 3 directions, and stack height-3 towers to detonate **Overload Cascades** (`17.8` avg lead changes/game!).
- **[Hexcrater](games/HEXCRATER.md):** Contest 4 glowing crater-rim **Sanctuaries** encircling a volcanic void. Displace rivals off scoring hexes, trigger height-3 or Sanctuary-3 Overload pulses, and surge to 30 Influence with a **0.0% draw rate**.

---

## Repository Structure

```text
rule-forging/
├── engine/                     # Zero-dependency Rust genome engine, UCT MCTS solver & wasm32 target
│   ├── src/
│   │   ├── genome.rs           # Composable rule genomes, novelty clone filter, genetic operators
│   │   ├── topology.rs         # HexGrid, SquareVoidGrid, ConcentricRings, TriangularNetwork
│   │   ├── state.rs            # Stack-allocated Copy GameState, positional superko, Pie Rule
│   │   ├── eval.rs             # 4 bot tiers (Random, 1-Ply Heuristic, Shallow 150, Deep 1,500+)
│   │   ├── evolution.rs        # Parallel multi-generation self-play tournament & balance prover
│   │   ├── champions.rs        # Top 3 verified champion genomes compiled into native & Wasm
│   │   ├── wasm_api.rs         # C-ABI WebAssembly FFI bridge for browser Web Worker
│   │   └── main.rs             # CLI: forge evolve | gen7 | gen8 | verify | parity
│   └── test_wasm_parity.mjs    # Bit-exact Native Rust vs compiled engine.wasm parity test suite
├── evolution/                  # Complete raw JSON logs of all 54 tested genomes & parity vectors
│   ├── all_evolution.json
│   ├── results.json
│   ├── gen7.json
│   ├── gen8.json
│   └── parity_vectors.json
├── games/                      # Human rulebooks with MCTS-discovered tactical tips
│   ├── TRUSSLINE.md
│   ├── CHASMWELL.md
│   └── HEXCRATER.md
├── docs/                       # Zero-build static Playable Arena & AI Observatory (GitHub Pages)
│   ├── index.html              # Self-contained bundle (embedded Rust Wasm Worker + SVG + Lab)
│   ├── engine.wasm             # Compiled wasm32-unknown-unknown Rust MCTS binary (172 KB)
│   └── src/                    # Clean HTML/CSS/JS sources bundled by scripts/build_web.py
├── scripts/
│   └── build_web.py            # Reproducible zero-dependency static bundler
└── DESIGN_LAB_LOG.md           # Full empirical ledger of all 54 genomes, lineage & failure modes
```

---

## Interactive Playable Arena & AI Observatory (`docs/index.html`)

Open `docs/index.html` directly (or enable GitHub Pages on `main` → `/docs`) to play all 3 invented games powered by the **exact Rust MCTS engine compiled to WebAssembly** running inside a non-blocking Web Worker:
- **Crisp SVG Boards** tailored to each topology (triangular truss facets, sunken 2×2 Arena Chasm, hexagonal caldera with gilded Sanctuaries) with dual shape+color piece encoding, stack-height layers, and animated shockwave/capture feedback.
- **Learn in 30 Seconds** visual 3-step cards + full native `<dialog>` rulebooks with MCTS tactical tips.
- **Play Modes:** Human vs. AI (all 4 Rust tiers up to 1,500-sim Deep MCTS), 2-Player Pass-and-Play, and AI vs. AI Spectator Mode.
- **Grandmaster X-Ray Toggle:** Live MCTS win-probability bar, board rollout visit heatmap, Principal Variation (PV) ghost arrow & continuation line, and full move-history scrubber.
- **Evolution Lab Tab:** Interactive Gen 0–8 fitness & lineage chart, failure-mode taxonomy, 7-gate Elo proof tables, and filterable ledger of all 54 tested rule genomes.

---

## Reproducing Evolution, Wasm Build & Verification

```bash
# 1. Run unit tests & build native release binary
cd engine
cargo test
cargo build --release

# 2. Compile WebAssembly target (172 KB) and run bit-exact Native vs Wasm parity suite
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/rule_forging.wasm ../docs/engine.wasm
./target/release/forge parity > ../evolution/parity_vectors.json
node test_wasm_parity.mjs

# 3. Re-run multi-generation evolution or Stage-3 verification
./target/release/forge evolve 6 5 20261229
./target/release/forge verify

# 4. Rebuild self-contained docs/index.html
cd ..
python3 scripts/build_web.py
```

Full evolutionary results, failure taxonomy, and all 54 genome metrics are documented in [`DESIGN_LAB_LOG.md`](DESIGN_LAB_LOG.md).
