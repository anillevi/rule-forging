# HEXCRATER — Official Rulebook

> **Genome ID:** `G3-01-HEX` (Generation 3 · Lineage: `G0-04` → `G1-05` → `G3-01`)  
> **Board Topology:** Hexagonal Caldera Ring (`HexGrid`, radius 2 with central abyss void, 18 hex cells, 4 rim Sanctuaries)  
> **Victory Family:** Resource Threshold (First to 30 Influence)  
> **Balance Proof (Stage-3, 460 games):** `97.0%` Heur>Rand · **`94.0%` Shallow>Heur** · `72.5%` Deep>Shallow · **`52.9%` P1 Symmetry** (`62.9%` Pie-Swap rate) · **`0.0%` Draws** · `20.6` Mean Plies · **`45.0%` Comeback Rate** (`4.44` lead changes/game)

---

## 1. Overview
**Hexcrater** is a taut, zero-draw king-of-the-caldera race fought on an 18-cell hexagonal ring encircling a central volcanic void. Four glowing **Sanctuaries** sit on the inner crater rim, radiating Influence points every turn you hold or dominate them. You cannot shove enemies off cliffs — instead, you **displace** rivals off Sanctuaries, stack height-3 towers to trigger **Overload Cascades**, and execute 3-neighbor surrounds to surge to **30 Influence** first!

## 2. Board & Starting Setup
- **Board:** Radius-2 hexagonal grid with the center hex removed (`center_void = true`), leaving **18 hex tiles** arranged in a two-ring caldera.
- **Sanctuaries (4 Golden Rim Nodes):** The four inner-ring crater nodes (`C2`, `C4`, `B3`, `D3` / axial `(±1,0), (0,±1)`) are **Sanctuaries**.
- **Starting Forces:** Each player starts with **4 pieces** on opposite outer arcs (`HomeRows`) and **10 pieces** in reserve.
- **Pie Rule (Swap):** After Amber's opening move (ply 1), Teal may choose **Swap Sides** to assume Amber's position. (No territory points are scored on ply 0 before Teal decides!)

## 3. On Your Turn (Choose One Action)
1. **Deploy (`Place` / `Stack Place`):** Drop a piece from reserve onto an empty hex that is either adjacent to a friendly piece, on one of your home hexes, or directly onto a **Sanctuary** — **OR** stack onto a friendly piece (height `< 3`).
2. **Slide (`Move`):** Slide a piece or stack **1 or 2 hexes** in a straight axial line onto an empty hex.
3. **Merge Stack (`Stack`):** Move a friendly piece onto an adjacent friendly piece (combined height `≤ 3`).
4. **Displace (`Push`):** Push an adjacent enemy piece (of equal or lesser stack height) 1 hex further along the hex axis into an **empty** hex. *(Non-lethal displacement: pieces cannot be pushed off the outer rim or into the center crater by a basic Push — only an Overload Cascade can knock a rim-backed enemy into the void!)*

## 4. Surrounds, Overload Cascades & Influence Scoring
- **3-Neighbor Surround:** Any enemy hex touched by **3 or more friendly pieces** is damaged (`+1` Influence & sheds 1 height if stacked; `+2` Influence & captured if height 1).
- **Overload Cascade (Height-3 OR Sanctuary-3 Trigger):** Your active piece triggers an **Overload Pulse** if it reaches **height 3** OR sits on a **Sanctuary with 3+ friendly neighbors**!
  - Its stack drops to 1 and blasts adjacent enemies 1 hex outward — knocking crater-backed foes into the abyss (`+2` Influence KO!) or flipping pinned height-1 enemies to your side (chaining up to 3 waves!).
- **End-of-Turn Sanctuary Influence (Ply ≥ 1):** At the end of your turn, score:
  - **`+1` Influence** for every Sanctuary hex you **occupy**.
  - **`+1` Influence** for every *empty* Sanctuary hex where you have `≥ 2` adjacent pieces and strictly more adjacent pieces than your opponent.
- **Anti-Repetition (Superko):** Pure non-capturing slides cannot repeat a recent board position.

## 5. How to Win
- **Resource Threshold Victory:** Be the first player to reach **30 Influence** (or leave your opponent with zero legal moves). Hexcrater achieved a **`0.0%` draw rate** across all 920 verification games!

## 6. Tactical Tips Discovered from Deep MCTS Self-Play
*Extracted from 3,000-simulation opening analysis and 920 confirmation games:*
1. **Claim Sanctuary Tempos Early (`E3`, `B3`, `D3`):** Because `NearOwnOrHome` allows deploying directly onto unoccupied Sanctuaries, Deep MCTS prioritizes contesting inner-rim positions immediately (`57.8%–58.7%` opening evaluation) while keeping Pie-Swap counterplay in mind.
2. **Double-Value Displacement:** Pushing an enemy off a Sanctuary does not kill them, yet it creates a massive **+2 Influence swing per turn** (+1 for you occupying the Sanctuary, −1 denied to them) while often positioning them for a 3-neighbor surround next turn!
3. **Sanctuary-Cluster Overloads:** Remember that a Sanctuary piece with **3 friendly neighbors** detonates an Overload Cascade *even at height 1*! Building a 3-piece crescent around an inner crater Sanctuary turns it into a repeatable shockwave turret.
4. **Exploit Height-2 Anchors on Sanctuaries:** A height-2 stack sitting on a Sanctuary cannot be shoved off by a height-1 enemy and survives a single 3-neighbor surround — forcing your opponent to invest two moves or a stack of their own to dislodge your point engine.
