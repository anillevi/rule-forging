(() => {
  'use strict';

  // =========================================================================
  // 1. CURATED METADATA, PLAIN-ENGLISH GOALS & VISUAL LEGENDS
  // =========================================================================
  const GAMES_INFO = [
    {
      idx: 0,
      title: 'Trussline',
      genomeId: 'G2-03-TRI',
      goalHtml: '<strong>WIN BY:</strong> Reaching <strong>6 captures</strong> OR trapping your rival with <strong>0 legal moves</strong>.',
      legend: [
        { sym: '+', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Deploy new piece' },
        { sym: '•', bg: 'var(--p2-soft)', fg: 'var(--p2)', label: 'Slide 1–2 (pulls enemy behind!)' },
        { sym: '✕', bg: 'var(--danger-soft)', fg: 'var(--danger)', label: 'Sandwich capture / Flip' },
        { sym: '★', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Far-rim Crown (slide 3)' }
      ],
      quickRules: [
        {
          icon: 'pull',
          title: '1. Deploy (+) or Slide (•)',
          desc: 'Drop a piece on any + socket next to yours, or slide 1–2 steps. Stepping away drags an enemy behind you into your vacated spot!'
        },
        {
          icon: 'sandwich',
          title: '2. Sandwich & Ripple Flip',
          desc: 'Pin an enemy between two allies on a line to capture it — and flip 1 adjacent enemy touching your stones!'
        },
        {
          icon: 'crown',
          title: '3. Crown at Far Rim',
          desc: 'Reach the glowing far rim to promote (★): slide up to 3 steps and resist being pulled. Hover any move to preview effects!'
        }
      ],
      rulebookHtml: `
        <p><strong>Trussline</strong> (<code>G2-03-TRI</code>, Gen 2, Score <strong>156.25</strong>) is fought across a 31-vertex geodesic triangular web with natural <strong>49.3% / 50.7%</strong> P1/P2 symmetry (no Pie Rule needed) and <strong>97.1%</strong> Deep-over-Shallow MCTS depth.</p>
        <h2>Actions on Your Turn</h2>
        <ul>
          <li><strong>Deploy Reserve (10 pieces):</strong> Click any <code>+</code> empty vertex adjacent to a friendly piece.</li>
          <li><strong>Slide &amp; Magnetic Pull:</strong> Click your piece, then click a <code>•</code> destination 1–2 steps (3 if Crowned) along a straight axis. Any equal/weaker enemy sitting 1 step directly behind your origin is magnetically pulled into your vacated vertex!</li>
        </ul>
        <h2>Captures, Ripples &amp; Promotion</h2>
        <ul>
          <li><strong>Custodial Sandwich:</strong> Flanking an enemy on opposite sides of any axis captures it (Crowned pieces lose 1 layer first).</li>
          <li><strong>Conversion Ripple:</strong> Whenever you score a capture, one adjacent enemy also touching a friendly stone flips to your color!</li>
          <li><strong>Far-Rim Promotion:</strong> Reaching the opponent's rim crowns your piece (height 2, slide range 3, immune to height-1 pulls).</li>
        </ul>
        <h2>Winning &amp; MCTS Grandmaster Tips</h2>
        <ul>
          <li><strong>Victory:</strong> First to <strong>6 captures</strong>, or leave your opponent with <strong>zero legal moves</strong>.</li>
          <li><strong>Tip:</strong> Hover over any highlighted move before clicking — the board will draw exact Pull arrows, Sandwich targets, and Flip previews live!</li>
        </ul>
      `
    },
    {
      idx: 1,
      title: 'Chasmwell',
      genomeId: 'G8-02-SQ6-CHASM-5',
      goalHtml: '<strong>WIN BY:</strong> First to <strong>5 captures</strong> — shove foes into the central Chasm, surround with 3, or detonate height-3 towers!',
      legend: [
        { sym: '+', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Deploy piece' },
        { sym: '→', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Push enemy' },
        { sym: '✕', bg: 'var(--danger-soft)', fg: 'var(--danger)', label: 'Pitfall KO / Capture' },
        { sym: '▲', bg: 'var(--success-soft)', fg: 'var(--success)', label: 'Stack (3 = Overload Blast ✦)' }
      ],
      quickRules: [
        {
          icon: 'pitfall',
          title: '1. Shove Into the Chasm',
          desc: 'Push any equal/shorter enemy 1 tile along an 8-way ray. Shoving them into the central 2×2 Chasm or off-edge scores an instant Pitfall KO!'
        },
        {
          icon: 'overload',
          title: '2. Stack to 3 → Blast (✦)',
          desc: 'Select your piece and click ▲ Stack +1 (or merge) to hit height 3: it detonates, blasting adjacent foes outward & flipping pinned ones!'
        },
        {
          icon: 'surround',
          title: '3. 3-Surround & Pie Rule',
          desc: 'Touch any enemy with 3 friendly stones to crush it. First to 5 captures wins. On Ply 1, Teal may Swap Sides.'
        }
      ],
      rulebookHtml: `
        <p><strong>Chasmwell</strong> (<code>G8-02-SQ6-CHASM-5</code>, Gen 8, Score <strong>153.24</strong>) is an 8-way arena brawl around a sunken 2×2 central abyss with <strong>100%</strong> H&gt;R, <strong>89.6%</strong> D&gt;S, <strong>51.1%</strong> Pie-balanced symmetry, and a <strong>79.6%</strong> comeback rate.</p>
        <h2>Actions on Your Turn</h2>
        <ul>
          <li><strong>Deploy / Stack Reserve (9 pieces):</strong> Click any <code>+</code> tile to deploy, OR select your piece and click <strong>▲ Stack +1 Here</strong> to raise a tower.</li>
          <li><strong>Slide &amp; Merge:</strong> Slide 1–2 tiles orthogonally or diagonally, or move onto an adjacent friendly piece to merge stacks (up to height 3).</li>
          <li><strong>Pitfall Push:</strong> Move into an adjacent enemy of equal/lesser stack height to shove it 1 tile along the ray. Pushing it off the rim or into the <strong>central 2×2 Chasm</strong> eliminates it immediately (+1 capture)!</li>
        </ul>
        <h2>Overload Cascades &amp; 3-Neighbor Surround</h2>
        <ul>
          <li><strong>Overload Cascade:</strong> Hitting stack height 3 immediately drops the stack back to 1 and blasts all adjacent enemies 1 tile away — knocking chasm/edge-backed enemies to their doom and flipping pinned height-1 enemies!</li>
          <li><strong>3-Neighbor Surround:</strong> Any enemy touched by 3+ friendly stones is captured (height-2 stacks shed 1 layer).</li>
        </ul>
      `
    },
    {
      idx: 2,
      title: 'Hexcrater',
      genomeId: 'G3-01-HEX',
      goalHtml: '<strong>WIN BY:</strong> First to <strong>30 Influence</strong> — hold the <strong>4 golden rim Sanctuaries</strong>, surround foes, &amp; unleash Overloads!',
      legend: [
        { sym: '◇', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Sanctuary (+1 Inf/turn)' },
        { sym: '+', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Deploy piece' },
        { sym: '→', bg: 'var(--p1-soft)', fg: 'var(--p1)', label: 'Shove off Sanctuary' },
        { sym: '✦', bg: 'var(--danger-soft)', fg: 'var(--danger)', label: 'Height-3 / Sanc-3 Blast' }
      ],
      quickRules: [
        {
          icon: 'sanc',
          title: '1. Control 4 Sanctuaries (◇)',
          desc: 'Score +1 Influence at turn end for each golden Sanctuary you occupy (or dominate with 2+ allies). First to 30 wins!'
        },
        {
          icon: 'push',
          title: '2. Shove & 3-Surround',
          desc: 'Push rivals off Sanctuaries into empty hexes. Touch an enemy with 3 allies for a surround capture (+2 Influence)!'
        },
        {
          icon: 'overload',
          title: '3. Overload Cascades (✦)',
          desc: 'Stack to height 3 OR hold a Sanctuary with 3 friendly neighbors to fire a shockwave that knocks crater-backed foes into the abyss!'
        }
      ],
      rulebookHtml: `
        <p><strong>Hexcrater</strong> (<code>G3-01-HEX</code>, Gen 3, Score <strong>138.90</strong>) is a crisp, zero-draw (<strong>0.0% draws</strong> across 920 games!) caldera-rim influence race with <strong>94.0%</strong> Shallow&gt;Heur, <strong>72.5%</strong> Deep&gt;Shallow, and <strong>52.9%</strong> Pie-balanced symmetry.</p>
        <h2>Actions on Your Turn</h2>
        <ul>
          <li><strong>Deploy / Stack Reserve (10 pieces):</strong> Click any <code>+</code> hex (adjacent to friendly, home arc, or directly onto a golden Sanctuary), OR select your piece and click <strong>▲ Stack +1 Here</strong>.</li>
          <li><strong>Slide &amp; Tactical Push:</strong> Slide 1–2 hexes along an axis, merge stacks, or shove an equal/shorter enemy 1 hex into an empty cell to steal their Sanctuary!</li>
        </ul>
        <h2>Influence Engine &amp; Overload Cascades</h2>
        <ul>
          <li><strong>End-of-Turn Influence (Ply ≥ 1):</strong> Gain <strong>+1 Influence</strong> for each Sanctuary you occupy, and <strong>+1</strong> for each empty Sanctuary where you have ≥ 2 adjacent pieces and strictly more than your rival.</li>
          <li><strong>Overload Cascade:</strong> Reaching stack height 3 — <em>OR</em> holding a Sanctuary with 3+ friendly neighbors — triggers an Overload shockwave that knocks rim/crater-backed enemies into the void (+2 Influence KO)!</li>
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
          if (arr.length) new Uint32Array(ex.memory.buffer, ptr, arr.length).set(arr);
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
      this.modeLabel = 'Rust Wasm Worker';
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
        this.worker.onerror = (err) => console.error('Wasm worker error:', err);
        await this.call('boot', { bytes });
        URL.revokeObjectURL(url);
        this.modeLabel = 'Rust Wasm Worker';
      } catch (_err) {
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
          } catch (e) { reject(e); }
        }, 4);
      });
    }
  }

  // =========================================================================
  // 3. APPLICATION STATE (CLEAN DEFAULTS: X-RAY OFF, FRIENDLY CLUB BOT)
  // =========================================================================
  const engine = new WasmEngineClient();
  const app = {
    gameIdx: 0,
    meta: null,
    state: null,
    mode: 'hvai',
    humanSeat: 0,
    aiTierP1: 3,
    aiTierP2: 1,       // Friendly Club (1-Ply Heuristic) default!
    xrayEnabled: false, // Clean uncluttered board on landing!
    xrayData: null,
    hintMove: null,    // Coach Hint recommendation
    selectedNode: null,
    hoveredNode: null,
    hoveredMove: null, // Exact legal move object currently hovered (or Stack+1 hover)
    moveHistory: [],   // [{ code, from, to, label, kind, seat, color, narrative }]
    viewPly: 0,
    busy: false,
    spectateRunning: false,
    spectateTimer: null,
    requestToken: 0,
    seedCounter: 1001,
    labFilter: 'all',
  };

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

  function nodeLbl(id) {
    return (app.meta && id >= 0 && app.meta.nodes[id]) ? app.meta.nodes[id].label : '';
  }

  // =========================================================================
  // 4. PLAIN-ENGLISH MOVE & EVENT NARRATOR
  // =========================================================================
  function formatMoveLabel(mv) {
    if (!app.meta || !mv) return '';
    if (mv.kind === 'swap') return 'SWAP';
    const toLbl = nodeLbl(mv.to);
    const fromLbl = nodeLbl(mv.from);
    if (mv.kind === 'place') return '+' + toLbl;
    if (mv.kind === 'stack_place') return '++' + toLbl;
    if (mv.kind === 'push') return `${fromLbl}⇒${toLbl}`;
    if (mv.kind === 'stack') return `${fromLbl}⊕${toLbl}`;
    if (mv.kind === 'capture') return `${fromLbl}×${toLbl}`;
    if (mv.kind === 'leap') return `${fromLbl}↷${toLbl}`;
    return `${fromLbl}→${toLbl}`;
  }

  function describeEventsPlain(events, wins, isFuture) {
    if (!events || events.length === 0) return wins ? (isFuture ? 'wins immediately!' : 'and won the game!') : '';
    const parts = [];
    const seen = new Set();
    for (const ev of events) {
      if (ev.type === 'swapped') parts.push(isFuture ? 'claims P1’s opening' : 'claimed P1’s opening');
      else if (ev.type === 'pulled') parts.push(`${isFuture ? 'magnetically pulls' : 'pulled'} ${nodeLbl(ev.from)} → ${nodeLbl(ev.to)}`);
      else if (ev.type === 'pushed' && ev.pitfall) parts.push(`<strong>Pitfall KO</strong> at ${nodeLbl(ev.from)} (+1 cap)`);
      else if (ev.type === 'pushed' && !ev.pitfall) parts.push(`${isFuture ? 'shoves' : 'shoved'} enemy to ${nodeLbl(ev.to)}`);
      else if (ev.type === 'captured') {
        if (ev.reason === 'pitfall') continue; // already described above
        const key = `cap-${ev.cell}`;
        if (seen.has(key)) continue;
        seen.add(key);
        const why = ev.reason === 'custodial' ? 'Sandwich capture'
          : ev.reason === 'surround' ? '3-Surround capture'
          : ev.reason === 'overload_ko' ? 'Overload Pitfall KO'
          : 'Capture';
        parts.push(`<strong>${why}</strong> on ${nodeLbl(ev.cell)}`);
      } else if (ev.type === 'cascade') {
        if (ev.kind === 'overload') parts.push(`<strong>Overload Blast</strong> from ${nodeLbl(ev.origin)}`);
        else if (ev.kind === 'ripple_flip') parts.push(`<strong>Conversion Ripple</strong> flips ${nodeLbl(ev.origin)}`);
        else parts.push(`<strong>Shockwave</strong> from ${nodeLbl(ev.origin)}`);
      } else if (ev.type === 'promoted') {
        parts.push(`<strong>Crowned ★</strong> at ${nodeLbl(ev.cell)}`);
      } else if (ev.type === 'scored' && app.meta?.genome?.win_family === 'ResourceThreshold') {
        parts.push(`<strong>+${ev.delta} Influence</strong>`);
      }
    }
    if (wins) parts.push(`<strong>WINS THE MATCH!</strong>`);
    return parts.join(' · ');
  }

  function describeMovePlain(mv, actorLabel, events, wins, isFuture) {
    const toL = nodeLbl(mv.to);
    const fromL = nodeLbl(mv.from);
    let base = '';
    if (mv.kind === 'swap') {
      base = isFuture ? 'Swap sides (Pie Rule)' : `${actorLabel} invoked <strong>Pie Rule Swap</strong>`;
    } else if (mv.kind === 'place') {
      base = isFuture ? `Deploy new piece on <strong>${toL}</strong>` : `${actorLabel} deployed on <strong>${toL}</strong>`;
    } else if (mv.kind === 'stack_place') {
      base = isFuture ? `Stack reserve (+1) onto <strong>${toL}</strong>` : `${actorLabel} reinforced <strong>${toL}</strong> (+1 stack)`;
    } else if (mv.kind === 'stack') {
      base = isFuture ? `Merge stack <strong>${fromL} → ${toL}</strong>` : `${actorLabel} merged stack <strong>${fromL} → ${toL}</strong>`;
    } else if (mv.kind === 'push') {
      base = isFuture ? `Shove <strong>${fromL} → ${toL}</strong>` : `${actorLabel} pushed <strong>${fromL} → ${toL}</strong>`;
    } else {
      base = isFuture ? `Slide <strong>${fromL} → ${toL}</strong>` : `${actorLabel} slid <strong>${fromL} → ${toL}</strong>`;
    }
    const extra = describeEventsPlain(events, wins, isFuture);
    return extra ? `${base} — ${extra}` : base;
  }

  // Classify a move's highest-priority visual badge so destinations are immediately readable
  function classifyMoveBadge(mv) {
    const pv = mv.preview || { wins: false, events: [] };
    if (pv.wins) return { sym: '★', color: 'var(--p1)', lethal: true };
    const evs = pv.events || [];
    if (evs.some((e) => e.type === 'cascade')) return { sym: '✦', color: 'var(--p1)', lethal: true };
    if (evs.some((e) => e.type === 'captured' || (e.type === 'pushed' && e.pitfall))) return { sym: '✕', color: 'var(--danger)', lethal: true };
    if (mv.kind === 'push') return { sym: '→', color: 'var(--p1)', lethal: false };
    if (mv.kind === 'stack' || mv.kind === 'stack_place') return { sym: '▲', color: 'var(--success)', lethal: false };
    if (evs.some((e) => e.type === 'pulled')) return { sym: '⇄', color: 'var(--p2)', lethal: false };
    if (mv.kind === 'place') return { sym: '+', color: 'var(--p1)', lethal: false };
    return { sym: '•', color: 'var(--p2)', lethal: false };
  }

  // =========================================================================
  // 5. GAME LIFECYCLE, UNDO, COACH HINT & MOVE EXECUTION
  // =========================================================================
  async function loadGame(idx) {
    stopSpectator();
    app.requestToken++;
    app.gameIdx = idx;
    app.selectedNode = null;
    app.hoveredNode = null;
    app.hoveredMove = null;
    app.hintMove = null;
    app.moveHistory = [];
    app.viewPly = 0;
    app.xrayData = null;

    document.querySelectorAll('.game-card-btn').forEach((btn) => {
      btn.setAttribute('aria-pressed', String(Number(btn.dataset.game) === idx));
    });

    const info = GAMES_INFO[idx];
    $('genome-id-badge').textContent = info.genomeId;
    $('goal-callout').innerHTML = info.goalHtml;
    renderQuickRules(info);
    renderLegend(info);

    setEngineBusy(true, 'Loading Wasm…');
    const { meta, state } = await engine.call('init', { gameIdx: idx });
    app.meta = meta;
    app.state = state;
    setEngineBusy(false);

    renderAll();
    if (app.xrayEnabled) await refreshXrayIfEnabled();
    maybeTriggerAiTurn();
  }

  async function executeMove(moveObj) {
    if (!app.state || app.state.outcome !== 'ongoing') return;
    const token = ++app.requestToken;

    if (app.viewPly < app.moveHistory.length) {
      app.moveHistory = app.moveHistory.slice(0, app.viewPly);
    }

    const prevSeat = app.state.active_seat;
    const prevColor = app.state.current_color;
    const isAiActor = (app.mode === 'hvai' && prevSeat !== app.humanSeat) || app.mode === 'aivai';
    const actorLabel = `${prevColor === 0 ? 'Amber' : 'Teal'}${isAiActor ? ' AI' : ''}`;
    const lbl = formatMoveLabel(moveObj);

    const newState = await engine.call('apply', { code: moveObj.code });
    if (token !== app.requestToken) return;

    const won = newState.outcome === 'win_p1' || newState.outcome === 'win_p2';
    const narrative = describeMovePlain(moveObj, actorLabel, newState.events, won, false);

    app.moveHistory.push({
      code: moveObj.code,
      from: moveObj.from,
      to: moveObj.to,
      label: lbl,
      kind: moveObj.kind,
      seat: prevSeat,
      color: prevColor,
      narrative,
    });
    app.viewPly = app.moveHistory.length;
    app.state = newState;
    app.selectedNode = null;
    app.hoveredNode = null;
    app.hoveredMove = null;
    app.hintMove = null;
    app.xrayData = null;

    renderAll();
    animateLastEvents();
    if (app.xrayEnabled) await refreshXrayIfEnabled();
    if (token !== app.requestToken) return;
    maybeTriggerAiTurn();
  }

  async function undoTurn() {
    if (app.viewPly === 0 || app.busy) return;
    stopSpectator();
    let target = app.viewPly - 1;
    // In vs AI mode, rewind back to human's turn so Undo immediately lets them replay!
    if (app.mode === 'hvai' && target > 0 && app.state.active_seat === app.humanSeat) {
      target = Math.max(0, app.viewPly - 2);
    }
    await scrubToPly(target, true);
  }

  async function requestCoachHint() {
    if (!app.state || app.state.outcome !== 'ongoing' || app.busy) return;
    const token = app.requestToken;
    setEngineBusy(true, 'Coach thinking…');
    const res = await engine.call('xray', { sims: 360, seed: nextSeed() });
    if (token !== app.requestToken) return;
    setEngineBusy(false);

    const mv = app.state.legal_moves.find((m) => m.code === res.best_move) || app.state.legal_moves[0];
    if (!mv) return;
    app.hintMove = mv;
    // If hint moves a piece, auto-select that piece so user can see all its options too!
    if (mv.from >= 0) app.selectedNode = mv.from;
    else app.selectedNode = null;

    const plain = describeMovePlain(mv, '', mv.preview?.events, mv.preview?.wins, true);
    $('coach-text').innerHTML = `<strong>Coach Hint:</strong> ${plain}`;
    $('coach-banner').hidden = false;
    renderAll();
  }

  async function scrubToPly(targetPly, truncate = false) {
    stopSpectator();
    const clamped = Math.max(0, Math.min(app.moveHistory.length, targetPly));
    if (clamped === app.viewPly && !truncate) return;
    const token = ++app.requestToken;
    if (truncate) {
      app.moveHistory = app.moveHistory.slice(0, clamped);
    }
    app.viewPly = clamped;
    app.selectedNode = null;
    app.hoveredNode = null;
    app.hoveredMove = null;
    app.hintMove = null;
    const codes = app.moveHistory.slice(0, clamped).map((h) => h.code);
    const st = await engine.call('replay', { codes });
    if (token !== app.requestToken) return;
    app.state = st;
    app.xrayData = null;
    renderAll();
    if (app.xrayEnabled) await refreshXrayIfEnabled();
  }

  function isHumanTurn() {
    if (!app.state || app.state.outcome !== 'ongoing') return false;
    if (app.viewPly < app.moveHistory.length) return true;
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
    const tierNames = ['Casual Bot', 'Club Bot', 'Master MCTS', 'Grandmaster MCTS'];

    setEngineBusy(true, `${tierNames[tier]}…`);
    const res = await engine.call('ai', { tier, sims, seed: nextSeed() });
    if (token !== app.requestToken) return;
    setEngineBusy(false);

    const chosen = app.state.legal_moves.find((m) => m.code === res.best_move) || app.state.legal_moves[0];
    if (!chosen) return;

    // Brief natural pause (320ms) so the player clearly sees their own move settle before AI replies
    app.spectateTimer = setTimeout(() => {
      if (token === app.requestToken && (app.mode !== 'aivai' || app.spectateRunning)) {
        executeMove(chosen);
      }
    }, app.mode === 'aivai' ? 480 : 320);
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
  // 6. INTUITIVE BOARD INTERACTION (HOVER TO PREVIEW, CLICK TO PLAY)
  // =========================================================================
  function resolveHoverMoveForNode(nodeId) {
    if (!app.state || app.state.outcome !== 'ongoing' || !isHumanTurn()) return null;
    const moves = app.state.legal_moves;
    if (app.selectedNode !== null) {
      const mv = moves.find((m) => m.from === app.selectedNode && m.to === nodeId);
      if (mv) return mv;
      if (nodeId === app.selectedNode) {
        return moves.find((m) => m.kind === 'stack_place' && m.to === nodeId) || null;
      }
      return moves.find((m) => m.kind === 'place' && m.to === nodeId) || null;
    }
    return moves.find((m) => m.kind === 'place' && m.to === nodeId) || null;
  }

  function handleNodeEnter(nodeId) {
    if (!app.state || app.state.outcome !== 'ongoing' || app.busy || !isHumanTurn()) return;
    if (app.hoveredNode === nodeId) return;
    app.hoveredNode = nodeId;
    app.hoveredMove = resolveHoverMoveForNode(nodeId);
    renderBoard();
    renderNarrator();
  }

  function handleNodeLeave(nodeId) {
    if (app.hoveredNode !== nodeId) return;
    app.hoveredNode = null;
    app.hoveredMove = null;
    renderBoard();
    renderNarrator();
  }

  function handleNodeClick(nodeId) {
    if (!app.state || app.state.outcome !== 'ongoing' || app.busy) return;
    if (!isHumanTurn()) return;

    const moves = app.state.legal_moves;
    const myColor = app.state.current_color;
    const cell = app.state.cells[nodeId];

    if (app.selectedNode !== null) {
      if (nodeId === app.selectedNode) {
        const sp = moves.find((m) => m.kind === 'stack_place' && m.to === nodeId);
        if (sp) { executeMove(sp); return; }
        app.selectedNode = null;
        app.hoveredMove = null;
        renderAll();
        return;
      }
      const moveFromSelected = moves.find((m) => m.from === app.selectedNode && m.to === nodeId);
      if (moveFromSelected) { executeMove(moveFromSelected); return; }

      if (cell && cell.o === myColor) {
        const hasFrom = moves.some((m) => m.from === nodeId || (m.kind === 'stack_place' && m.to === nodeId));
        if (hasFrom) {
          app.selectedNode = nodeId;
          app.hoveredMove = null;
          renderAll();
          return;
        }
      }

      const placeMove = moves.find((m) => m.kind === 'place' && m.to === nodeId);
      if (placeMove) { executeMove(placeMove); return; }

      app.selectedNode = null;
      app.hoveredMove = null;
      renderAll();
      return;
    }

    if (cell && cell.o === myColor) {
      const hasAction = moves.some((m) => m.from === nodeId || (m.kind === 'stack_place' && m.to === nodeId));
      if (hasAction) {
        app.selectedNode = nodeId;
        app.hoveredMove = null;
        renderAll();
        return;
      }
    }

    const placeMove = moves.find((m) => m.kind === 'place' && m.to === nodeId);
    if (placeMove) executeMove(placeMove);
  }

  // =========================================================================
  // 7. BESPOKE SVG BOARD RENDERING WITH LIVE TACTICAL HOVER PREVIEWS
  // =========================================================================
  function toSvgCoord(x, y) { return [x * 98, y * 98]; }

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

  function drawCalloutPill(layer, x, y, text, color) {
    const w = Math.max(20, text.length * 4.2 + 8);
    layer.appendChild(svgEl('rect', {
      x: (x - w / 2).toFixed(1), y: (y - 5.5).toFixed(1),
      width: w.toFixed(1), height: '10.5', rx: '3.2',
      fill: 'var(--surface-sunken)', stroke: color, 'stroke-width': '1',
      'pointer-events': 'none'
    }));
    const t = svgEl('text', {
      x: x.toFixed(1), y: (y + 2.1).toFixed(1), 'text-anchor': 'middle',
      fill: color, 'font-size': '5.2', 'font-family': 'var(--font-mono)', 'font-weight': '800',
      'pointer-events': 'none'
    });
    t.textContent = text;
    layer.appendChild(t);
  }

  function renderBoard() {
    const svg = $('board-svg');
    if (!app.meta || !app.state) return;
    svg.innerHTML = '';

    const meta = app.meta;
    const state = app.state;
    const family = meta.genome.topology_family;
    const r = meta.cell_radius * 98;
    const canAct = state.outcome === 'ongoing' && isHumanTurn();

    const defs = svgEl('defs');
    defs.innerHTML = `
      <marker id="arr-gold" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="5.2" markerHeight="5.2" orient="auto-start-reverse">
        <path d="M 1 1.5 L 8.5 5 L 1 8.5 z" fill="var(--p1)" />
      </marker>
      <marker id="arr-teal" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="5.2" markerHeight="5.2" orient="auto-start-reverse">
        <path d="M 1 1.5 L 8.5 5 L 1 8.5 z" fill="var(--p2)" />
      </marker>
      <marker id="arr-trail" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse">
        <path d="M 1 1.5 L 8.5 5 L 1 8.5 z" fill="var(--text-muted)" />
      </marker>
    `;
    svg.appendChild(defs);

    const legalFromSelected = new Map();
    const legalPlaces = new Map();
    const movablePieces = new Set();
    const tacticalPieces = new Set(); // Friendly pieces that currently have a capture/KO/overload/win move!
    const hoverPieceMoves = new Map();

    if (canAct) {
      for (const mv of state.legal_moves) {
        if (mv.kind === 'place') legalPlaces.set(mv.to, mv);
        if (mv.from >= 0) {
          movablePieces.add(mv.from);
          const b = classifyMoveBadge(mv);
          if (b.lethal) tacticalPieces.add(mv.from);
        } else if (mv.kind === 'stack_place') {
          movablePieces.add(mv.to);
          if (classifyMoveBadge(mv).lethal) tacticalPieces.add(mv.to);
        }
        if (app.selectedNode !== null && mv.from === app.selectedNode) {
          legalFromSelected.set(mv.to, mv);
        }
        // Soft preview of piece destinations when hovering an unselected friendly piece
        if (app.selectedNode === null && app.hoveredNode !== null && mv.from === app.hoveredNode) {
          hoverPieceMoves.set(mv.to, mv);
        }
      }
    }

    const baseLayer = svgEl('g', { id: 'layer-base' });
    const heatLayer = svgEl('g', { id: 'layer-heat' });
    const nodesLayer = svgEl('g', { id: 'layer-nodes' });
    const trailLayer = svgEl('g', { id: 'layer-trail' });
    const piecesLayer = svgEl('g', { id: 'layer-pieces' });
    const previewLayer = svgEl('g', { id: 'layer-preview' });
    const overlayLayer = svgEl('g', { id: 'layer-overlay' });
    svg.append(baseLayer, heatLayer, nodesLayer, trailLayer, piecesLayer, previewLayer, overlayLayer);

    // A. Topology Background
    if (family === 'TriangularNetwork') {
      meta.triangles.forEach(([a, b, c], idx) => {
        const [x1, y1] = toSvgCoord(meta.nodes[a].x, meta.nodes[a].y);
        const [x2, y2] = toSvgCoord(meta.nodes[b].x, meta.nodes[b].y);
        const [x3, y3] = toSvgCoord(meta.nodes[c].x, meta.nodes[c].y);
        baseLayer.appendChild(svgEl('polygon', {
          points: `${x1.toFixed(1)},${y1.toFixed(1)} ${x2.toFixed(1)},${y2.toFixed(1)} ${x3.toFixed(1)},${y3.toFixed(1)}`,
          fill: idx % 2 === 0 ? 'var(--board-tile)' : 'var(--board-tile-alt)',
          'fill-opacity': '0.55', stroke: 'var(--board-stroke)', 'stroke-width': '0.6', 'stroke-opacity': '0.55'
        }));
      });
      for (const [u, v] of meta.edges) {
        const [x1, y1] = toSvgCoord(meta.nodes[u].x, meta.nodes[u].y);
        const [x2, y2] = toSvgCoord(meta.nodes[v].x, meta.nodes[v].y);
        baseLayer.appendChild(svgEl('line', {
          x1: x1.toFixed(1), y1: y1.toFixed(1), x2: x2.toFixed(1), y2: y2.toFixed(1),
          stroke: 'var(--board-stroke)', 'stroke-width': '1.35', 'stroke-opacity': '0.85'
        }));
      }
    } else if (family === 'SquareVoidGrid') {
      for (const [vx, vy] of meta.voids) {
        const [cx, cy] = toSvgCoord(vx, vy);
        const half = r * 1.06;
        baseLayer.appendChild(svgEl('rect', {
          x: (cx - half).toFixed(1), y: (cy - half).toFixed(1),
          width: (half * 2).toFixed(1), height: (half * 2).toFixed(1), rx: '3',
          fill: 'var(--board-void)', stroke: 'var(--danger)',
          'stroke-width': '1.1', 'stroke-opacity': '0.65', 'stroke-dasharray': '3 2'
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
      baseLayer.appendChild(svgEl('rect', {
        x: '-17', y: '-5.5', width: '34', height: '11', rx: '3',
        fill: 'var(--board-void)', stroke: 'var(--danger)', 'stroke-width': '0.7', 'stroke-opacity': '0.6'
      }));
      const chasmTxt = svgEl('text', {
        x: '0', y: '2.1', 'text-anchor': 'middle', fill: 'var(--danger)', 'fill-opacity': '0.9',
        'font-size': '5.6', 'font-family': 'var(--font-mono)', 'font-weight': '700', 'letter-spacing': '1.2'
      });
      chasmTxt.textContent = 'CHASM';
      baseLayer.appendChild(chasmTxt);
    } else if (family === 'HexGrid') {
      for (const [vx, vy] of meta.voids) {
        const [cx, cy] = toSvgCoord(vx, vy);
        baseLayer.appendChild(svgEl('polygon', {
          points: hexPoints(cx, cy, r * 0.96),
          fill: 'var(--board-void)', stroke: 'var(--danger)',
          'stroke-width': '1.2', 'stroke-opacity': '0.65', 'stroke-dasharray': '3.5 2.5'
        }));
        const cTxt = svgEl('text', {
          x: cx.toFixed(1), y: (cy + 1.6).toFixed(1), 'text-anchor': 'middle',
          fill: 'var(--danger)', 'fill-opacity': '0.85',
          'font-size': '4.4', 'font-family': 'var(--font-mono)', 'font-weight': '700', 'letter-spacing': '0.8'
        });
        cTxt.textContent = 'CRATER';
        baseLayer.appendChild(cTxt);
      }
    }

    // B. Nodes / Tiles + Clear Move-Type Symbols
    const heatArr = (app.xrayEnabled && app.xrayData && app.xrayData.cell_heat) ? app.xrayData.cell_heat : null;

    for (const node of meta.nodes) {
      const [cx, cy] = toSvgCoord(node.x, node.y);
      const g = svgEl('g', { class: 'node-group', 'data-node': node.id });
      g.addEventListener('click', () => handleNodeClick(node.id));
      g.addEventListener('mouseenter', () => handleNodeEnter(node.id));
      g.addEventListener('mouseleave', () => handleNodeLeave(node.id));

      const isSelected = app.selectedNode === node.id;
      const moveTarget = legalFromSelected.get(node.id);
      const softTarget = hoverPieceMoves.get(node.id);
      const placeMv = app.selectedNode === null ? legalPlaces.get(node.id) : null;

      let strokeColor = 'var(--board-stroke)';
      let strokeW = '1.2';
      let fillColor = (node.sanctuary && family !== 'TriangularNetwork') ? 'var(--board-sanc)' : 'var(--board-tile)';

      if (family === 'TriangularNetwork') {
        if (node.far0) strokeColor = 'var(--p1)';
        else if (node.far1) strokeColor = 'var(--p2)';
      }

      if (isSelected) {
        strokeColor = 'var(--p1)';
        strokeW = '2.5';
      } else if (moveTarget) {
        const b = classifyMoveBadge(moveTarget);
        strokeColor = b.color;
        strokeW = b.lethal ? '2.4' : '1.9';
      } else if (softTarget) {
        strokeColor = classifyMoveBadge(softTarget).color;
        strokeW = '1.6';
      }

      if (family === 'HexGrid') {
        g.appendChild(svgEl('polygon', {
          class: 'tile-shape', points: hexPoints(cx, cy, r * 0.94),
          fill: fillColor, stroke: strokeColor, 'stroke-width': strokeW
        }));
      } else if (family === 'SquareVoidGrid') {
        const half = r * 0.98;
        g.appendChild(svgEl('rect', {
          class: 'tile-shape', x: (cx - half).toFixed(1), y: (cy - half).toFixed(1),
          width: (half * 2).toFixed(1), height: (half * 2).toFixed(1), rx: '3.5',
          fill: fillColor, stroke: strokeColor, 'stroke-width': strokeW
        }));
      } else {
        g.appendChild(svgEl('circle', {
          class: 'tile-shape', cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.94).toFixed(1),
          fill: fillColor, stroke: strokeColor, 'stroke-width': strokeW
        }));
      }

      // Golden Sanctuary inlaid sigil (Hexcrater)
      if (node.sanctuary && family === 'HexGrid') {
        const sr = r * 0.56;
        g.appendChild(svgEl('polygon', {
          points: `${cx},${cy - sr} ${cx + sr * 0.72},${cy} ${cx},${cy + sr} ${cx - sr * 0.72},${cy}`,
          fill: 'none', stroke: 'var(--p1)', 'stroke-width': '1.05', 'stroke-opacity': '0.85', 'pointer-events': 'none'
        }));
      }

      // Optional X-Ray Heatmap Glow (ONLY when X-Ray is ON!)
      if (heatArr && heatArr[node.id] && heatArr[node.id].v > 0) {
        const h = heatArr[node.id];
        const alpha = (0.14 + h.n * 0.44).toFixed(2);
        const hColor = h.wr >= 0.52 ? 'var(--p1)' : 'var(--p2)';
        if (family === 'HexGrid') {
          heatLayer.appendChild(svgEl('polygon', { points: hexPoints(cx, cy, r * 0.88), fill: hColor, 'fill-opacity': alpha, 'pointer-events': 'none' }));
        } else if (family === 'SquareVoidGrid') {
          const hh = r * 0.92;
          heatLayer.appendChild(svgEl('rect', { x: (cx - hh).toFixed(1), y: (cy - hh).toFixed(1), width: (hh * 2).toFixed(1), height: (hh * 2).toFixed(1), rx: '3', fill: hColor, 'fill-opacity': alpha, 'pointer-events': 'none' }));
        } else {
          heatLayer.appendChild(svgEl('circle', { cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.88).toFixed(1), fill: hColor, 'fill-opacity': alpha, 'pointer-events': 'none' }));
        }
      }

      // Clear Visual Move-Type Badges on Empty Destinations or Deployable Sockets
      if (moveTarget && !state.cells[node.id]) {
        const b = classifyMoveBadge(moveTarget);
        g.appendChild(svgEl('circle', {
          cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.42).toFixed(1),
          fill: b.color, 'fill-opacity': b.lethal ? '0.95' : '0.82',
          stroke: 'var(--surface-sunken)', 'stroke-width': '1', 'pointer-events': 'none'
        }));
        const symT = svgEl('text', {
          x: cx.toFixed(1), y: (cy + 2.3).toFixed(1), 'text-anchor': 'middle',
          fill: '#111214', 'font-size': (r * 0.56).toFixed(1),
          'font-family': 'var(--font-mono)', 'font-weight': '900', 'pointer-events': 'none'
        });
        symT.textContent = b.sym;
        g.appendChild(symT);
      } else if (softTarget && !state.cells[node.id]) {
        const b = classifyMoveBadge(softTarget);
        g.appendChild(svgEl('circle', {
          cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.28).toFixed(1),
          fill: b.color, 'fill-opacity': '0.5', 'pointer-events': 'none'
        }));
      } else if (placeMv && !state.cells[node.id]) {
        // Explicit '+' deploy socket marker (and lethal badge if placing immediately captures/wins!)
        const b = classifyMoveBadge(placeMv);
        const col = b.lethal ? b.color : (state.current_color === 0 ? 'var(--p1)' : 'var(--p2)');
        const plusT = svgEl('text', {
          x: cx.toFixed(1), y: (cy + 2.4).toFixed(1), 'text-anchor': 'middle',
          fill: col, 'fill-opacity': b.lethal ? '0.95' : '0.74',
          'font-size': (r * (b.lethal ? 0.68 : 0.62)).toFixed(1),
          'font-family': 'var(--font-mono)', 'font-weight': '800', 'pointer-events': 'none'
        });
        plusT.textContent = b.lethal ? b.sym : '+';
        g.appendChild(plusT);
      }

      // Subtle coordinate label
      const lbl = svgEl('text', {
        x: cx.toFixed(1),
        y: (cy + (family === 'TriangularNetwork' ? r * 1.48 : r * 0.72)).toFixed(1),
        'text-anchor': 'middle', fill: 'var(--text-dim)',
        'font-size': family === 'TriangularNetwork' ? '4.8' : '5.1',
        'font-family': 'var(--font-mono)', 'pointer-events': 'none'
      });
      lbl.textContent = node.label;
      g.appendChild(lbl);

      nodesLayer.appendChild(g);
    }

    // C. Last-Move Trail (So you NEVER lose track of what the AI just did!)
    if (app.viewPly > 0 && app.moveHistory[app.viewPly - 1]) {
      const last = app.moveHistory[app.viewPly - 1];
      if (last.from >= 0 && last.to >= 0) {
        const [x1, y1] = toSvgCoord(meta.nodes[last.from].x, meta.nodes[last.from].y);
        const [x2, y2] = toSvgCoord(meta.nodes[last.to].x, meta.nodes[last.to].y);
        trailLayer.appendChild(svgEl('circle', {
          cx: x1.toFixed(1), cy: y1.toFixed(1), r: (r * 0.34).toFixed(1),
          fill: 'none', stroke: 'var(--text-muted)', 'stroke-width': '1.2', 'stroke-opacity': '0.55',
          'pointer-events': 'none'
        }));
        trailLayer.appendChild(svgEl('line', {
          x1: x1.toFixed(1), y1: y1.toFixed(1), x2: x2.toFixed(1), y2: y2.toFixed(1),
          stroke: 'var(--text-muted)', 'stroke-width': '1.8', 'stroke-opacity': '0.55',
          'stroke-dasharray': '3 2', 'marker-end': 'url(#arr-trail)', 'pointer-events': 'none'
        }));
      } else if (last.to >= 0) {
        const [cx, cy] = toSvgCoord(meta.nodes[last.to].x, meta.nodes[last.to].y);
        trailLayer.appendChild(svgEl('circle', {
          cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.84).toFixed(1),
          fill: 'none', stroke: 'var(--text)', 'stroke-width': '1.2', 'stroke-opacity': '0.35',
          'pointer-events': 'none'
        }));
      }
    }

    // D. Pieces (Dual Shape + Color + Stack Height + Movable/Tactical Affordances)
    for (const node of meta.nodes) {
      const cell = state.cells[node.id];
      if (!cell) continue;
      const [cx, cy] = toSvgCoord(node.x, node.y);
      const pr = r * 0.64;
      const pg = svgEl('g', {
        class: 'piece-group', transform: `translate(${cx.toFixed(1)}, ${cy.toFixed(1)})`,
        'pointer-events': 'none'
      });

      const isP1 = cell.o === 0;
      const fill = isP1 ? 'var(--p1)' : 'var(--p2)';
      const stroke = isP1 ? 'var(--p1-deep)' : 'var(--p2-deep)';
      const isSel = app.selectedNode === node.id;
      const isMyMovable = canAct && app.selectedNode === null && movablePieces.has(node.id);
      const hasTactical = canAct && app.selectedNode === null && tacticalPieces.has(node.id);

      // Subtle selectable halo on friendly movable pieces (stronger on hover)
      if (isSel) {
        pg.appendChild(svgEl('circle', {
          cx: '0', cy: '0', r: (pr * 1.28).toFixed(1),
          fill: 'none', stroke: 'var(--text)', 'stroke-width': '1.8', 'stroke-dasharray': '3 2'
        }));
      } else if (isMyMovable && app.hoveredNode === node.id) {
        pg.appendChild(svgEl('circle', {
          cx: '0', cy: '0', r: (pr * 1.24).toFixed(1),
          fill: 'none', stroke: fill, 'stroke-width': '1.6', 'stroke-opacity': '0.85'
        }));
      } else if (hasTactical) {
        // Subtle glint ring indicating this piece has a Capture/KO/Overload available!
        pg.appendChild(svgEl('circle', {
          cx: '0', cy: '0', r: (pr * 1.2).toFixed(1),
          fill: 'none', stroke: 'var(--danger)', 'stroke-width': '1.2', 'stroke-opacity': '0.65', 'stroke-dasharray': '2 2'
        }));
      }

      const layers = Math.max(1, Math.min(3, cell.h));
      for (let ly = 0; ly < layers; ly++) {
        const yOff = -ly * 2.4;
        if (isP1) {
          pg.appendChild(svgEl('circle', { cx: '0', cy: yOff.toFixed(1), r: pr.toFixed(1), fill, stroke, 'stroke-width': '1.6' }));
        } else {
          pg.appendChild(svgEl('polygon', { points: octagonPoints(0, yOff, pr * 1.04), fill, stroke, 'stroke-width': '1.6' }));
        }
      }

      const topY = -(layers - 1) * 2.4;
      if (cell.c) {
        const star = svgEl('text', { x: '0', y: (topY + 3.2).toFixed(1), 'text-anchor': 'middle', fill: '#121316', 'font-size': (pr * 1.15).toFixed(1), 'font-weight': '700' });
        star.textContent = '★';
        pg.appendChild(star);
      } else if (layers > 1) {
        const hTxt = svgEl('text', { x: '0', y: (topY + 3.0).toFixed(1), 'text-anchor': 'middle', fill: '#101215', 'font-size': (pr * 1.05).toFixed(1), 'font-family': 'var(--font-mono)', 'font-weight': '800' });
        hTxt.textContent = String(layers);
        pg.appendChild(hTxt);
      } else if (isP1) {
        pg.appendChild(svgEl('circle', { cx: '0', cy: topY.toFixed(1), r: (pr * 0.42).toFixed(1), fill: 'none', stroke: '#1c1508', 'stroke-width': '1.3', 'stroke-opacity': '0.65' }));
      } else {
        const d = pr * 0.46;
        pg.appendChild(svgEl('polygon', { points: `0,${topY - d} ${d},${topY} 0,${topY + d} ${-d},${topY}`, fill: 'none', stroke: '#072b27', 'stroke-width': '1.3', 'stroke-opacity': '0.75' }));
      }

      // If this occupied cell is a legal Push or Stack target for the selected piece, draw crisp badge on top!
      const occTarget = legalFromSelected.get(node.id);
      if (occTarget) {
        const b = classifyMoveBadge(occTarget);
        pg.appendChild(svgEl('circle', {
          cx: (pr * 0.72).toFixed(1), cy: (-pr * 0.72).toFixed(1), r: '5.5',
          fill: b.color, stroke: 'var(--surface-sunken)', 'stroke-width': '1'
        }));
        const bt = svgEl('text', {
          x: (pr * 0.72).toFixed(1), y: (-pr * 0.72 + 2.1).toFixed(1), 'text-anchor': 'middle',
          fill: '#111214', 'font-size': '6.5', 'font-family': 'var(--font-mono)', 'font-weight': '900'
        });
        bt.textContent = b.sym;
        pg.appendChild(bt);
      }

      piecesLayer.appendChild(pg);
    }

    // E. LIVE 0ms TACTICAL HOVER PREVIEW (OR COACH HINT OVERLAY!)
    const activePreviewMv = app.hoveredMove || app.hintMove;
    if (activePreviewMv && canAct) {
      const mv = activePreviewMv;
      const pv = mv.preview || { wins: false, events: [] };
      const isHintOnly = !app.hoveredMove && Boolean(app.hintMove);

      // 1. Primary move vector or placement ghost
      if (mv.from >= 0 && mv.to >= 0) {
        const [x1, y1] = toSvgCoord(meta.nodes[mv.from].x, meta.nodes[mv.from].y);
        const [x2, y2] = toSvgCoord(meta.nodes[mv.to].x, meta.nodes[mv.to].y);
        previewLayer.appendChild(svgEl('line', {
          x1: x1.toFixed(1), y1: y1.toFixed(1), x2: x2.toFixed(1), y2: y2.toFixed(1),
          stroke: 'var(--p1)', 'stroke-width': '2.6', 'stroke-dasharray': isHintOnly ? '5 3' : 'none',
          'marker-end': 'url(#arr-gold)', 'pointer-events': 'none'
        }));
      } else if (mv.to >= 0) {
        const [cx, cy] = toSvgCoord(meta.nodes[mv.to].x, meta.nodes[mv.to].y);
        previewLayer.appendChild(svgEl('circle', {
          cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.76).toFixed(1),
          fill: state.current_color === 0 ? 'var(--p1)' : 'var(--p2)', 'fill-opacity': '0.26',
          stroke: 'var(--p1)', 'stroke-width': '2.2', 'stroke-dasharray': '4 2', 'pointer-events': 'none'
        }));
      }

      // 2. Exact Rust-verified consequence previews (Pull, Push, Pitfall KO, Capture, Overload, Flip, Crown)
      for (const ev of (pv.events || [])) {
        if (ev.type === 'pulled') {
          const [px1, py1] = toSvgCoord(meta.nodes[ev.from].x, meta.nodes[ev.from].y);
          const [px2, py2] = toSvgCoord(meta.nodes[ev.to].x, meta.nodes[ev.to].y);
          previewLayer.appendChild(svgEl('line', {
            x1: px1.toFixed(1), y1: py1.toFixed(1), x2: px2.toFixed(1), y2: py2.toFixed(1),
            stroke: 'var(--p2)', 'stroke-width': '2.4', 'stroke-dasharray': '3 2',
            'marker-end': 'url(#arr-teal)', 'pointer-events': 'none'
          }));
          drawCalloutPill(previewLayer, (px1 + px2) / 2, (py1 + py2) / 2 - 7, 'PULL', 'var(--p2)');
        } else if (ev.type === 'pushed') {
          const [px1, py1] = toSvgCoord(meta.nodes[ev.from].x, meta.nodes[ev.from].y);
          if (ev.pitfall) {
            previewLayer.appendChild(svgEl('circle', {
              cx: px1.toFixed(1), cy: py1.toFixed(1), r: (r * 0.85).toFixed(1),
              fill: 'var(--danger)', 'fill-opacity': '0.28', stroke: 'var(--danger)', 'stroke-width': '2.2', 'pointer-events': 'none'
            }));
            drawCalloutPill(previewLayer, px1, py1 - r * 0.9, 'PITFALL KO!', 'var(--danger)');
          } else if (ev.to >= 0) {
            const [px2, py2] = toSvgCoord(meta.nodes[ev.to].x, meta.nodes[ev.to].y);
            previewLayer.appendChild(svgEl('line', {
              x1: px1.toFixed(1), y1: py1.toFixed(1), x2: px2.toFixed(1), y2: py2.toFixed(1),
              stroke: 'var(--p1)', 'stroke-width': '2.2', 'marker-end': 'url(#arr-gold)', 'pointer-events': 'none'
            }));
            drawCalloutPill(previewLayer, px2, py2 - r * 0.85, 'PUSH', 'var(--p1)');
          }
        } else if (ev.type === 'captured' && ev.reason !== 'pitfall') {
          const [cx, cy] = toSvgCoord(meta.nodes[ev.cell].x, meta.nodes[ev.cell].y);
          previewLayer.appendChild(svgEl('circle', {
            cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.82).toFixed(1),
            fill: 'var(--danger)', 'fill-opacity': '0.24', stroke: 'var(--danger)', 'stroke-width': '2.2', 'pointer-events': 'none'
          }));
          drawCalloutPill(previewLayer, cx, cy - r * 0.9, ev.reason === 'overload_ko' ? 'BLAST KO!' : 'CAPTURE', 'var(--danger)');
        } else if (ev.type === 'cascade') {
          const [cx, cy] = toSvgCoord(meta.nodes[ev.origin].x, meta.nodes[ev.origin].y);
          previewLayer.appendChild(svgEl('circle', {
            cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 1.15).toFixed(1),
            fill: 'none', stroke: 'var(--p1)', 'stroke-width': '2', 'stroke-dasharray': '4 2.5', 'pointer-events': 'none'
          }));
          drawCalloutPill(previewLayer, cx, cy - r * 1.05, ev.kind === 'overload' ? 'OVERLOAD!' : 'FLIP!', 'var(--p1)');
        } else if (ev.type === 'promoted') {
          const [cx, cy] = toSvgCoord(meta.nodes[ev.cell].x, meta.nodes[ev.cell].y);
          drawCalloutPill(previewLayer, cx, cy - r * 0.9, 'CROWN ★', 'var(--success)');
        }
      }

      if (pv.wins && mv.to >= 0) {
        const [cx, cy] = toSvgCoord(meta.nodes[mv.to].x, meta.nodes[mv.to].y);
        drawCalloutPill(previewLayer, cx, cy + r * 0.95, 'WINNING MOVE ★', 'var(--success)');
      }
    }

    // F. Grandmaster X-Ray Overlay (ONLY when user enables X-Ray!)
    if (app.xrayEnabled && app.xrayData) {
      if (!app.hoveredMove && app.xrayData.pv && app.xrayData.pv.length > 0) {
        const best = app.xrayData.pv[0];
        if (best.from >= 0 && best.to >= 0) {
          const [x1, y1] = toSvgCoord(meta.nodes[best.from].x, meta.nodes[best.from].y);
          const [x2, y2] = toSvgCoord(meta.nodes[best.to].x, meta.nodes[best.to].y);
          overlayLayer.appendChild(svgEl('line', {
            x1: x1.toFixed(1), y1: y1.toFixed(1), x2: x2.toFixed(1), y2: y2.toFixed(1),
            stroke: 'var(--p1)', 'stroke-width': '2.3', 'stroke-dasharray': '4 2.5',
            'marker-end': 'url(#arr-gold)', 'pointer-events': 'none'
          }));
        } else if (best.to >= 0) {
          const [cx, cy] = toSvgCoord(meta.nodes[best.to].x, meta.nodes[best.to].y);
          overlayLayer.appendChild(svgEl('circle', {
            cx: cx.toFixed(1), cy: cy.toFixed(1), r: (r * 0.78).toFixed(1),
            fill: 'none', stroke: 'var(--p1)', 'stroke-width': '2.2', 'stroke-dasharray': '4 2', 'pointer-events': 'none'
          }));
        }
      }

      if (heatArr) {
        const ranked = heatArr
          .map((h, i) => ({ id: i, v: h.v }))
          .filter((h) => h.v >= 8)
          .sort((a, b) => b.v - a.v)
          .slice(0, 5);
        for (const item of ranked) {
          const [cx, cy] = toSvgCoord(meta.nodes[item.id].x, meta.nodes[item.id].y);
          const bx = cx + r * 0.52;
          const by = cy - r * 0.52;
          overlayLayer.appendChild(svgEl('rect', {
            x: (bx - 8).toFixed(1), y: (by - 4.8).toFixed(1), width: '16', height: '9.5', rx: '3',
            fill: 'var(--surface-sunken)', stroke: 'var(--p1)', 'stroke-width': '0.8', 'pointer-events': 'none'
          }));
          const vt = svgEl('text', {
            x: bx.toFixed(1), y: (by + 2.3).toFixed(1), 'text-anchor': 'middle',
            fill: 'var(--p1)', 'font-size': '5.4', 'font-family': 'var(--font-mono)', 'font-weight': '700', 'pointer-events': 'none'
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
  // 8. HUD, NARRATOR, PLAY-BY-PLAY, LEGEND, X-RAY & SCRUBBER RENDERING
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
        <div><h3>${r.title}</h3><p>${r.desc}</p></div>
      </div>
    `).join('');
  }

  function renderLegend(info) {
    $('board-legend').innerHTML = info.legend.map((item) => `
      <span class="legend-item">
        <span class="legend-dot" style="background:${item.bg};color:${item.fg}">${item.sym}</span>
        <span>${item.label}</span>
      </span>
    `).join('');
  }

  function renderNarrator() {
    const box = $('narrator-box');
    const badge = $('narrator-badge');
    const text = $('narrator-text');
    box.classList.remove('preview-active', 'preview-lethal');

    if (!app.state) return;

    // 1. Live Hover Preview takes top priority!
    if (app.hoveredMove && app.state.outcome === 'ongoing' && isHumanTurn()) {
      const mv = app.hoveredMove;
      const b = classifyMoveBadge(mv);
      box.classList.add(b.lethal ? 'preview-lethal' : 'preview-active');
      badge.textContent = mv.preview?.wins ? 'WINNING MOVE' : (b.lethal ? 'TACTICAL HIT' : 'PREVIEW');
      text.innerHTML = describeMovePlain(mv, '', mv.preview?.events, mv.preview?.wins, true);
      return;
    }

    // 2. Hovering an unselected friendly piece
    if (app.selectedNode === null && app.hoveredNode !== null && app.state.outcome === 'ongoing' && isHumanTurn()) {
      const c = app.state.cells[app.hoveredNode];
      if (c && c.o === app.state.current_color) {
        const fromCnt = app.state.legal_moves.filter((m) => m.from === app.hoveredNode).length;
        const canStack = app.state.legal_moves.some((m) => m.kind === 'stack_place' && m.to === app.hoveredNode);
        badge.textContent = nodeLbl(app.hoveredNode);
        text.innerHTML = `Click to select <strong>${nodeLbl(app.hoveredNode)}</strong> (${fromCnt} move${fromCnt === 1 ? '' : 's'}${canStack ? ' + Stack +1 available' : ''}).`;
        return;
      }
    }

    // 3. Game over
    if (app.state.outcome !== 'ongoing') {
      badge.textContent = 'FINISHED';
      const last = app.moveHistory[app.viewPly - 1];
      text.innerHTML = last ? last.narrative : 'Match complete. Press <strong>New Match</strong> or scrub Move History.';
      return;
    }

    // 4. Piece currently selected
    if (app.selectedNode !== null) {
      const lbl = nodeLbl(app.selectedNode);
      const sp = app.state.legal_moves.find((m) => m.kind === 'stack_place' && m.to === app.selectedNode);
      badge.textContent = `SELECTED ${lbl}`;
      text.innerHTML = sp
        ? `Hover any glowing target to preview a slide/push/merge — or click <strong>▲ Stack +1 Here</strong> to reinforce ${lbl}.`
        : `Hover any glowing target to preview what happens, then click to move <strong>${lbl}</strong>.`;
      return;
    }

    // 5. Default contextual guidance (including what AI just did!)
    const last = app.viewPly > 0 ? app.moveHistory[app.viewPly - 1] : null;
    if (last && isHumanTurn()) {
      badge.textContent = 'YOUR TURN';
      text.innerHTML = `${last.narrative}. Now click a <strong>+</strong> socket or one of your pieces.`;
    } else if (isHumanTurn()) {
      const cName = app.state.current_color === 0 ? 'Amber' : 'Teal';
      badge.textContent = 'YOUR TURN';
      text.innerHTML = `Hover any <strong>+</strong> socket to deploy (${app.state.reserves[app.state.current_color]} left), click your <strong>${cName} piece</strong> to move, or press <strong>Coach Hint</strong>.`;
    } else {
      badge.textContent = 'AI TURN';
      text.innerHTML = 'Opponent is calculating its move…';
    }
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
      const who = (app.mode === 'hvai' && activeSeat === app.humanSeat) ? 'Your Turn' : `${colorNames[activeColor]} (${seatNames[activeSeat]})`;
      txt.textContent = `${who} · ${colorNames[activeColor]}${s.swapped ? ' (Swapped)' : ''}`;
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

    const swapMove = s.legal_moves.find((m) => m.kind === 'swap');
    $('pie-banner').hidden = !Boolean(swapMove && s.outcome === 'ongoing' && isHumanTurn());
    $('coach-banner').hidden = !Boolean(app.hintMove && s.outcome === 'ongoing');

    updateActionButtons();
  }

  function updateActionButtons() {
    $('btn-undo').disabled = app.viewPly === 0 || app.busy;
    $('btn-hint').disabled = !app.state || app.state.outcome !== 'ongoing' || app.busy || !isHumanTurn();

    const stackBtn = $('btn-stack-selected');
    const deselBtn = $('btn-deselect');
    if (app.selectedNode !== null && app.state && app.state.outcome === 'ongoing' && isHumanTurn()) {
      deselBtn.hidden = false;
      const sp = app.state.legal_moves.find((m) => m.kind === 'stack_place' && m.to === app.selectedNode);
      stackBtn.hidden = !sp;
      if (sp) {
        const triggersBlast = (sp.preview?.events || []).some((e) => e.type === 'cascade');
        stackBtn.textContent = triggersBlast
          ? `✦ Stack +1 → Overload Blast!`
          : `▲ Stack +1 on ${nodeLbl(app.selectedNode)}`;
      }
    } else {
      stackBtn.hidden = true;
      deselBtn.hidden = true;
    }
  }

  function renderXrayPanel() {
    const btn = $('btn-xray-toggle');
    btn.setAttribute('aria-pressed', String(app.xrayEnabled));
    btn.classList.toggle('active-toggle', app.xrayEnabled);
    btn.textContent = app.xrayEnabled ? 'X-Ray: ON' : 'X-Ray: OFF';

    $('xray-off-card').hidden = app.xrayEnabled;
    $('xray-body').hidden = !app.xrayEnabled;
    if (!app.xrayEnabled) return;

    const d = app.xrayData;
    if (!d) {
      $('pv-list').innerHTML = '<span class="pv-chip">Running MCTS…</span>';
      $('top-moves-list').innerHTML = '';
      return;
    }

    const p1Pct = Math.round(d.seat0_win_prob * 1000) / 10;
    const p2Pct = Math.round((100 - p1Pct) * 10) / 10;
    $('winbar-p1-label').textContent = `P1 ${p1Pct.toFixed(1)}%`;
    $('winbar-p2-label').textContent = `P2 ${p2Pct.toFixed(1)}%`;
    $('xray-sims-label').textContent = `${d.total_sims} sims`;
    $('winbar-p1-fill').style.width = `${Math.max(2, Math.min(98, p1Pct))}%`;
    $('winbar-meter').setAttribute('aria-valuenow', String(Math.round(p1Pct)));

    if (d.pv && d.pv.length > 0) {
      $('pv-list').innerHTML = d.pv.map((m, idx) => {
        const lbl = m.kind === 'swap' ? 'SWAP'
          : m.from_label ? `${m.from_label}→${m.to_label}` : `+${m.to_label}`;
        return `<span class="pv-chip ${idx === 0 ? 'first' : ''}">${idx + 1}. ${lbl}</span>`;
      }).join('');
    } else {
      $('pv-list').innerHTML = '<span class="pv-chip">Terminal position</span>';
    }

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

  function renderPlayByPlayAndScrubber() {
    const total = app.moveHistory.length;
    $('ply-counter').textContent = `Ply ${app.viewPly} / ${total}`;
    const slider = $('history-slider');
    slider.max = String(total);
    slider.value = String(app.viewPly);

    $('btn-hist-start').disabled = app.viewPly === 0;
    $('btn-hist-prev').disabled = app.viewPly === 0;
    $('btn-hist-next').disabled = app.viewPly >= total;
    $('btn-hist-end').disabled = app.viewPly >= total;

    // Plain-English Play-by-Play Feed (latest 4 moves up to viewPly, newest first!)
    const feed = $('playbyplay-feed');
    const slice = app.moveHistory.slice(0, app.viewPly);
    if (slice.length === 0) {
      feed.innerHTML = '<div class="pbp-item">Match ready. Hover any tile to preview moves, or click <strong>Coach Hint</strong> for an opening suggestion.</div>';
    } else {
      feed.innerHTML = slice.slice(-4).reverse().map((h, idx) => {
        const plyNo = slice.length - idx;
        return `<div class="pbp-item ${idx === 0 ? 'latest' : ''}"><span class="mono" style="color:var(--text-dim)">#${plyNo}</span> ${h.narrative}</div>`;
      }).join('');
    }

    const list = $('history-list');
    if (total === 0) {
      list.innerHTML = '<span style="font-size:0.75rem;color:var(--text-dim)">No moves yet.</span>';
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
    $('label-ai-p2').textContent = app.mode === 'aivai' ? 'Teal (P2) Bot' : 'Opponent Difficulty';

    const specBtn = $('btn-spectate-toggle');
    specBtn.hidden = app.mode !== 'aivai';
    specBtn.textContent = app.spectateRunning ? 'Pause AI' : 'Start AI';
    specBtn.classList.toggle('active-toggle', app.spectateRunning);
  }

  function renderAll() {
    renderStatusBar();
    renderBoard();
    renderNarrator();
    renderXrayPanel();
    renderPlayByPlayAndScrubber();
    updateModeControls();
  }

  // =========================================================================
  // 9. EVOLUTION LAB OBSERVATORY TAB (54 GENOMES, 10,312 GAMES)
  // =========================================================================
  function renderLabObservatory() {
    const data = window.__EVOLUTION_DATA__;
    if (!data) return;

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
    for (const s of [-100, 0, 50, 100, 150]) {
      const yy = yOf(s).toFixed(1);
      svgParts.push(`<line x1="${padL}" y1="${yy}" x2="${W - padR}" y2="${yy}" stroke="var(--border)" stroke-width="1" stroke-dasharray="${s === 100 ? '4 3' : '2 4'}"/>`);
      svgParts.push(`<text x="${padL - 7}" y="${Number(yy) + 3.5}" text-anchor="end" fill="var(--text-dim)" font-size="10" font-family="var(--font-mono)">${s}</text>`);
    }
    for (let g = 0; g <= 8; g++) {
      const xx = xOf(g, 0).toFixed(1);
      svgParts.push(`<text x="${xx}" y="${H - 10}" text-anchor="middle" fill="var(--text-muted)" font-size="10.5" font-family="var(--font-mono)">G${g}</text>`);
    }
    const yPass = yOf(130).toFixed(1);
    svgParts.push(`<rect x="${padL}" y="${padT}" width="${W - padL - padR}" height="${Number(yPass) - padT}" fill="var(--success)" fill-opacity="0.06"/>`);
    svgParts.push(`<text x="${W - padR - 4}" y="${padT + 12}" text-anchor="end" fill="var(--success)" font-size="10" font-family="var(--font-mono)">7-GATE SURVIVAL ZONE</text>`);

    for (const c of cands) {
      const dst = posMap.get(c.genome.id);
      const isChamp = champIds.has(c.genome.id);
      for (const pid of c.genome.parents || []) {
        const src = posMap.get(pid);
        if (!src || !dst) continue;
        svgParts.push(`<line x1="${src.x.toFixed(1)}" y1="${src.y.toFixed(1)}" x2="${dst.x.toFixed(1)}" y2="${dst.y.toFixed(1)}" stroke="${isChamp ? 'var(--p1)' : 'var(--border-strong)'}" stroke-width="${isChamp ? 1.8 : 0.8}" stroke-opacity="${isChamp ? 0.9 : 0.35}"/>`);
      }
    }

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
        b.addEventListener('click', () => { app.labFilter = b.dataset.filter; renderFilters(); renderLedgerTable(); });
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
        const badge = m.passed_all_gates ? '<span class="badge pass">PASS</span>'
          : m.stage_reached === 0 ? '<span class="badge clone">CLONE BLOCKED</span>'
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
  // 10. EVENT WIRING
  // =========================================================================
  function toggleXray(val) {
    app.xrayEnabled = typeof val === 'boolean' ? val : !app.xrayEnabled;
    refreshXrayIfEnabled();
  }

  function wireUi() {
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

    document.querySelectorAll('.game-card-btn').forEach((btn) => {
      btn.addEventListener('click', () => loadGame(Number(btn.dataset.game)));
    });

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
    $('btn-undo').addEventListener('click', () => undoTurn());
    $('btn-hint').addEventListener('click', () => requestCoachHint());
    $('btn-play-hint').addEventListener('click', () => { if (app.hintMove) executeMove(app.hintMove); });
    $('btn-dismiss-hint').addEventListener('click', () => { app.hintMove = null; renderAll(); });

    $('btn-deselect').addEventListener('click', () => {
      app.selectedNode = null;
      app.hoveredMove = null;
      renderAll();
    });

    const stackBtn = $('btn-stack-selected');
    stackBtn.addEventListener('click', () => {
      if (app.selectedNode === null || !app.state) return;
      const sp = app.state.legal_moves.find((m) => m.kind === 'stack_place' && m.to === app.selectedNode);
      if (sp) executeMove(sp);
    });
    stackBtn.addEventListener('mouseenter', () => {
      if (app.selectedNode === null || !app.state) return;
      const sp = app.state.legal_moves.find((m) => m.kind === 'stack_place' && m.to === app.selectedNode);
      if (sp) { app.hoveredMove = sp; renderBoard(); renderNarrator(); }
    });
    stackBtn.addEventListener('mouseleave', () => {
      app.hoveredMove = null; renderBoard(); renderNarrator();
    });

    $('btn-spectate-toggle').addEventListener('click', () => {
      if (app.spectateRunning) stopSpectator();
      else { app.spectateRunning = true; updateModeControls(); maybeTriggerAiTurn(); }
    });

    $('btn-pie-swap').addEventListener('click', () => {
      if (!app.state) return;
      const sw = app.state.legal_moves.find((m) => m.kind === 'swap');
      if (sw) executeMove(sw);
    });

    // X-Ray toggle buttons (toolbar + right panel)
    $('btn-xray-toggle').addEventListener('click', () => toggleXray());
    $('btn-xray-enable').addEventListener('click', () => toggleXray(true));
    $('btn-xray-disable').addEventListener('click', () => toggleXray(false));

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

  window.__RULE_FORGING__ = {
    getState: () => ({
      gameIdx: app.gameIdx,
      genomeId: app.meta?.genome?.id,
      ply: app.state?.ply,
      legalMoves: app.state?.legal_moves?.length || 0,
      hasPreviews: Boolean(app.state?.legal_moves?.[0]?.preview),
      xrayEnabled: app.xrayEnabled,
      xraySims: app.xrayData?.total_sims || 0,
      hintActive: Boolean(app.hintMove),
      selectedNode: app.selectedNode,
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
