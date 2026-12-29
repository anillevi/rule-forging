(() => {
  'use strict';

  // =========================================================================
  // 1. CURATED METADATA & "LEARN IN 30 SECONDS" VISUAL RULE CARDS
  // =========================================================================
  const GAMES_INFO = [
    {
      idx: 0,
      title: 'Trussline',
      genomeId: 'G2-03-TRI',
      subtitle: 'Geodesic Triangular Truss · Magnetic Pull & Zugzwang',
      winGoal: 'Immobilize opponent (0 legal moves) OR reach 6 captures.',
      quickRules: [
        {
          icon: 'pull',
          title: 'Slide 1–2 & Magnetic Pull',
          desc: 'Slide along any truss line. Stepping away from an enemy directly behind you drags them 1 step into your vacated vertex!'
        },
        {
          icon: 'sandwich',
          title: 'Sandwich + Conversion Ripple',
          desc: 'Flank an enemy between two allies on a line to capture it — and flip 1 adjacent enemy touching your stones!'
        },
        {
          icon: 'crown',
          title: 'Crown & Zugzwang Win',
          desc: 'Reach the far rim to promote (slide 3, armored). Win by 6 captures or leaving your rival with zero legal moves.'
        }
      ],
      rulebookHtml: `
        <p><strong>Trussline</strong> (<code>G2-03-TRI</code>, Gen 2, Score <strong>156.25</strong>) is fought across a 31-vertex geodesic triangular web with natural <strong>49.3% / 50.7%</strong> P1/P2 symmetry (no Pie Rule needed) and <strong>97.1%</strong> Deep-over-Shallow MCTS depth.</p>
        <h2>Actions on Your Turn</h2>
        <ul>
          <li><strong>Deploy Reserve (10 pieces):</strong> Place a new piece on any empty vertex adjacent to a friendly piece.</li>
          <li><strong>Slide &amp; Magnetic Pull:</strong> Slide a piece 1–2 steps (3 if Crowned) along a straight axis. Any equal/weaker enemy sitting 1 step directly behind your origin is magnetically pulled into the vacated node.</li>
        </ul>
        <h2>Captures, Ripples &amp; Promotion</h2>
        <ul>
          <li><strong>Custodial Sandwich:</strong> Flanking an enemy on opposite sides of any axis captures it (Crowned pieces lose 1 layer first).</li>
          <li><strong>Conversion Ripple:</strong> Whenever you score a capture, one adjacent enemy also touching a friendly stone flips to your color!</li>
          <li><strong>Far-Rim Promotion:</strong> Reaching the opponent's rim crowns your piece (height 2, slide range 3, immune to height-1 pulls).</li>
        </ul>
        <h2>Winning &amp; MCTS Grandmaster Tips</h2>
        <ul>
          <li><strong>Victory:</strong> First to <strong>6 captures</strong>, or leave your opponent with <strong>zero legal moves</strong> (positional superko prevents looping).</li>
          <li><strong>MCTS Tip #1:</strong> Deploy outward along flank anchors (<code>T26</code>, <code>T15</code>, <code>T3</code>) first to widen your placement network and multiply custodial axes.</li>
          <li><strong>MCTS Tip #2:</strong> Look for retreating <em>Pull-Into-Pincer</em> forks that drag a defender between two allies, triggering both a capture and a Conversion Ripple on the same turn.</li>
        </ul>
      `
    },
    {
      idx: 1,
      title: 'Chasmwell',
      genomeId: 'G8-02-SQ6-CHASM-5',
      subtitle: '6×6 Arena Chasm · Pitfall Push & Overload Cascades',
      winGoal: 'First to 5 captures (Pitfall KO, 3-Surround, or Overload Cascade).',
      quickRules: [
        {
          icon: 'pitfall',
          title: 'Shove Into the Arena Chasm',
          desc: 'Push any equal/shorter enemy 1 tile along an 8-way ray. Knocking foes into the central 2×2 chasm or off the rim scores an instant Pitfall KO!'
        },
        {
          icon: 'overload',
          title: 'Stack to 3 → Overload Blast',
          desc: 'Stack pieces up to height 3 (click a selected piece again or press Stack +1). Reaching height 3 detonates, blasting adjacent foes outward & flipping pinned enemies!'
        },
        {
          icon: 'surround',
          title: '3-Surround & Pie Rule',
          desc: 'Touch an enemy with 3 friendly stones to crush it. First to 5 captures wins. On Ply 1, Teal may invoke Swap Sides.'
        }
      ],
      rulebookHtml: `
        <p><strong>Chasmwell</strong> (<code>G8-02-SQ6-CHASM-5</code>, Gen 8, Score <strong>153.24</strong>) is an 8-way arena brawl around a sunken 2×2 central abyss with <strong>100%</strong> H&gt;R, <strong>89.6%</strong> D&gt;S, <strong>51.1%</strong> Pie-balanced symmetry, and a dramatic <strong>79.6%</strong> comeback rate.</p>
        <h2>Actions on Your Turn</h2>
        <ul>
          <li><strong>Deploy / Stack Reserve (9 pieces):</strong> Drop a piece adjacent to a friendly piece, OR stack directly onto a friendly piece (click a selected friendly piece a second time or press <em>Stack +1</em>).</li>
          <li><strong>Slide &amp; Merge:</strong> Slide 1–2 tiles orthogonally or diagonally, or step onto an adjacent friendly piece to merge stacks (up to height 3).</li>
          <li><strong>Pitfall Push:</strong> Move into an adjacent enemy of equal or lesser stack height to shove it 1 tile along the ray. Pushing it off the rim or into the <strong>central 2×2 Chasm</strong> eliminates it immediately (+1 capture)!</li>
        </ul>
        <h2>Overload Cascades &amp; 3-Neighbor Surround</h2>
        <ul>
          <li><strong>Overload Cascade:</strong> Hitting stack height 3 immediately drops the stack back to 1 and blasts all adjacent enemies 1 tile away — knocking chasm/edge-backed enemies to their doom and flipping pinned height-1 enemies (chaining up to 3 waves!).</li>
          <li><strong>3-Neighbor Surround:</strong> Any enemy touched by 3+ friendly stones is captured (height-2 stacks shed 1 layer).</li>
        </ul>
        <h2>Winning &amp; MCTS Grandmaster Tips</h2>
        <ul>
          <li><strong>Victory:</strong> First to <strong>5 captures</strong> (or immobilize opponent). On Ply 1, P2 may <strong>Swap Sides</strong>.</li>
          <li><strong>MCTS Tip #1:</strong> Guard the 12 chasm-rim tiles — every tile bordering the central void is vulnerable to Pitfall KOs from multiple diagonal vectors.</li>
          <li><strong>MCTS Tip #2:</strong> Park a height-2 stack next to two enemies to threaten an instant Reserve Stack-Overload detonation next turn!</li>
        </ul>
      `
    },
    {
      idx: 2,
      title: 'Hexcrater',
      genomeId: 'G3-01-HEX',
      subtitle: 'Hexagonal Caldera · Sanctuary Influence & Surrounds',
      winGoal: 'First to 30 Influence points (Sanctuaries, Captures & Overloads).',
      quickRules: [
        {
          icon: 'sanc',
          title: 'Hold the 4 Rim Sanctuaries',
          desc: 'Score +1 Influence at the end of every turn for each golden crater Sanctuary you occupy (or dominate with 2+ adjacent allies). First to 30 wins!'
        },
        {
          icon: 'push',
          title: 'Tactical Shove & 3-Surround',
          desc: 'Basic Push shoves enemies off Sanctuaries into empty hexes (non-lethal). Surround any enemy with 3 allies for +2 Influence (+1 vs stacked).'
        },
        {
          icon: 'overload',
          title: 'Stack-3 OR Sanctuary-3 Overload',
          desc: 'Reach height 3 OR hold a Sanctuary with 3 friendly neighbors to unleash a shockwave that knocks crater-backed enemies into the abyss!'
        }
      ],
      rulebookHtml: `
        <p><strong>Hexcrater</strong> (<code>G3-01-HEX</code>, Gen 3, Score <strong>138.90</strong>) is a crisp, zero-draw (<strong>0.0% draws</strong> across 920 games!) caldera-rim influence race with <strong>94.0%</strong> Shallow&gt;Heur, <strong>72.5%</strong> Deep&gt;Shallow, and <strong>52.9%</strong> Pie-balanced symmetry.</p>
        <h2>Actions on Your Turn</h2>
        <ul>
          <li><strong>Deploy / Stack Reserve (10 pieces):</strong> Place on any empty hex adjacent to a friendly piece, on your home arc, or directly onto a glowing <strong>Sanctuary</strong> — OR stack onto a friendly piece (height &lt; 3).</li>
          <li><strong>Slide &amp; Tactical Push:</strong> Slide 1–2 hexes along an axis, merge stacks, or push an equal/shorter enemy 1 hex into an empty cell (dislodging them off Sanctuaries!).</li>
        </ul>
        <h2>Influence Engine &amp; Overload Cascades</h2>
        <ul>
          <li><strong>End-of-Turn Influence (Ply ≥ 1):</strong> Gain <strong>+1 Influence</strong> for each Sanctuary you occupy, and <strong>+1</strong> for each empty Sanctuary where you have ≥ 2 adjacent pieces and strictly more than your opponent.</li>
          <li><strong>Overload Cascade:</strong> Reaching stack height 3 — <em>OR</em> holding a Sanctuary with 3+ friendly neighbors — triggers an Overload shockwave that can knock rim/crater-backed foes into the void (+2 Influence KO!) and flip pinned pieces.</li>
        </ul>
        <h2>Winning &amp; MCTS Grandmaster Tips</h2>
        <ul>
          <li><strong>Victory:</strong> First player to reach <strong>30 Influence</strong>. On Ply 1, Teal may invoke <strong>Swap Sides</strong> (no Sanctuary points are awarded on ply 0).</li>
          <li><strong>MCTS Tip #1:</strong> A height-2 stack parked on a Sanctuary cannot be pushed off by height-1 pieces and resists a single 3-surround, turning it into a durable point engine.</li>
          <li><strong>MCTS Tip #2:</strong> Shoving an enemy off a Sanctuary creates an immediate +2 Influence per-turn swing while setting up 3-neighbor surround traps!</li>
        </ul>
      `
    }
  ];

  // =========================================================================
  // 2. EMBEDDED RUST WASM WORKER CLIENT (WITH AUTOMATIC MAIN-THREAD FALLBACK)
  // =========================================================================
  function b64ToBytes(b64) {
    const bin = atob(b64);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  }

  const WORKER_SOURCE = `
    let ex = null;
    const dec = new TextDecoder('utf-8');
    function readOut() {
      const ptr = ex.wasm_output_ptr();
      const len = ex.wasm_output_len();
      return JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer, ptr, len)));
    }
    self.onmessage = async (e) => {
      const { id, cmd, payload } = e.data;
      try {
        if (cmd === 'boot') {
          const { instance } = await WebAssembly.instantiate(payload.bytes, {});
          ex = instance.exports;
          self.postMessage({ id, ok: true, data: { booted: true } });
          return;
        }
        if (!ex) throw new Error('Wasm engine not booted');
        if (cmd === 'init') {
          ex.wasm_init_game(payload.gameIdx);
          const meta = readOut();
          ex.wasm_get_state();
          const state = readOut();
          self.postMessage({ id, ok: true, data: { meta, state } });
        } else if (cmd === 'apply') {
          const rc = ex.wasm_apply_move(payload.code);
          if (rc < 0) throw new Error('Illegal move code: ' + payload.code);
          self.postMessage({ id, ok: true, data: readOut() });
        } else if (cmd === 'replay') {
          const arr = payload.codes || [];
          const ptr = arr.length ? ex.wasm_alloc_u32(arr.length) : 0;
          if (arr.length) {
            new Uint32Array(ex.memory.buffer, ptr, arr.length).set(arr);
          }
          ex.wasm_replay_moves(ptr, arr.length);
          const st = readOut();
          if (arr.length) ex.wasm_free_u32(ptr, arr.length);
          self.postMessage({ id, ok: true, data: st });
        } else if (cmd === 'ai') {
          ex.wasm_run_ai(payload.tier, payload.sims, payload.seed);
          self.postMessage({ id, ok: true, data: readOut() });
        } else if (cmd === 'xray') {
          ex.wasm_analyze_xray(payload.sims, payload.seed);
          self.postMessage({ id, ok: true, data: readOut() });
        }
      } catch (err) {
        self.postMessage({ id, ok: false, error: String(err && err.message ? err.message : err) });
      }
    };
  `;

  class WasmEngineClient {
    constructor() {
      this.worker = null;
      this.fallbackEx = null;
      this.nextId = 1;
      this.pending = new Map();
      this.modeLabel = 'Wasm Worker';
    }

    async boot() {
      const bytes = b64ToBytes(window.__ENGINE_WASM_B64__);
      try {
        const blob = new Blob([WORKER_SOURCE], { type: 'application/javascript' });
        const url = URL.createObjectURL(blob);
        this.worker = new Worker(url);
        this.worker.onmessage = (e) => {
          const { id, ok, data, error } = e.data;
          const p = this.pending.get(id);
          if (!p) return;
          this.pending.delete(id);
          if (ok) p.resolve(data);
          else p.reject(new Error(error));
        };
        this.worker.onerror = (err) => {
          console.error('Wasm worker error:', err);
        };
        await this.call('boot', { bytes });
        URL.revokeObjectURL(url);
        this.modeLabel = 'Rust Wasm Worker';
      } catch (_workerErr) {
        // Graceful fallback to direct main-thread Wasm if Blob Worker is blocked by CSP
        const { instance } = await WebAssembly.instantiate(bytes, {});
        this.fallbackEx = instance.exports;
        this.worker = null;
        this.modeLabel = 'Rust Wasm';
      }
    }

    call(cmd, payload = {}) {
      if (this.worker) {
        const id = this.nextId++;
        return new Promise((resolve, reject) => {
          this.pending.set(id, { resolve, reject });
          this.worker.postMessage({ id, cmd, payload });
        });
      }
      // Main-thread fallback with yielding so UI paints smoothly
      return new Promise((resolve, reject) => {
        setTimeout(() => {
          try {
            const ex = this.fallbackEx;
            const dec = new TextDecoder('utf-8');
            const readOut = () => JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer, ex.wasm_output_ptr(), ex.wasm_output_len())));
            if (cmd === 'init') {
              ex.wasm_init_game(payload.gameIdx);
              const meta = readOut();
              ex.wasm_get_state();
              resolve({ meta, state: readOut() });
            } else if (cmd === 'apply') {
              const rc = ex.wasm_apply_move(payload.code);
              if (rc < 0) throw new Error('Illegal move');
              resolve(readOut());
            } else if (cmd === 'replay') {
              const arr = payload.codes || [];
              const ptr = arr.length ? ex.wasm_alloc_u32(arr.length) : 0;
              if (arr.length) new Uint32Array(ex.memory.buffer, ptr, arr.length).set(arr);
              ex.wasm_replay_moves(ptr, arr.length);
              const st = readOut();
              if (arr.length) ex.wasm_free_u32(ptr, arr.length);
              resolve(st);
            } else if (cmd === 'ai') {
              ex.wasm_run_ai(payload.tier, payload.sims, payload.seed);
              resolve(readOut());
            } else if (cmd === 'xray') {
              ex.wasm_analyze_xray(payload.sims, payload.seed);
              resolve(readOut());
            }
          } catch (e) {
            reject(e);
          }
        }, 4);
      });
    }
  }

  // =========================================================================
  // 3. APPLICATION STATE
  // =========================================================================
  const engine = new WasmEngineClient();
  const app = {
    gameIdx: 0,
    meta: null,
    state: null,
    mode: 'hvai',      // 'hvai' | 'hvh' | 'aivai'
    humanSeat: 0,      // 0 = P1 Amber, 1 = P2 Teal
    aiTierP1: 3,       // 0..3
    aiTierP2: 2,       // 0..3
    xrayEnabled: true,
    xrayData: null,
    selectedNode: null,
    moveHistory: [],   // [{ code, label, kind, seat, color }]
    viewPly: 0,
    busy: false,
    spectateRunning: false,
    spectateTimer: null,
    requestToken: 0,
    seedCounter: 1001,
    labFilter: 'all',
  };

  // DOM helpers
  const $ = (id) => document.getElementById(id);
  const SVG_NS = 'http://www.w3.org/2000/svg';
  function svgEl(tag, attrs = {}) {
    const el = document.createElementNS(SVG_NS, tag);
    for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, String(v));
    return el;
  }

  function nextSeed() {
    app.seedCounter = (app.seedCounter * 1664525 + 1013904223) >>> 0;
    return app.seedCounter || 42;
  }

  function setEngineBusy(busy, label) {
    app.busy = busy;
    $('engine-dot').classList.toggle('busy', busy);
    $('engine-status-text').textContent = label || (busy ? 'Thinking…' : engine.modeLabel);
  }

  // =========================================================================
  // 4. GAME LIFECYCLE & MOVE EXECUTION
  // =========================================================================
  async function loadGame(idx) {
    stopSpectator();
    app.requestToken++;
    app.gameIdx = idx;
    app.selectedNode = null;
    app.moveHistory = [];
    app.viewPly = 0;
    app.xrayData = null;

    document.querySelectorAll('.game-card-btn').forEach((btn) => {
      btn.setAttribute('aria-pressed', String(Number(btn.dataset.game) === idx));
    });

    const info = GAMES_INFO[idx];
    $('genome-id-badge').textContent = info.genomeId;
    renderQuickRules(info);

    setEngineBusy(true, 'Loading Wasm…');
    const { meta, state } = await engine.call('init', { gameIdx: idx });
    app.meta = meta;
    app.state = state;
    setEngineBusy(false);

    renderAll();
    await refreshXrayIfEnabled();
    maybeTriggerAiTurn();
  }

  function formatMoveLabel(mv) {
    if (!app.meta) return '';
    if (mv.kind === 'swap') return 'SWAP';
    const toLbl = mv.to >= 0 ? app.meta.nodes[mv.to].label : '';
    const fromLbl = mv.from >= 0 ? app.meta.nodes[mv.from].label : '';
    if (mv.kind === 'place') return '+' + toLbl;
    if (mv.kind === 'stack_place') return '++' + toLbl;
    if (mv.kind === 'push') return `${fromLbl}⇒${toLbl}`;
    if (mv.kind === 'stack') return `${fromLbl}⊕${toLbl}`;
    if (mv.kind === 'capture') return `${fromLbl}×${toLbl}`;
    if (mv.kind === 'leap') return `${fromLbl}↷${toLbl}`;
    return `${fromLbl}→${toLbl}`;
  }

  async function executeMove(moveObj) {
    if (!app.state || app.state.outcome !== 'ongoing') return;
    const token = ++app.requestToken;

    // If scrubbed back in history, branch from viewPly
    if (app.viewPly < app.moveHistory.length) {
      app.moveHistory = app.moveHistory.slice(0, app.viewPly);
    }

    const prevSeat = app.state.active_seat;
    const prevColor = app.state.current_color;
    const lbl = formatMoveLabel(moveObj);

    const newState = await engine.call('apply', { code: moveObj.code });
    if (token !== app.requestToken) return;

    app.moveHistory.push({
      code: moveObj.code,
      label: lbl,
      kind: moveObj.kind,
      seat: prevSeat,
      color: prevColor,
    });
    app.viewPly = app.moveHistory.length;
    app.state = newState;
    app.selectedNode = null;
    app.xrayData = null;

    renderAll();
    animateLastEvents();
    await refreshXrayIfEnabled();
    if (token !== app.requestToken) return;
    maybeTriggerAiTurn();
  }

  async function scrubToPly(targetPly) {
    stopSpectator();
    const clamped = Math.max(0, Math.min(app.moveHistory.length, targetPly));
    if (clamped === app.viewPly) return;
    const token = ++app.requestToken;
    app.viewPly = clamped;
    app.selectedNode = null;
    const codes = app.moveHistory.slice(0, clamped).map((h) => h.code);
    const st = await engine.call('replay', { codes });
    if (token !== app.requestToken) return;
    app.state = st;
    app.xrayData = null;
    renderAll();
    await refreshXrayIfEnabled();
  }

  function isHumanTurn() {
    if (!app.state || app.state.outcome !== 'ongoing') return false;
    if (app.viewPly < app.moveHistory.length) return true; // allow branching from scrubbed ply
    if (app.mode === 'hvh') return true;
    if (app.mode === 'hvai') return app.state.active_seat === app.humanSeat;
    return false;
  }

  async function maybeTriggerAiTurn() {
    if (!app.state || app.state.outcome !== 'ongoing') {
      stopSpectator();
      return;
    }
    if (app.viewPly < app.moveHistory.length) return;
    if (app.mode === 'hvh') return;
    if (app.mode === 'hvai' && app.state.active_seat === app.humanSeat) return;
    if (app.mode === 'aivai' && !app.spectateRunning) return;

    const token = app.requestToken;
    const tier = app.mode === 'hvai'
      ? app.aiTierP2
      : (app.state.active_seat === 0 ? app.aiTierP1 : app.aiTierP2);
    const sims = tier === 3 ? 1500 : (tier === 2 ? 150 : 0);
    const tierNames = ['Random', 'Heuristic', 'Shallow MCTS', 'Deep MCTS'];

    setEngineBusy(true, `${tierNames[tier]}…`);
    const res = await engine.call('ai', { tier, sims, seed: nextSeed() });
    if (token !== app.requestToken) return;
    setEngineBusy(false);

    // If X-Ray is on and AI already ran MCTS, reuse its exact telemetry briefly before applying!
    const chosen = app.state.legal_moves.find((m) => m.code === res.best_move) || app.state.legal_moves[0];
    if (!chosen) return;

    if (app.mode === 'aivai') {
      app.spectateTimer = setTimeout(() => {
        if (token === app.requestToken && app.spectateRunning) {
          executeMove(chosen);
        }
      }, 420);
    } else {
      await executeMove(chosen);
    }
  }

  async function refreshXrayIfEnabled() {
    if (!app.xrayEnabled || !app.state) {
      app.xrayData = null;
      renderXrayPanel();
      renderBoard();
      return;
    }
    const token = app.requestToken;
    setEngineBusy(true, 'X-Ray MCTS…');
    const data = await engine.call('xray', { sims: 420, seed: nextSeed() });
    if (token !== app.requestToken) return;
    app.xrayData = data;
    setEngineBusy(false);
    renderXrayPanel();
    renderBoard();
  }

  function stopSpectator() {
    app.spectateRunning = false;
    if (app.spectateTimer) {
      clearTimeout(app.spectateTimer);
      app.spectateTimer = null;
    }
    updateModeControls();
  }

  // =========================================================================
  // 5. BOARD INTERACTION (CLICK TO SELECT / PLACE / MOVE / PUSH / STACK)
  // =========================================================================
  function handleNodeClick(nodeId) {
    if (!app.state || app.state.outcome !== 'ongoing' || app.busy) return;
    if (!isHumanTurn()) return;

    const moves = app.state.legal_moves;
    const myColor = app.state.current_color;
    const cell = app.state.cells[nodeId];

    // 1. If a piece is currently selected:
    if (app.selectedNode !== null) {
      // Clicking the same selected piece again: if stack_place is legal there, execute stack_place; else deselect
      if (nodeId === app.selectedNode) {
        const sp = moves.find((m) => m.kind === 'stack_place' && m.to === nodeId);
        if (sp) {
          executeMove(sp);
          return;
        }
        app.selectedNode = null;
        renderBoard();
        updateActionButtons();
        return;
      }

      // Check if clicking a legal destination from selectedNode
      const moveFromSelected = moves.find((m) => m.from === app.selectedNode && m.to === nodeId);
      if (moveFromSelected) {
        executeMove(moveFromSelected);
        return;
      }

      // Clicking another friendly piece -> switch selection
      if (cell && cell.o === myColor) {
        const hasFrom = moves.some((m) => m.from === nodeId || (m.kind === 'stack_place' && m.to === nodeId));
        if (hasFrom) {
          app.selectedNode = nodeId;
          renderBoard();
          updateActionButtons();
          return;
        }
      }

      // Clicking an empty legal placement cell -> execute placement directly
      const placeMove = moves.find((m) => m.kind === 'place' && m.to === nodeId);
      if (placeMove) {
        executeMove(placeMove);
        return;
      }

      app.selectedNode = null;
      renderBoard();
      updateActionButtons();
      return;
    }

    // 2. No piece currently selected:
    // Clicking a friendly piece -> select it (or stack_place if it has ONLY stack_place)
    if (cell && cell.o === myColor) {
      const fromMoves = moves.filter((m) => m.from === nodeId);
      const sp = moves.find((m) => m.kind === 'stack_place' && m.to === nodeId);
      if (fromMoves.length > 0 || sp) {
        app.selectedNode = nodeId;
        renderBoard();
        updateActionButtons();
        return;
      }
    }

    // Clicking an empty cell with legal placement -> place immediately!
    const placeMove = moves.find((m) => m.kind === 'place' && m.to === nodeId);
    if (placeMove) {
      executeMove(placeMove);
    }
  }

  // =========================================================================
  // 6. BESPOKE SVG BOARD RENDERING FOR ALL 3 TOPOLOGIES
  // =========================================================================
  function toSvgCoord(x, y) {
    return [x * 98, y * 98];
  }

  function hexPoints(cx, cy, r) {
    const pts = [];
    for (let k = 0; k < 6; k++) {
      const a = (Math.PI / 180) * (60 * k - 30);
      pts.push(`${(cx + r * Math.cos(a)).toFixed(2)},${(cy + r * Math.sin(a)).toFixed(2)}`);
    }
    return pts.join(' ');
  }

  function octagonPoints(cx, cy, r) {
    const pts = [];
    for (let k = 0; k < 8; k++) {
      const a = (Math.PI / 180) * (45 * k + 22.5);
      pts.push(`${(cx + r * Math.cos(a)).toFixed(2)},${(cy + r * Math.sin(a)).toFixed(2)}`);
    }
    return pts.join(' ');
  }

  function renderBoard() {
    const svg = $('board-svg');
    if (!app.meta || !app.state) return;
    svg.innerHTML = '';

    const meta = app.meta;
    const state = app.state;
    const family = meta.genome.topology_family;
    const r = meta.cell_radius * 98;

    // Defs for markers and subtle gradients
    const defs = svgEl('defs');
    defs.innerHTML = `
      <marker id="pv-arrow" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="5.5" markerHeight="5.5" orient="auto-start-reverse">
        <path d="M 1 1.5 L 8.5 5 L 1 8.5 z" fill="var(--p1)" />
      </marker>
    `;
    svg.appendChild(defs);

    const legalFromSelected = new Map();
    const legalPlaces = new Set();
    const legalStackPlaces = new Set();
    if (state.outcome === 'ongoing' && isHumanTurn()) {
      for (const mv of state.legal_moves) {
        if (mv.kind === 'place') legalPlaces.add(mv.to);
        if (mv.kind === 'stack_place') legalStackPlaces.add(mv.to);
        if (app.selectedNode !== null && mv.from === app.selectedNode) {
          legalFromSelected.set(mv.to, mv);
        }
      }
    }

    const baseLayer = svgEl('g', { id: 'layer-base' });
    const heatLayer = svgEl('g', { id: 'layer-heat' });
    const nodesLayer = svgEl('g', { id: 'layer-nodes' });
    const piecesLayer = svgEl('g', { id: 'layer-pieces' });
    const overlayLayer = svgEl('g', { id: 'layer-overlay' });
    svg.append(baseLayer, heatLayer, nodesLayer, piecesLayer, overlayLayer);

    // A. Topology-Specific Background Geometry
    if (family === 'TriangularNetwork') {
      // Draw equilateral triangular facets
      meta.triangles.forEach(([a, b, c], idx) => {
        const [x1, y1] = toSvgCoord(meta.nodes[a].x, meta.nodes[a].y);
        const [x2, y2] = toSvgCoord(meta.nodes[b].x, meta.nodes[b].y);
        const [x3, y3] = toSvgCoord(meta.nodes[c].x, meta.nodes[c].y);
        baseLayer.appendChild(svgEl('polygon', {
          points: `${x1.toFixed(1)},${y1.toFixed(1)} ${x2.toFixed(1)},${y2.toFixed(1)} ${x3.toFixed(1)},${y3.toFixed(1)}`,
          fill: idx % 2 === 0 ? 'var(--board-tile)' : 'var(--board-tile-alt)',
          'fill-opacity': '0.55',
          stroke: 'var(--board-stroke)',
          'stroke-width': '0.6',
          'stroke-opacity': '0.55'
        }));
      });
      // Crisp axial truss struts
      for (const [u, v] of meta.edges) {
        const [x1, y1] = toSvgCoord(meta.nodes[u].x, meta.nodes[u].y);
        const [x2, y2] = toSvgCoord(meta.nodes[v].x, meta.nodes[v].y);
        baseLayer.appendChild(svgEl('line', {
          x1: x1.toFixed(1), y1: y1.toFixed(1),
          x2: x2.toFixed(1), y2: y2.toFixed(1),
          stroke: 'var(--board-stroke)',
          'stroke-width': '1.35',
          'stroke-opacity': '0.85'
        }));
      }
    } else if (family === 'SquareVoidGrid') {
      // Dramatic sunken 2x2 Arena Chasm voids
      for (const [vx, vy] of meta.voids) {
        const [cx, cy] = toSvgCoord(vx, vy);
        const half = r * 1.06;
        baseLayer.appendChild(svgEl('rect', {
          x: (cx - half).toFixed(1), y: (cy - half).toFixed(1),
          width: (half * 2).toFixed(1), height: (half * 2).toFixed(1),
          rx: '3',
          fill: 'var(--board-void)',
          stroke: 'var(--danger)',
          'stroke-width': '1.1',
          'stroke-opacity': '0.65',
          'stroke-dasharray': '3 2'
        }));
        baseLayer.appendChild(svgEl('line', {
          x1: (cx - half + 4).toFixed(1), y1: (cy - half + 4).toFixed(1),
          x2: (cx + half - 4).toFixed(1), y2: (cy + half - 4).toFixed(1),
          stroke: 'var(--danger)', 'stroke-width': '0.7', 'stroke-opacity': '0.35'
        }));
        baseLayer.appendChild(svgEl('line', {
          x1: (cx + half - 4).toFixed(1), y1: (cy - half + 4).toFixed(1),
          x2: (cx - half + 4).toFixed(1), y2: (cy + half - 4).toFixed(1),
          stroke: 'var(--danger)', 'stroke-width': '0.7', 'stroke-opacity': '0.35'
        }));
      }
      // Crisp "CHASM" center emblem with recessed pill backing
      baseLayer.appendChild(svgEl('rect', {
        x: '-17', y: '-5.5', width: '34', height: '11', rx: '3',
        fill: 'var(--board-void)', stroke: 'var(--danger)', 'stroke-width': '0.7', 'stroke-opacity': '0.6'
      }));
      const chasmTxt = svgEl('text', {
        x: '0', y: '2.1', 'text-anchor': 'middle',
        fill: 'var(--danger)', 'fill-opacity': '0.88',
        'font-size': '5.6', 'font-family': 'var(--font-mono)', 'font-weight': '700', 'letter-spacing': '1.2'
      });
      chasmTxt.textContent = 'CHASM';
      baseLayer.appendChild(chasmTxt);
    } else if (family === 'HexGrid') {
      // Recessed central volcanic crater void
      for (const [vx, vy] of meta.voids) {
        const [cx, cy] = toSvgCoord(vx, vy);
        baseLayer.appendChild(svgEl('polygon', {
          points: hexPoints(cx, cy, r * 0.96),
          fill: 'var(--board-void)',
          stroke: 'var(--danger)',
          'stroke-width': '1.2',
          'stroke-opacity': '0.65',
          'stroke-dasharray': '3.5 2.5'
        }));
        const cTxt = svgEl('text', {
          x: cx.toFixed(1), y: (cy + 1.6).toFixed(1), 'text-anchor': 'middle',
          fill: 'var(--danger)', 'fill-opacity': '0.8',
          'font-size': '4.4', 'font-family': 'var(--font-mono)', 'font-weight': '700', 'letter-spacing': '0.8'
        });
        cTxt.textContent = 'CRATER';
        baseLayer.appendChild(cTxt);
      }
    }

    // B. Interactive Nodes / Tiles + X-Ray Heatmap Overlay
    const heatArr = (app.xrayEnabled && app.xrayData && app.xrayData.cell_heat) ? app.xrayData.cell_heat : null;

    for (const node of meta.nodes) {
      const [cx, cy] = toSvgCoord(node.x, node.y);
      const g = svgEl('g', { class: 'node-group', 'data-node': node.id });
      g.addEventListener('click', () => handleNodeClick(node.id));

      const isSelected = app.selectedNode === node.id;
      const moveTarget = legalFromSelected.get(node.id);
      const canPlaceHere = app.selectedNode === null && legalPlaces.has(node.id);

      let strokeColor = 'var(--board-stroke)';
      let strokeW = '1.2';
      let fillColor = node.sanctuary ? 'var(--board-sanc)' : 'var(--board-tile)';

      if (family === 'TriangularNetwork') {
        if (node.far0) strokeColor = 'var(--p1)';
        else if (node.far1) strokeColor = 'var(--p2)';
      }

      if (isSelected) {
        strokeColor = 'var(--p1)';
        strokeW = '2.4';
      } else if (moveTarget) {
        strokeColor = moveTarget.kind === 'push' ? 'var(--p1)'
          : moveTarget.kind === 'stack' ? 'var(--success)'
          : 'var(--p2)';
        strokeW = '2.1';
      }

      // Tile shape per board family
      if (family === 'HexGrid') {
        g.appendChild(svgEl('polygon', {
          class: 'tile-shape',
          points: hexPoints(cx, cy, r * 0.94),
          fill: fillColor,
          stroke: strokeColor,
          'stroke-width': strokeW
        }));
      } else if (family === 'SquareVoidGrid') {
        const half = r * 0.98;
        g.appendChild(svgEl('rect', {
          class: 'tile-shape',
          x: (cx - half).toFixed(1), y: (cy - half).toFixed(1),
          width: (half * 2).toFixed(1), height: (half * 2).toFixed(1),
          rx: '3.5',
          fill: fillColor,
          stroke: strokeColor,
          'stroke-width': strokeW
        }));
      } else {
        // TriangularNetwork vertex medallion
        g.appendChild(svgEl('circle', {
          class: 'tile-shape',
          cx: cx.toFixed(1), cy: cy.toFixed(1),
          r: (r * 0.94).toFixed(1),
          fill: fillColor,
          stroke: strokeColor,
          'stroke-width': strokeW
        }));
      }

      // Golden Sanctuary inlaid sigil (Hexcrater)
      if (node.sanctuary && family === 'HexGrid') {
        const sr = r * 0.56;
        g.appendChild(svgEl('polygon', {
          points: `${cx},${cy - sr} ${cx + sr * 0.72},${cy} ${cx},${cy + sr} ${cx - sr * 0.72},${cy}`,
          fill: 'none',
          stroke: 'var(--p1)',
          'stroke-width': '1.0',
          'stroke-opacity': '0.78',
          'pointer-events': 'none'
        }));
      }

      // Grandmaster X-Ray Heatmap Glow
      if (heatArr && heatArr[node.id] && heatArr[node.id].v > 0) {
        const h = heatArr[node.id];
        const alpha = (0.14 + h.n * 0.48).toFixed(2);
        const hColor = h.wr >= 0.52 ? 'var(--p1)' : 'var(--p2)';
        if (family === 'HexGrid') {
          heatLayer.appendChild(svgEl('polygon', {
            points: hexPoints(cx, cy, r * 0.88),
            fill: hColor, 'fill-opacity': alpha, 'pointer-events': 'none'
          }));
        } else if (family === 'SquareVoidGrid') {
          const hh = r * 0.92;
          heatLayer.appendChild(svgEl('rect', {
            x: (cx - hh).toFixed(1), y: (cy - hh).toFixed(1),
            width: (hh * 2).toFixed(1), height: (hh * 2).toFixed(1),
            rx: '3', fill: hColor, 'fill-opacity': alpha, 'pointer-events': 'none'
          }));
        } else {
          heatLayer.appendChild(svgEl('circle', {
            cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.88).toFixed(1),
            fill: hColor, 'fill-opacity': alpha, 'pointer-events': 'none'
          }));
        }
      }

      // Legal move indicator dots/reticles
      if (moveTarget) {
        const indColor = moveTarget.kind === 'push' ? 'var(--p1)'
          : moveTarget.kind === 'stack' ? 'var(--success)'
          : 'var(--p2)';
        g.appendChild(svgEl('circle', {
          cx: cx.toFixed(1), cy: cy.toFixed(1),
          r: (r * 0.34).toFixed(1),
          fill: indColor,
          'fill-opacity': '0.92',
          stroke: 'var(--surface-sunken)',
          'stroke-width': '1',
          'pointer-events': 'none'
        }));
      } else if (canPlaceHere && !state.cells[node.id]) {
        g.appendChild(svgEl('circle', {
          cx: cx.toFixed(1), cy: cy.toFixed(1),
          r: (r * 0.2).toFixed(1),
          fill: state.current_color === 0 ? 'var(--p1)' : 'var(--p2)',
          'fill-opacity': '0.42',
          'pointer-events': 'none'
        }));
      }

      // Subtle coordinate label
      const lbl = svgEl('text', {
        x: cx.toFixed(1),
        y: (cy + (family === 'TriangularNetwork' ? r * 1.48 : r * 0.72)).toFixed(1),
        'text-anchor': 'middle',
        fill: 'var(--text-dim)',
        'font-size': family === 'TriangularNetwork' ? '4.8' : '5.1',
        'font-family': 'var(--font-mono)',
        'pointer-events': 'none'
      });
      lbl.textContent = node.label;
      g.appendChild(lbl);

      nodesLayer.appendChild(g);
    }

    // C. Pieces (Dual Shape + Color + Stack Height Encoding)
    for (const node of meta.nodes) {
      const cell = state.cells[node.id];
      if (!cell) continue;
      const [cx, cy] = toSvgCoord(node.x, node.y);
      const pr = r * 0.64;
      const pg = svgEl('g', {
        class: 'piece-group',
        transform: `translate(${cx.toFixed(1)}, ${cy.toFixed(1)})`,
        'pointer-events': 'none'
      });

      const isP1 = cell.o === 0;
      const fill = isP1 ? 'var(--p1)' : 'var(--p2)';
      const stroke = isP1 ? 'var(--p1-deep)' : 'var(--p2-deep)';
      const isSel = app.selectedNode === node.id;

      // Selection aura
      if (isSel) {
        pg.appendChild(svgEl('circle', {
          cx: '0', cy: '0', r: (pr * 1.24).toFixed(1),
          fill: 'none', stroke: 'var(--text)', 'stroke-width': '1.6', 'stroke-dasharray': '3 2'
        }));
      }

      // Render stacked bevel discs (height 1..3)
      const layers = Math.max(1, Math.min(3, cell.h));
      for (let ly = 0; ly < layers; ly++) {
        const yOff = -ly * 2.4;
        if (isP1) {
          // Amber Solar Medallion (Circle)
          pg.appendChild(svgEl('circle', {
            cx: '0', cy: yOff.toFixed(1), r: pr.toFixed(1),
            fill, stroke, 'stroke-width': '1.6'
          }));
        } else {
          // Teal Jade Crest (Octagon — distinct shape for WCAG 1.4.1!)
          pg.appendChild(svgEl('polygon', {
            points: octagonPoints(0, yOff, pr * 1.04),
            fill, stroke, 'stroke-width': '1.6'
          }));
        }
      }

      const topY = -(layers - 1) * 2.4;
      // Inner emblem: Solar ring for Amber, Diamond crest for Teal
      if (cell.c) {
        // Crowned Champion Star!
        const star = svgEl('text', {
          x: '0', y: (topY + 3.2).toFixed(1), 'text-anchor': 'middle',
          fill: '#121316', 'font-size': (pr * 1.15).toFixed(1), 'font-weight': '700'
        });
        star.textContent = '★';
        pg.appendChild(star);
      } else if (layers > 1) {
        // Explicit stack height number
        const hTxt = svgEl('text', {
          x: '0', y: (topY + 3.0).toFixed(1), 'text-anchor': 'middle',
          fill: '#101215', 'font-size': (pr * 1.05).toFixed(1),
          'font-family': 'var(--font-mono)', 'font-weight': '800'
        });
        hTxt.textContent = String(layers);
        pg.appendChild(hTxt);
      } else if (isP1) {
        pg.appendChild(svgEl('circle', {
          cx: '0', cy: topY.toFixed(1), r: (pr * 0.42).toFixed(1),
          fill: 'none', stroke: '#1c1508', 'stroke-width': '1.3', 'stroke-opacity': '0.65'
        }));
      } else {
        const d = pr * 0.46;
        pg.appendChild(svgEl('polygon', {
          points: `0,${topY - d} ${d},${topY} 0,${topY + d} ${-d},${topY}`,
          fill: 'none', stroke: '#072b27', 'stroke-width': '1.3', 'stroke-opacity': '0.75'
        }));
      }

      piecesLayer.appendChild(pg);
    }

    // D. Grandmaster X-Ray Best-Move Vector & Top Visit Count Badges
    if (app.xrayEnabled && app.xrayData) {
      if (app.xrayData.pv && app.xrayData.pv.length > 0) {
        const best = app.xrayData.pv[0];
        if (best.from >= 0 && best.to >= 0) {
          const [x1, y1] = toSvgCoord(meta.nodes[best.from].x, meta.nodes[best.from].y);
          const [x2, y2] = toSvgCoord(meta.nodes[best.to].x, meta.nodes[best.to].y);
          overlayLayer.appendChild(svgEl('line', {
            x1: x1.toFixed(1), y1: y1.toFixed(1),
            x2: x2.toFixed(1), y2: y2.toFixed(1),
            stroke: 'var(--p1)',
            'stroke-width': '2.4',
            'stroke-dasharray': '4 2.5',
            'marker-end': 'url(#pv-arrow)',
            'pointer-events': 'none'
          }));
        } else if (best.to >= 0) {
          const [cx, cy] = toSvgCoord(meta.nodes[best.to].x, meta.nodes[best.to].y);
          overlayLayer.appendChild(svgEl('circle', {
            cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.78).toFixed(1),
            fill: 'none', stroke: 'var(--p1)', 'stroke-width': '2.2', 'stroke-dasharray': '4 2',
            'pointer-events': 'none'
          }));
        }
      }

      // Show numeric visit badges on top 5 visited target nodes
      if (heatArr) {
        const ranked = heatArr
          .map((h, i) => ({ id: i, v: h.v, n: h.n }))
          .filter((h) => h.v >= 8)
          .sort((a, b) => b.v - a.v)
          .slice(0, 5);
        for (const item of ranked) {
          const [cx, cy] = toSvgCoord(meta.nodes[item.id].x, meta.nodes[item.id].y);
          const bx = cx + r * 0.52;
          const by = cy - r * 0.52;
          overlayLayer.appendChild(svgEl('rect', {
            x: (bx - 8).toFixed(1), y: (by - 4.8).toFixed(1),
            width: '16', height: '9.5', rx: '3',
            fill: 'var(--surface-sunken)', stroke: 'var(--p1)', 'stroke-width': '0.8',
            'pointer-events': 'none'
          }));
          const vt = svgEl('text', {
            x: bx.toFixed(1), y: (by + 2.3).toFixed(1), 'text-anchor': 'middle',
            fill: 'var(--p1)', 'font-size': '5.4', 'font-family': 'var(--font-mono)', 'font-weight': '700',
            'pointer-events': 'none'
          });
          vt.textContent = String(item.v);
          overlayLayer.appendChild(vt);
        }
      }
    }
  }

  function animateLastEvents() {
    if (!app.state || !app.meta || !app.state.events || app.state.events.length === 0) return;
    const overlay = document.getElementById('layer-overlay');
    if (!overlay) return;
    for (const ev of app.state.events) {
      let nodeId = -1;
      let color = 'var(--p1)';
      if (ev.type === 'captured') { nodeId = ev.cell; color = 'var(--danger)'; }
      else if (ev.type === 'cascade') { nodeId = ev.origin; color = 'var(--p1)'; }
      else if (ev.type === 'pulled') { nodeId = ev.to; color = 'var(--p2)'; }
      else if (ev.type === 'pushed') { nodeId = ev.to >= 0 ? ev.to : ev.from; color = ev.pitfall ? 'var(--danger)' : 'var(--p1)'; }
      else if (ev.type === 'promoted') { nodeId = ev.cell; color = 'var(--success)'; }
      if (nodeId >= 0 && app.meta.nodes[nodeId]) {
        const [cx, cy] = toSvgCoord(app.meta.nodes[nodeId].x, app.meta.nodes[nodeId].y);
        overlay.appendChild(svgEl('circle', {
          class: 'fx-ring', cx: cx.toFixed(1), cy: cy.toFixed(1), r: '8', stroke: color
        }));
      }
    }
  }

  // =========================================================================
  // 7. HUD, QUICK RULES, X-RAY PANEL, AND HISTORY SCRUBBER RENDERING
  // =========================================================================
  function renderQuickRules(info) {
    const icons = {
      pull: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><circle cx="7" cy="12" r="4" fill="#2ab7a9"/><path d="M13 12h7m-3-3 3 3-3 3" stroke="#e8a838" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>',
      sandwich: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><circle cx="5" cy="12" r="3" fill="#e8a838"/><circle cx="12" cy="12" r="3" stroke="#e06148" stroke-width="2"/><circle cx="19" cy="12" r="3" fill="#e8a838"/></svg>',
      crown: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><path d="M4 17h16l-1.5-9-4.5 4-2-6-2 6-4.5-4L4 17z" stroke="#e8a838" stroke-width="1.8" fill="rgba(232,168,56,0.2)"/></svg>',
      pitfall: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><rect x="13" y="6" width="8" height="12" rx="2" stroke="#e06148" stroke-width="1.8" stroke-dasharray="2 2"/><circle cx="7" cy="12" r="3.5" fill="#e8a838"/><path d="M10.5 12H16" stroke="#e06148" stroke-width="2"/></svg>',
      overload: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="4" fill="#e8a838"/><circle cx="12" cy="12" r="9" stroke="#e8a838" stroke-width="1.6" stroke-dasharray="3 2.5"/></svg>',
      surround: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="3" stroke="#e06148" stroke-width="2"/><circle cx="12" cy="4.5" r="2.5" fill="#2ab7a9"/><circle cx="5.5" cy="16" r="2.5" fill="#2ab7a9"/><circle cx="18.5" cy="16" r="2.5" fill="#2ab7a9"/></svg>',
      sanc: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><polygon points="12,3 19,12 12,21 5,12" stroke="#e8a838" stroke-width="2" fill="rgba(232,168,56,0.22)"/></svg>',
      push: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none"><circle cx="7" cy="12" r="3.5" fill="#e8a838"/><circle cx="15" cy="12" r="3.5" fill="#2ab7a9"/><path d="M18.5 12H22" stroke="#2ab7a9" stroke-width="2" stroke-linecap="round"/></svg>',
    };
    $('quick-rules-container').innerHTML = info.quickRules.map((r) => `
      <div class="rule-step">
        <div class="rule-step-icon" aria-hidden="true">${icons[r.icon] || ''}</div>
        <div>
          <h3>${r.title}</h3>
          <p>${r.desc}</p>
        </div>
      </div>
    `).join('');
  }

  function renderStatusBar() {
    const s = app.state;
    const g = app.meta.genome;
    const tok = $('turn-token');
    const txt = $('turn-text');
    const seatNames = ['P1', 'P2'];
    const colorNames = ['Amber', 'Teal'];

    const activeColor = s.current_color;
    const activeSeat = s.active_seat;

    if (s.outcome === 'ongoing') {
      tok.innerHTML = activeColor === 0
        ? '<svg width="16" height="16" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6.5" fill="var(--p1)" stroke="var(--p1-deep)" stroke-width="1.5"/></svg>'
        : '<svg width="16" height="16" viewBox="0 0 16 16"><polygon points="5.5,1.5 10.5,1.5 14.5,5.5 14.5,10.5 10.5,14.5 5.5,14.5 1.5,10.5 1.5,5.5" fill="var(--p2)" stroke="var(--p2-deep)" stroke-width="1.5"/></svg>';
      txt.textContent = `${colorNames[activeColor]} (${seatNames[activeSeat]}) to move${s.swapped ? ' · Swapped' : ''}`;
    } else if (s.outcome === 'draw') {
      tok.innerHTML = '';
      txt.textContent = `Draw at Ply ${s.ply}`;
    } else {
      const winSeat = s.outcome === 'win_p1' ? 0 : 1;
      const winColor = s.winner_color >= 0 ? s.winner_color : winSeat;
      tok.innerHTML = winColor === 0
        ? '<svg width="16" height="16" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6.5" fill="var(--p1)"/></svg>'
        : '<svg width="16" height="16" viewBox="0 0 16 16"><polygon points="5.5,1.5 10.5,1.5 14.5,5.5 14.5,10.5 10.5,14.5 5.5,14.5 1.5,10.5 1.5,5.5" fill="var(--p2)"/></svg>';
      txt.textContent = `${colorNames[winColor]} (${seatNames[winSeat]}) Wins in ${s.ply} plies!`;
    }

    // Score pills adapted to the active game's win condition
    const pills = $('score-pills');
    if (g.win_family === 'ResourceThreshold') {
      pills.innerHTML = `
        <span class="score-pill p1">Amber: <strong>${s.scores[0]}/30</strong> · Res ${s.reserves[0]}</span>
        <span class="score-pill p2">Teal: <strong>${s.scores[1]}/30</strong> · Res ${s.reserves[1]}</span>
      `;
    } else {
      const capTarget = g.win_family === 'Encirclement' ? 5 : 6;
      pills.innerHTML = `
        <span class="score-pill p1">Amber: <strong>${s.captures[0]}/${capTarget}</strong> cap · Res ${s.reserves[0]}</span>
        <span class="score-pill p2">Teal: <strong>${s.captures[1]}/${capTarget}</strong> cap · Res ${s.reserves[1]}</span>
      `;
    }

    // Pie Rule Banner (Ply 1 when swap move is legal and human can choose)
    const swapMove = s.legal_moves.find((m) => m.kind === 'swap');
    const showPie = Boolean(swapMove && s.outcome === 'ongoing' && isHumanTurn());
    $('pie-banner').hidden = !showPie;

    // Event ticker badges
    const evWrap = $('event-badges');
    if (s.events && s.events.length > 0) {
      evWrap.innerHTML = s.events.map((ev) => {
        if (ev.type === 'swapped') return '<span class="fx-tag cascade">Pie Rule Swapped!</span>';
        if (ev.type === 'pushed') return `<span class="fx-tag ${ev.pitfall ? 'capture' : 'cascade'}">${ev.pitfall ? 'Pitfall KO!' : 'Shoved'}</span>`;
        if (ev.type === 'pulled') return '<span class="fx-tag pull">Magnetic Pull!</span>';
        if (ev.type === 'captured') return `<span class="fx-tag capture">Captured (${ev.reason})</span>`;
        if (ev.type === 'cascade') return `<span class="fx-tag cascade">Cascade (${ev.kind})!</span>`;
        if (ev.type === 'promoted') return '<span class="fx-tag">Crowned ★</span>';
        if (ev.type === 'scored') return `<span class="fx-tag">+${ev.delta} Inf</span>`;
        return '';
      }).join('');
    } else {
      evWrap.innerHTML = '';
    }

    updateActionButtons();
  }

  function updateActionButtons() {
    const stackBtn = $('btn-stack-selected');
    if (app.selectedNode !== null && app.state && app.state.outcome === 'ongoing' && isHumanTurn()) {
      const sp = app.state.legal_moves.find((m) => m.kind === 'stack_place' && m.to === app.selectedNode);
      stackBtn.hidden = !sp;
      $('hint-text').textContent = sp
        ? 'Click a highlighted destination to move/push, or click the selected piece again (or Stack +1) to reinforce.'
        : 'Click any highlighted destination tile to slide, push, or merge stack.';
    } else {
      stackBtn.hidden = true;
      $('hint-text').textContent = app.state && app.state.outcome !== 'ongoing'
        ? 'Match complete. Use Move History scrubber to review any turn, or press New Match.'
        : 'Click a glowing empty socket to deploy from reserve, or click a friendly piece to move/push.';
    }
  }

  function renderXrayPanel() {
    const body = $('xray-body');
    const btn = $('btn-xray-toggle');
    btn.setAttribute('aria-pressed', String(app.xrayEnabled));
    btn.classList.toggle('active-toggle', app.xrayEnabled);
    btn.textContent = app.xrayEnabled ? 'X-Ray: ON' : 'X-Ray: OFF';
    body.hidden = !app.xrayEnabled;
    if (!app.xrayEnabled) return;

    const d = app.xrayData;
    if (!d) {
      $('pv-list').innerHTML = '<span class="pv-chip">Running MCTS…</span>';
      $('top-moves-list').innerHTML = '';
      return;
    }

    // Seat 0 win prob -> map to Amber (Color 0) win prob accounting for swap
    const p1Pct = Math.round(d.seat0_win_prob * 1000) / 10;
    const p2Pct = Math.round((100 - p1Pct) * 10) / 10;
    $('winbar-p1-label').textContent = `P1 ${p1Pct.toFixed(1)}%`;
    $('winbar-p2-label').textContent = `P2 ${p2Pct.toFixed(1)}%`;
    $('xray-sims-label').textContent = `${d.total_sims} sims`;
    $('winbar-p1-fill').style.width = `${Math.max(2, Math.min(98, p1Pct))}%`;
    $('winbar-meter').setAttribute('aria-valuenow', String(Math.round(p1Pct)));

    // Principal Variation chips
    if (d.pv && d.pv.length > 0) {
      $('pv-list').innerHTML = d.pv.map((m, idx) => {
        const lbl = m.kind === 'swap' ? 'SWAP'
          : m.from_label ? `${m.from_label}→${m.to_label}` : `+${m.to_label}`;
        return `<span class="pv-chip ${idx === 0 ? 'first' : ''}">${idx + 1}. ${lbl}</span>`;
      }).join('');
    } else {
      $('pv-list').innerHTML = '<span class="pv-chip">Terminal position</span>';
    }

    // Top 5 candidate moves
    const top5 = (d.move_stats || []).slice(0, 5);
    $('top-moves-list').innerHTML = top5.map((st) => {
      const lbl = formatMoveLabel(st);
      const wr = (st.win_rate * 100).toFixed(1);
      return `
        <div class="top-move-row">
          <span><strong>${lbl}</strong> <span style="color:var(--text-dim)">(${st.kind})</span></span>
          <span style="color:var(--p1)">${st.visits}v</span>
          <span style="color:var(--text-muted)">${wr}%</span>
        </div>
      `;
    }).join('');
  }

  function renderHistoryScrubber() {
    const total = app.moveHistory.length;
    $('ply-counter').textContent = `Ply ${app.viewPly} / ${total}`;
    const slider = $('history-slider');
    slider.max = String(total);
    slider.value = String(app.viewPly);

    $('btn-hist-start').disabled = app.viewPly === 0;
    $('btn-hist-prev').disabled = app.viewPly === 0;
    $('btn-hist-next').disabled = app.viewPly >= total;
    $('btn-hist-end').disabled = app.viewPly >= total;

    const list = $('history-list');
    if (total === 0) {
      list.innerHTML = '<span style="font-size:0.75rem;color:var(--text-dim)">No moves played yet.</span>';
      return;
    }
    list.innerHTML = app.moveHistory.map((h, i) => {
      const plyNum = i + 1;
      const active = plyNum === app.viewPly ? 'active' : '';
      return `<button type="button" class="hist-ply-btn ${active}" data-ply="${plyNum}">${plyNum}.${h.label}</button>`;
    }).join('');
    list.querySelectorAll('.hist-ply-btn').forEach((b) => {
      b.addEventListener('click', () => scrubToPly(Number(b.dataset.ply)));
    });
  }

  function updateModeControls() {
    document.querySelectorAll('[data-mode]').forEach((b) => {
      b.setAttribute('aria-pressed', String(b.dataset.mode === app.mode));
    });
    document.querySelectorAll('[data-side]').forEach((b) => {
      b.setAttribute('aria-pressed', String(Number(b.dataset.side) === app.humanSeat));
    });

    $('human-side-group').hidden = app.mode !== 'hvai';
    $('ai-p1-group').hidden = app.mode !== 'aivai';
    $('ai-p2-group').hidden = app.mode === 'hvh';
    $('label-ai-p2').textContent = app.mode === 'aivai' ? 'Teal (P2) Bot Tier' : 'Opponent Bot Tier';

    const specBtn = $('btn-spectate-toggle');
    specBtn.hidden = app.mode !== 'aivai';
    specBtn.textContent = app.spectateRunning ? 'Pause AI' : 'Start AI';
    specBtn.classList.toggle('active-toggle', app.spectateRunning);
  }

  function renderAll() {
    renderStatusBar();
    renderBoard();
    renderXrayPanel();
    renderHistoryScrubber();
    updateModeControls();
  }

  // =========================================================================
  // 8. EVOLUTION LAB OBSERVATORY TAB (54 GENOMES, 10,312 GAMES)
  // =========================================================================
  function renderLabObservatory() {
    const data = window.__EVOLUTION_DATA__;
    if (!data) return;

    // 1. Hero KPIs
    $('lab-kpis').innerHTML = `
      <div class="stat-card">
        <div class="stat-label">Evolutionary Span</div>
        <div class="stat-val">${data.generations} Gens</div>
        <div class="stat-sub">Gen 0 through Gen 8</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Rule Genomes Forged</div>
        <div class="stat-val">${data.total_candidates}</div>
        <div class="stat-sub">${data.novelty_rejects} classic clones blocked</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Rust MCTS Self-Play</div>
        <div class="stat-val">${data.total_games_all_stages.toLocaleString()}</div>
        <div class="stat-sub">Up to 1,600 sims/move</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Distinct Champions</div>
        <div class="stat-val">3 / 3</div>
        <div class="stat-sub">3 topologies · 3 win families</div>
      </div>
    `;

    // 2. Evolutionary Lineage & Fitness Scatter Chart (SVG)
    const cands = data.candidates;
    const champIds = new Set(data.top3_champions.map((c) => c.genome.id));
    const W = 680, H = 270, padL = 52, padR = 24, padT = 22, padB = 34;
    const minScore = -110, maxScore = 172;
    const xOf = (gen, jitter) => padL + 18 + ((gen + jitter) / 8.5) * (W - padL - padR - 22);
    const yOf = (sc) => padT + (1 - (Math.max(minScore, Math.min(maxScore, sc)) - minScore) / (maxScore - minScore)) * (H - padT - padB);

    const posMap = new Map();
    const genBuckets = {};
    cands.forEach((c) => {
      const g = c.genome.generation;
      genBuckets[g] = (genBuckets[g] || 0);
      const idx = genBuckets[g]++;
      const jitter = ((idx % 5) - 2) * 0.11;
      posMap.set(c.genome.id, { x: xOf(g, jitter), y: yOf(c.metrics.composite_score), c });
    });

    let svgParts = [`<svg viewBox="0 0 ${W} ${H}" style="width:100%;height:auto;display:block" role="img" aria-label="Evolutionary score progression chart">`];
    // Gridlines
    for (const s of [-100, 0, 50, 100, 150]) {
      const yy = yOf(s).toFixed(1);
      svgParts.push(`<line x1="${padL}" y1="${yy}" x2="${W - padR}" y2="${yy}" stroke="var(--border)" stroke-width="1" stroke-dasharray="${s === 100 ? '4 3' : '2 4'}"/>`);
      svgParts.push(`<text x="${padL - 7}" y="${Number(yy) + 3.5}" text-anchor="end" fill="var(--text-dim)" font-size="10" font-family="var(--font-mono)">${s}</text>`);
    }
    for (let g = 0; g <= 8; g++) {
      const xx = xOf(g, 0).toFixed(1);
      svgParts.push(`<text x="${xx}" y="${H - 10}" text-anchor="middle" fill="var(--text-muted)" font-size="10.5" font-family="var(--font-mono)">G${g}</text>`);
    }
    // Survival zone shading
    const yPass = yOf(130).toFixed(1);
    svgParts.push(`<rect x="${padL}" y="${padT}" width="${W - padL - padR}" height="${Number(yPass) - padT}" fill="var(--success)" fill-opacity="0.06"/>`);
    svgParts.push(`<text x="${W - padR - 4}" y="${padT + 12}" text-anchor="end" fill="var(--success)" font-size="10" font-family="var(--font-mono)">7-GATE SURVIVAL ZONE</text>`);

    // Lineage edges for champion ancestors
    for (const c of cands) {
      const dst = posMap.get(c.genome.id);
      const isChamp = champIds.has(c.genome.id);
      for (const pid of c.genome.parents || []) {
        const src = posMap.get(pid);
        if (!src || !dst) continue;
        svgParts.push(`<line x1="${src.x.toFixed(1)}" y1="${src.y.toFixed(1)}" x2="${dst.x.toFixed(1)}" y2="${dst.y.toFixed(1)}" stroke="${isChamp ? 'var(--p1)' : 'var(--border-strong)'}" stroke-width="${isChamp ? 1.8 : 0.8}" stroke-opacity="${isChamp ? 0.9 : 0.35}"/>`);
      }
    }

    // Plot dots
    const titleById = { 'G2-03-TRI': 'TRUSSLINE', 'G8-02-SQ6-CHASM-5': 'CHASMWELL', 'G3-01-HEX': 'HEXCRATER' };
    for (const c of cands) {
      const p = posMap.get(c.genome.id);
      const isChamp = champIds.has(c.genome.id);
      const isClone = c.metrics.stage_reached === 0;
      const passed = c.metrics.passed_all_gates;
      if (isChamp) {
        svgParts.push(`<polygon points="${p.x},${p.y - 7.5} ${p.x + 7.5},${p.y} ${p.x},${p.y + 7.5} ${p.x - 7.5},${p.y}" fill="var(--p1)" stroke="var(--bg)" stroke-width="1.5"><title>${titleById[c.genome.id]} (${c.genome.id}): Score ${c.metrics.composite_score.toFixed(1)}</title></polygon>`);
        svgParts.push(`<text x="${(p.x + 10).toFixed(1)}" y="${(p.y + 3.5).toFixed(1)}" fill="var(--p1)" font-size="10.5" font-weight="700" font-family="var(--font-mono)">${titleById[c.genome.id]}</text>`);
      } else if (passed) {
        svgParts.push(`<circle cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="5" fill="var(--success)" stroke="var(--bg)" stroke-width="1.2"><title>${c.genome.id}: PASS Score ${c.metrics.composite_score.toFixed(1)}</title></circle>`);
      } else if (isClone) {
        svgParts.push(`<text x="${p.x.toFixed(1)}" y="${(p.y + 4).toFixed(1)}" text-anchor="middle" fill="var(--danger)" font-size="11" font-weight="800" font-family="var(--font-mono)">×<title>${c.genome.id}: ${c.metrics.failure_modes.join(', ')}</title></text>`);
      } else {
        svgParts.push(`<circle cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="3.4" fill="var(--text-dim)" fill-opacity="0.72"><title>${c.genome.id}: Score ${c.metrics.composite_score.toFixed(1)} (${c.metrics.failure_modes.join(', ')})</title></circle>`);
      }
    }
    svgParts.push('</svg>');
    $('lineage-chart').innerHTML = svgParts.join('');

    // 3. Failure Mode Histogram
    const histEntries = Object.entries(data.failure_histogram).sort((a, b) => b[1] - a[1]).slice(0, 9);
    const maxF = Math.max(1, ...histEntries.map((e) => e[1]));
    $('failure-chart').innerHTML = histEntries.map(([name, cnt]) => {
      const pct = Math.round((cnt / maxF) * 100);
      const isClone = name.startsWith('NoveltyReject');
      return `
        <div style="margin-bottom:0.48rem">
          <div style="display:flex;justify-content:space-between;font-size:0.76rem;margin-bottom:0.15rem">
            <span class="mono" style="color:${isClone ? 'var(--p1)' : 'var(--text)'}">${name}</span>
            <span class="mono" style="color:var(--text-muted)">${cnt}</span>
          </div>
          <div style="height:7px;background:var(--surface-sunken);border-radius:4px;overflow:hidden">
            <div style="height:100%;width:${pct}%;background:${isClone ? 'var(--p1)' : 'var(--danger)'};opacity:0.85"></div>
          </div>
        </div>
      `;
    }).join('');

    // 4. Champions Proof Table
    const cRows = data.top3_champions.map((ch, i) => {
      const g = ch.genome, m = ch.metrics;
      return `
        <tr>
          <td><strong>#${i + 1} ${ch.title}</strong><br><span class="mono" style="color:var(--text-dim);font-size:0.72rem">${g.id}</span></td>
          <td>${g.topology_family}<br><span style="color:var(--text-dim);font-size:0.72rem">${g.win_family}</span></td>
          <td class="mono">${(m.heur_vs_rand * 100).toFixed(1)}%</td>
          <td class="mono">${(m.shallow_vs_heur * 100).toFixed(1)}%</td>
          <td class="mono" style="color:var(--success);font-weight:700">${(m.deep_vs_shallow * 100).toFixed(1)}%</td>
          <td class="mono" style="font-weight:700">${(m.deep_p1_win_rate * 100).toFixed(1)}%</td>
          <td class="mono">${g.pie_rule ? `${(m.deep_swap_rate * 100).toFixed(1)}%` : 'Off'}</td>
          <td class="mono">${(m.draw_rate * 100).toFixed(1)}%</td>
          <td class="mono">${m.mean_plies.toFixed(1)}</td>
          <td class="mono" style="color:var(--p1);font-weight:700">${(m.comeback_rate * 100).toFixed(1)}%</td>
          <td class="mono">${Math.round(m.elo_random)} → ${Math.round(m.elo_heuristic)} → ${Math.round(m.elo_shallow)} → <strong>${Math.round(m.elo_deep)}</strong></td>
          <td><span class="badge pass">PASS 7/7</span></td>
        </tr>
      `;
    }).join('');
    $('champions-proof-table').innerHTML = `
      <thead><tr>
        <th>Champion</th><th>Family</th><th>H&gt;R (≥80%)</th><th>S&gt;H (≥65%)</th><th>D&gt;S (≥68%)</th>
        <th>P1 (46–54%)</th><th>Pie Swap</th><th>Draws (&lt;5%)</th><th>Plies (18–65)</th><th>Comeback (&gt;15%)</th>
        <th>Elo Ladder (R→H→S→D)</th><th>Gates</th>
      </tr></thead>
      <tbody>${cRows}</tbody>
    `;

    // 5. Filterable 54-Genome Ledger
    const filters = [
      { id: 'all', label: `All (${cands.length})` },
      { id: 'pass', label: `Passed All 7 (${cands.filter((c) => c.metrics.passed_all_gates).length})` },
      { id: 'clone', label: `Novelty Clones (${cands.filter((c) => c.metrics.stage_reached === 0).length})` },
      { id: 'bias', label: 'P1/P2 Bias' },
      { id: 'ceiling', label: 'Shallow Ceiling' },
      { id: 'pacing', label: 'Draw-Lock / Rush' },
    ];
    const renderFilters = () => {
      $('lab-filters').innerHTML = filters.map((f) =>
        `<button type="button" class="icon-btn ${app.labFilter === f.id ? 'active-toggle' : ''}" data-filter="${f.id}">${f.label}</button>`
      ).join('');
      $('lab-filters').querySelectorAll('button').forEach((b) => {
        b.addEventListener('click', () => {
          app.labFilter = b.dataset.filter;
          renderFilters();
          renderLedgerTable();
        });
      });
    };

    const renderLedgerTable = () => {
      const filtered = cands.filter((c) => {
        const fs = c.metrics.failure_modes.join(' ');
        if (app.labFilter === 'pass') return c.metrics.passed_all_gates;
        if (app.labFilter === 'clone') return c.metrics.stage_reached === 0;
        if (app.labFilter === 'bias') return fs.includes('Bias') || fs.includes('Blowout');
        if (app.labFilter === 'ceiling') return fs.includes('Shallow');
        if (app.labFilter === 'pacing') return fs.includes('DrawLock') || fs.includes('Rush') || fs.includes('TooShort') || fs.includes('TooLong');
        return true;
      });
      $('ledger-count-label').textContent = `${filtered.length} shown`;
      const rows = filtered.map((c) => {
        const g = c.genome, m = c.metrics;
        const badge = m.passed_all_gates
          ? '<span class="badge pass">PASS</span>'
          : m.stage_reached === 0
            ? '<span class="badge clone">CLONE BLOCKED</span>'
            : `<span class="badge fail">${m.failure_modes.join(' · ')}</span>`;
        const fmt = (v, minSt) => m.stage_reached >= minSt ? `${(v * 100).toFixed(1)}%` : '—';
        return `
          <tr>
            <td class="mono">G${g.generation}</td>
            <td class="mono"><strong>${g.id}</strong></td>
            <td>${g.topology_family}</td>
            <td>${g.win_family}</td>
            <td class="mono">${m.games_played}</td>
            <td class="mono">${fmt(m.heur_vs_rand, 1)}</td>
            <td class="mono">${fmt(m.shallow_vs_heur, 1)}</td>
            <td class="mono">${fmt(m.deep_vs_shallow, 2)}</td>
            <td class="mono">${fmt(m.deep_p1_win_rate, 2)}</td>
            <td class="mono">${m.stage_reached >= 1 ? m.mean_plies.toFixed(1) : '—'}</td>
            <td class="mono">${m.composite_score.toFixed(1)}</td>
            <td>${badge}</td>
          </tr>
        `;
      }).join('');
      $('genome-ledger-table').innerHTML = `
        <thead><tr>
          <th>Gen</th><th>Genome ID</th><th>Topology</th><th>Win Family</th><th>Games</th>
          <th>H&gt;R</th><th>S&gt;H</th><th>D&gt;S</th><th>Deep P1</th><th>Plies</th><th>Score</th><th>Verdict / Failure Modes</th>
        </tr></thead>
        <tbody>${rows}</tbody>
      `;
    };

    renderFilters();
    renderLedgerTable();
  }

  // =========================================================================
  // 9. EVENT WIRING & ACCESSIBILITY (TABS, DIALOG, THEME)
  // =========================================================================
  function wireUi() {
    // Accessible Tabs with Arrow-key navigation
    const tabs = [$('tab-arena'), $('tab-lab')];
    const panels = [$('panel-arena'), $('panel-lab')];
    function selectTab(idx) {
      tabs.forEach((t, i) => {
        t.setAttribute('aria-selected', String(i === idx));
        t.tabIndex = i === idx ? 0 : -1;
        panels[i].hidden = i !== idx;
      });
    }
    tabs.forEach((t, i) => {
      t.addEventListener('click', () => selectTab(i));
      t.addEventListener('keydown', (e) => {
        if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
          const next = (i + (e.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length;
          selectTab(next);
          tabs[next].focus();
        }
      });
    });

    // Game switcher
    document.querySelectorAll('.game-card-btn').forEach((btn) => {
      btn.addEventListener('click', () => loadGame(Number(btn.dataset.game)));
    });

    // Mode & Side controls
    document.querySelectorAll('[data-mode]').forEach((btn) => {
      btn.addEventListener('click', () => {
        stopSpectator();
        app.mode = btn.dataset.mode;
        updateModeControls();
        maybeTriggerAiTurn();
      });
    });
    document.querySelectorAll('[data-side]').forEach((btn) => {
      btn.addEventListener('click', () => {
        app.humanSeat = Number(btn.dataset.side);
        updateModeControls();
        maybeTriggerAiTurn();
      });
    });

    $('select-ai-p1').addEventListener('change', (e) => { app.aiTierP1 = Number(e.target.value); });
    $('select-ai-p2').addEventListener('change', (e) => { app.aiTierP2 = Number(e.target.value); });

    $('btn-new-game').addEventListener('click', () => loadGame(app.gameIdx));

    $('btn-spectate-toggle').addEventListener('click', () => {
      if (app.spectateRunning) {
        stopSpectator();
      } else {
        app.spectateRunning = true;
        updateModeControls();
        maybeTriggerAiTurn();
      }
    });

    $('btn-stack-selected').addEventListener('click', () => {
      if (app.selectedNode === null || !app.state) return;
      const sp = app.state.legal_moves.find((m) => m.kind === 'stack_place' && m.to === app.selectedNode);
      if (sp) executeMove(sp);
    });

    $('btn-pie-swap').addEventListener('click', () => {
      if (!app.state) return;
      const sw = app.state.legal_moves.find((m) => m.kind === 'swap');
      if (sw) executeMove(sw);
    });

    // Grandmaster X-Ray toggle
    $('btn-xray-toggle').addEventListener('click', () => {
      app.xrayEnabled = !app.xrayEnabled;
      refreshXrayIfEnabled();
    });

    // History scrubber
    $('btn-hist-start').addEventListener('click', () => scrubToPly(0));
    $('btn-hist-prev').addEventListener('click', () => scrubToPly(app.viewPly - 1));
    $('btn-hist-next').addEventListener('click', () => scrubToPly(app.viewPly + 1));
    $('btn-hist-end').addEventListener('click', () => scrubToPly(app.moveHistory.length));
    $('history-slider').addEventListener('input', (e) => scrubToPly(Number(e.target.value)));

    // Native <dialog> Rulebook Modal + closedby="any" fallback
    const dlg = $('rulebook-dialog');
    $('btn-open-rules').addEventListener('click', () => {
      const info = GAMES_INFO[app.gameIdx];
      $('rulebook-title').textContent = `${info.title} — Official Rulebook`;
      $('rulebook-body').innerHTML = info.rulebookHtml;
      dlg.showModal();
    });
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const outside = (e) => {
        const r = dlg.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      };
      let downOut = false;
      dlg.addEventListener('pointerdown', (e) => { downOut = outside(e); });
      dlg.addEventListener('pointerup', (e) => { if (downOut && outside(e)) dlg.close(); });
    }

    // Theme toggle
    const themeBtn = $('btn-theme');
    themeBtn.addEventListener('click', () => {
      const isLight = document.documentElement.getAttribute('data-theme') === 'light';
      if (isLight) {
        document.documentElement.removeAttribute('data-theme');
        themeBtn.textContent = 'Light';
      } else {
        document.documentElement.setAttribute('data-theme', 'light');
        themeBtn.textContent = 'Dark';
      }
      renderBoard();
    });
  }

  // Expose tiny read-only inspection hook for automated headless Chrome verification
  window.__RULE_FORGING__ = {
    getState: () => ({
      gameIdx: app.gameIdx,
      genomeId: app.meta?.genome?.id,
      ply: app.state?.ply,
      legalMoves: app.state?.legal_moves?.length || 0,
      xrayEnabled: app.xrayEnabled,
      xraySims: app.xrayData?.total_sims || 0,
      winProbP1: app.xrayData?.seat0_win_prob,
      engineMode: engine.modeLabel,
    }),
  };

  async function bootApp() {
    wireUi();
    renderLabObservatory();
    setEngineBusy(true, 'Booting Wasm…');
    try {
      await engine.boot();
      await loadGame(0);
    } catch (err) {
      console.error('Boot error:', err);
      setEngineBusy(false, 'Wasm Error');
    }
  }

  bootApp();
})();
