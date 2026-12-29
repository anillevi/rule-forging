# CHASMWELL — Official Rulebook

> **Genome ID:** `G8-02-SQ6-CHASM-5` (Generation 8 · Lineage: `G0-06` → `G6-03` → `G7-07` → `G8-02`)  
> **Board Topology:** 6×6 Arena Chasm Void Grid (`SquareVoidGrid`, 32 playable tiles + central 2×2 abyss, 8-way adjacency)  
> **Victory Family:** Encirclement (First to 5 Captures)  
> **Balance Proof (Stage-3, 460 games):** **`100.0%` Heur>Rand** · `82.0%` Shallow>Heur · **`89.6%` Deep>Shallow** · **`51.1%` P1 Symmetry** (`61.4%` Pie-Swap rate) · `2.1%` Draws · `49.2` Mean Plies · **`79.6%` Comeback Rate** (`17.81` lead changes/game)

---

## 1. Overview
**Chasmwell** is an explosive territorial brawl fought around a gaping **2×2 central void** on an 8-way 6×6 stone arena. Players deploy reinforcements, **shove** enemy stones straight into the central chasm or off the outer cliffs for instant **Pitfall KOs**, surround foes from 3 sides, and stack pieces to height 3 to detonate **Overload Cascades** that blast adjacent enemies across the arena.

## 2. Board & Starting Setup
- **Board:** 6×6 grid with the 4 center squares (`C3, D3, C4, D4`) carved out into a bottomless **Arena Chasm** (32 playable tiles; orthogonal and diagonal rays all active).
- **Starting Forces:** Each player starts with **4 pieces** along opposite back rows (`HomeRows`) and **9 pieces** in reserve.
- **Pie Rule (Swap):** After Amber (P1) makes the opening move (ply 1), Teal (P2) may choose **Swap Sides** instead of moving, claiming Amber's opening position while Amber responds as Teal. (In Deep MCTS play, Teal swaps `61.4%` of the time, locking match fairness to **`51.1% / 48.9%`**!)

## 3. On Your Turn (Choose One Action)
1. **Deploy (`Place` / `Stack Place`):** Place a piece from reserve onto an empty cell adjacent to a friendly piece, **OR** drop it onto an existing friendly piece (height `< 3`) to raise a stack!
2. **Slide (`Move`):** Slide a piece or stack **1 or 2 steps** orthogonally or diagonally onto an empty tile.
3. **Merge Stack (`Stack`):** Move a piece onto an adjacent friendly piece (combined height `≤ 3`). Taller stacks have greater push power and absorb surround hits by shedding 1 height!
4. **Shove (`Push`):** Move into an enemy piece of equal or lesser stack height along a ray to **push** it 1 tile further along that same ray.
   - **Pitfall KO:** If the pushed enemy is forced off the outer edge **or into the central 2×2 Arena Chasm**, it is **immediately eliminated (`+1` capture)**!

## 4. Surround Captures & Overload Cascades
- **3-Neighbor Surround:** At the end of your move, any enemy piece touched by **3 or more friendly pieces** (orthogonally or diagonally) is crushed!
  - Height-1 pieces are captured (`+1` capture).
  - Height-2 stacks shed 1 height layer instead of dying immediately.
- **Overload Cascade (Height-3 Detonation):** Whenever your active piece reaches **stack height 3**, it immediately **Overloads**! Its height drops back to 1 and fires a shockwave across all 8 surrounding rays:
  - Adjacent enemies with an empty square behind them are **blasted 1 tile away**.
  - Adjacent enemies backed against the **Arena Chasm or board rim** suffer an instant **Overload Pitfall KO (`+1` capture)**!
  - Height-1 enemies pinned against another piece **flip to your color** — and can chain up to **3 cascade waves**!
- **Anti-Repetition (Superko):** Pure non-capturing slides cannot repeat a recent board position.

## 5. How to Win
- **Encirclement Victory:** Be the first player to score **5 captures** (via Pitfall KOs, 3-neighbor Surrounds, or Overload Cascade KOs), or reduce your opponent to `≤ 1` piece with empty reserves, or leave them with zero legal moves.

## 6. Tactical Tips Discovered from Deep MCTS Self-Play
*Extracted from 3,000-simulation opening analysis and 920 confirmation games:*
1. **Balanced Opening Discipline (`E2`, `E1`, `D1→E2`):** Because of the Pie Rule, Deep MCTS deliberately plays balanced flank openings (`53.9%–55.1%` eval) rather than over-committing into a forcing center line that P2 would immediately Swap!
2. **Weaponize the Chasm Rim:** The 12 tiles bordering the central 2×2 Chasm are the most dangerous real estate in the game — every enemy standing next to the abyss can be knocked in along *multiple* diagonal or orthogonal angles.
3. **Weaponize Height-2 Threat vs. Height-3 Detonation:** Parking a height-2 stack next to two enemies threatens an immediate **Stack-Place Overload** on the next turn without even needing to move! Opponents must either shove your height-2 tower away or surround it to peel off a layer.
4. **Never Concede Early (`79.6%` Comeback Rate):** Because a single Overload Cascade can convert pinned pieces and score a double Pitfall KO in one turn, Chasmwell averages **17.8 lead changes per game** — trailing `1–3` in captures is completely winnable with a well-timed central detonation!
