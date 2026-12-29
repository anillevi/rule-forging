# TRUSSLINE — Official Rulebook

> **Genome ID:** `G2-03-TRI` (Generation 2 · Parent: `G1-02-TRI` ← `G0-11-TRI-ZUGZWANG`)  
> **Board Topology:** Geodesic Triangular Planar Truss (`TriangularNetwork`, 3 layers, 31 vertices)  
> **Victory Family:** Mobility Exhaustion (Zugzwang) + 6-Capture Threshold  
> **Balance Proof (Stage-3, 460 games):** `95.0%` Heur>Rand · `84.0%` Shallow>Heur · **`97.1%` Deep>Shallow** · **`49.3%` P1 Symmetry** (no Pie Rule needed!) · `2.9%` Draws · `41.9` Mean Plies · **`70.6%` Comeback Rate** (`6.99` lead changes/game)

---

## 1. Overview
**Trussline** is a razor-sharp tactical duel fought across a 31-vertex geodesic triangular web. Every step along a truss line exerts a **magnetic pull** on any enemy stone left directly behind you, dragging foes into **custodial pincer traps** that trigger **conversion ripples** turning adjacent guards to your side. Pieces reaching the opponent's far rim promote into long-striding **Crowned** champions.

## 2. Board & Starting Setup
- **Board:** 31 interconnected vertices forming equilateral triangular facets along 6 axial truss lines.
- **Starting Forces:** Each player begins with **4 pieces** arranged symmetrically on their opposite home corners (`HomeRows`) and **10 pieces** in reserve.
- **Turn Order:** Amber (P1) moves first, then players alternate. No Pie Rule is required — MCTS self-play proved natural `49.3% / 50.7%` symmetry.

## 3. On Your Turn (Choose One Action)
1. **Deploy from Reserve (`Place`):** Place a new height-1 piece onto any empty vertex **adjacent to at least one friendly piece** (if you have zero pieces on the board, any empty vertex is legal).
2. **Slide & Magnetic Pull (`Move`):** Slide one of your pieces **1 or 2 steps** in a straight line along any truss axis onto an empty vertex (Crowned pieces may slide up to **3 steps**!).
   - **Magnetic Pull:** Immediately upon stepping away from your origin vertex `from`, look 1 step behind `from` along the exact opposite axis. If an enemy piece of equal or lesser power sits there, it is **pulled 1 step forward** into `from`!

## 4. Captures, Ripples & Promotion
- **Custodial Sandwich Capture:** After placing or sliding to vertex `to`, check all 6 axial rays outward from `to`. Any enemy piece directly between `to` and another friendly piece one step further along that ray is **sandwiched**!
  - Normal pieces (height 1) are **captured** and removed (`+1` capture).
  - Crowned pieces (height 2) shed 1 layer of armor instead of vanishing immediately.
- **Conversion Ripple (Chain Reaction):** Whenever you make a capture on your turn, the first enemy piece adjacent to the capture site that also touches at least one friendly piece immediately **flips to your color**!
- **Far-Zone Promotion:** Finishing a move on the opponent's far rim crowns your piece (`height 2`, `+1` slide range, immune to being pulled by height-1 stones).
- **Anti-Repetition (Superko):** You may not make a non-capturing slide that recreates a recent board position.

## 5. How to Win
You win immediately if:
1. **Zugzwang / Mobility Exhaustion:** Your opponent begins their turn with **zero legal moves**; **OR**
2. **Tactical Attrition:** You reach **6 captures** first.

## 6. Tactical Tips Discovered from Deep MCTS Self-Play
*Extracted from 3,000-simulation opening analysis and 920 confirmation games:*
1. **Expand the Flank Anchors First (`T26`, `T15`, `T3`):** Deep MCTS strongly prefers deploying reserves outward along flanking anchor nodes (`56.4%–58.0%` opening score) rather than rushing straight into the center, because `AdjacentToFriendly` placement rewards a wide scaffolding network that creates multiple simultaneous custodial vectors.
2. **Pull-Into-Pincer Forks:** Never move a piece *away* from an enemy without checking the square behind you — MCTS frequently uses a seemingly retreating 1-step slide to **magnetically drag** an enemy directly between two waiting allies, triggering both a capture AND a Conversion Ripple in one move.
3. **Guard Against Conversion Ripple Cascades:** Because a single capture flips an adjacent enemy touching your stones, leaving two defenders clustered next to a vulnerable pawn invites a 2-piece swing (which drives Trussline's massive **70.6% comeback rate**!).
4. **Race One Scout to Crown:** Promoting a single Crowned piece (`slide 3`, power `3`) makes it un-pullable by standard enemy stones and lets it threaten custodial sandwiches across the entire truss.
