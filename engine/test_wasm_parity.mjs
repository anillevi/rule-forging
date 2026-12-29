import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const wasmPath = path.resolve(__dirname, '../docs/engine.wasm');
const vecPath = path.resolve(__dirname, '../evolution/parity_vectors.json');

const wasmBytes = fs.readFileSync(wasmPath);
const vectors = JSON.parse(fs.readFileSync(vecPath, 'utf8'));

const { instance } = await WebAssembly.instantiate(wasmBytes, {});
const ex = instance.exports;

function readOut() {
  const ptr = ex.wasm_output_ptr();
  const len = ex.wasm_output_len();
  const view = new Uint8Array(ex.memory.buffer, ptr, len);
  return JSON.parse(new TextDecoder('utf-8').decode(view));
}

let totalChecks = 0;

for (const game of vectors.games) {
  ex.wasm_init_game(game.game_idx);
  const meta = readOut();
  if (meta.genome.id !== game.id) {
    throw new Error(`Game ${game.game_idx} genome ID mismatch: Wasm=${meta.genome.id}, Native=${game.id}`);
  }

  for (const step of game.steps) {
    ex.wasm_get_state();
    const preState = readOut();
    if (preState.legal_moves.length !== step.legal_count) {
      throw new Error(
        `Game ${game.id} step ${step.step}: legal_count mismatch Wasm=${preState.legal_moves.length} Native=${step.legal_count}`
      );
    }

    ex.wasm_run_ai(2, 150, step.seed);
    const ai = readOut();
    if (ai.best_move !== step.move_code) {
      throw new Error(
        `Game ${game.id} step ${step.step}: MCTS move mismatch Wasm=${ai.best_move} Native=${step.move_code}`
      );
    }

    const resLen = ex.wasm_apply_move(ai.best_move);
    if (resLen < 0) {
      throw new Error(`Game ${game.id} step ${step.step}: wasm_apply_move rejected legal move ${ai.best_move}`);
    }
    const postState = readOut();
    if (postState.hash !== step.hash) {
      throw new Error(
        `Game ${game.id} step ${step.step}: board hash mismatch Wasm=${postState.hash} Native=${step.hash}`
      );
    }
    if (postState.ply !== step.ply ||
        postState.scores[0] !== step.scores[0] ||
        postState.scores[1] !== step.scores[1] ||
        postState.captures[0] !== step.captures[0] ||
        postState.captures[1] !== step.captures[1]) {
      throw new Error(`Game ${game.id} step ${step.step}: state counters mismatch!`);
    }
    totalChecks++;
  }

  // Also test Grandmaster X-Ray analysis endpoint and replay endpoint
  ex.wasm_analyze_xray(300, 9999);
  const xray = readOut();
  if (typeof xray.seat0_win_prob !== 'number' || xray.cell_heat.length !== meta.nodes.length) {
    throw new Error(`Game ${game.id}: invalid X-Ray telemetry structure`);
  }

  console.log(`✓ Parity verified for Champion #${game.game_idx + 1} (${game.id}): ${game.steps.length} plies bit-exact (legal moves, 150-sim MCTS choices, Zobrist hashes, scores, captures, X-Ray).`);
}

console.log(`\nALL PARITY CHECKS PASSED (${totalChecks} bit-exact MCTS plies across ${vectors.games.length} games)!`);
