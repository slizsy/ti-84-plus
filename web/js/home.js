'use strict';
/* ===== Home screen: 8x16 character buffer, entry line, evaluation ===== */

const CMDS = {};
const ANS_OPS = new Set(['+', '-', '*', '/', '^', '²', '⁻¹', '→', '!', '³', 'ᵀ', '°', 'ʳ', '%', ' nPr ', ' nCr ', 'ˣ√',
  '▶Frac', '▶Dec', '▶DMS', '=', '≠', '>', '≥', '<', '≤', ' and ', ' or ', ' xor ']);

const Home = {
  grid: null, row: 0, line: new Line(), entryIdx: -1, hasAns: false, rcl: false, prompt: '',
  blank() { return Array(16).fill(' '); },
  clearScreen() { this.grid = Array.from({ length: 8 }, () => this.blank()); this.row = 0; },
  putRow(cs, right) {
    if (this.row >= 8) { this.grid.shift(); this.grid.push(this.blank()); this.row = 7; }
    const r = this.grid[this.row];
    const start = right ? Math.max(0, 16 - cs.length) : 0;
    for (let i = 0; i < cs.length && start + i < 16; i++) r[start + i] = cs[i];
    this.row++;
  },
  printLeft(s) {
    const cs = chars(s);
    if (!cs.length) { this.putRow([]); return; }
    for (let i = 0; i < cs.length; i += 16) this.putRow(cs.slice(i, i + 16));
  },
  printRight(s) {
    let cs = chars(s);
    if (cs.length > 16) cs = cs.slice(0, 15).concat('…');
    this.putRow(cs, true);
  },
  printValue(v, how) {
    if (isStr(v)) { this.printLeft(v); return; }
    if (isMat(v)) {
      const lines = fmtMatLines(v, how);
      const w = Math.max(...lines.map(clen));
      for (const l of lines) { let cs = chars(l); if (w > 16) cs = cs.slice(0, 15).concat('…'); else cs = Array(w - cs.length).fill(' ').concat(cs); this.putRow(cs, true); }
      return;
    }
    this.printRight(fmtVal(v, how));
  },
  enter() { },

  render() {
    if (!this.grid) this.clearScreen();
    const active = !(App.prog && App.prog.running && !App.prog.wait);
    const pre = this.prompt || '';
    const need = active ? rowsFor(pre, this.line, true) : 0;
    let off = Math.max(0, this.row + need - 8);
    for (let r = 0; r < 8; r++) {
      const g = this.grid[r + off];
      if (!g) continue;
      for (let c = 0; c < 16; c++) if (g[c] !== ' ') LCD.cell(r, c, g[c]);
    }
    if (active) drawWrapped(this.row - off, pre, this.line, true);
  },

  ins(tok) {
    if (this.rcl) { this.rcl = false; this.line.recall(tok); return; }
    if (this.line.empty && this.hasAns && ANS_OPS.has(tok) && !(App.prog && App.prog.wait)) this.line.ins('Ans');
    this.line.ins(tok);
  },

  key(a) {
    if (this.rcl && a.startsWith('#') && a !== '#VARS' && a !== '#LIST' && a !== '#MATRIX') this.rcl = false;
    switch (a) {
      case '#ENTER': this.run(); return true;
      case '#CLEAR':
        if (!this.line.empty) this.line.clear();
        else if (!(App.prog && App.prog.wait)) this.clearScreen();
        return true;
      case '#ENTRY': {
        const E = S.entries;
        if (!E.length) return true;
        this.entryIdx = this.entryIdx <= 0 ? E.length - 1 : this.entryIdx - 1;
        this.line.set(E[this.entryIdx]);
        return true;
      }
      case '#UP': if (this.line.c >= 16) this.line.c -= 16; return true;
      case '#DOWN': this.line.c = Math.min(this.line.t.length, this.line.c + 16); return true;
      case '#SOLVE': App.show(Solver.open()); return true;
    }
    if (!a.startsWith('#')) { this.ins(a); return true; }
    return this.line.edit(a);
  },

  commitInput(pre, toks) {
    const cs = chars(pre + toks.join(''));
    if (!cs.length) { this.putRow([]); return; }
    for (let i = 0; i < cs.length; i += 16) this.putRow(cs.slice(i, i + 16));
  },
  snapshot() { return { g: this.grid.map(r => r.slice()), row: this.row }; },
  restore(s) { this.grid = s.g; this.row = s.row; },

  run() {
    App.insert = false;
    this.entryIdx = -1;
    let toks = this.line.t.slice();
    const P = App.prog;
    if (P && P.wait === 'input') {
      this.commitInput(this.prompt, toks);
      this.prompt = '';
      this.line.clear();
      P.resume(toks);
      return;
    }
    if (!toks.length) {
      if (!S.entries.length) return;
      toks = S.entries[S.entries.length - 1].slice();
    } else {
      S.entries.push(toks.slice());
      if (S.entries.length > 30) S.entries.shift();
    }
    const snap = this.snapshot();
    this.commitInput('', toks);
    this.line.clear();
    if (toks.length === 1 && toks[0].startsWith('prgm')) { Prgm.runFromHome(toks[0].slice(4)); return; }
    try {
      let res = null;
      for (const st of splitStmts(toks)) if (st.length) res = runStmt(st);
      this.hasAns = true;
      if (res) this.show(res);
    } catch (e) {
      this.restore(snap);
      App.error(e, () => { App.show(Home); this.line.set(toks); if (e.pos !== undefined) this.line.c = Math.min(e.pos, toks.length); });
    }
  },
  show(res) {
    const v = res.v;
    if (res.cmd) {
      if (v === 'GRAPH') { App.show(Graph); return; }
      if (v === 'TABLE') { App.show(Table); return; }
      if (v === null || v === '') return;
      if (isList(v) && isStr(v[0])) {
        if (v.length > 8) App.show(new OutputScr(v));
        else { this.clearScreen(); v.forEach(l => this.printLeft(l)); }
        return;
      }
      this.printRight(String(v));
      return;
    }
    this.printValue(v, res.conv);
  },
};

/* ---------- general commands ---------- */
function cmd(name, run) { CMDS[name] = { run }; }
const evArgs = args => args.map(ev);
const modeCmd = (name, f) => cmd(name, () => { f(); Graph.dirty = true; return 'Done'; });

cmd('ClrHome', () => { Home.clearScreen(); return ''; });
cmd('Disp ', args => {
  for (const v of evArgs(args)) Home.printValue(v);
  return App.prog && App.prog.running ? '' : 'Done';
});
cmd('Output(', args => {
  const [r, c, v] = evArgs(args);
  if (!Number.isInteger(r) || !Number.isInteger(c) || r < 1 || r > 8 || c < 1 || c > 16) err('DOMAIN');
  const s = isStr(v) ? v : fmtVal(v);
  const cs = chars(s);
  let rr = r - 1, cc = c - 1;
  for (const ch of cs) { if (rr > 7) break; Home.grid[rr][cc] = ch; if (++cc > 15) { cc = 0; rr++; } }
  return '';
});
cmd('Fill(', args => {
  const v = M.num(ev(args[0])), t = args[1];
  if (!t || t.t !== 'lvar') err('SYNTAX');
  S.lists[t.n] = S.lists[t.n].map(() => v);
  return 'Done';
});
cmd('FnOn ', args => { setFn(args, true); return 'Done'; });
cmd('FnOff ', args => { setFn(args, false); return 'Done'; });
function setFn(args, on) {
  const ns = args.length ? evArgs(args) : [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];
  for (const n of ns) { if (!Number.isInteger(n) || n < 0 || n > 9) err('DOMAIN'); S.Y[(n + 9) % 10].on = on; }
  Graph.dirty = true;
}
cmd('PlotsOn ', args => { setPlots(args, true); return 'Done'; });
cmd('PlotsOff ', args => { setPlots(args, false); return 'Done'; });
function setPlots(args, on) {
  const ns = args.length ? evArgs(args) : [1, 2, 3];
  for (const n of ns) { if (n < 1 || n > 3) err('DOMAIN'); S.plots[n - 1].on = on; }
  Graph.dirty = true;
}
modeCmd('Radian', () => S.mode.angle = 'RADIAN');
modeCmd('Degree', () => S.mode.angle = 'DEGREE');
modeCmd('Normal', () => S.mode.notation = 'NORMAL');
modeCmd('Sci', () => S.mode.notation = 'SCI');
modeCmd('Eng', () => S.mode.notation = 'ENG');
modeCmd('Float', () => S.mode.float = -1);
cmd('Fix ', args => { const n = M.int(ev(args[0])); if (n < 0 || n > 9) err('DOMAIN'); S.mode.float = n; return 'Done'; });
modeCmd('Connected', () => S.mode.draw = 'CONNECTED');
modeCmd('Dot', () => S.mode.draw = 'DOT');
modeCmd('GridOn', () => S.fmt.grid = true); modeCmd('GridOff', () => S.fmt.grid = false);
modeCmd('AxesOn', () => S.fmt.axes = true); modeCmd('AxesOff', () => S.fmt.axes = false);
modeCmd('CoordOn', () => S.fmt.coord = true); modeCmd('CoordOff', () => S.fmt.coord = false);
modeCmd('LabelOn', () => S.fmt.label = true); modeCmd('LabelOff', () => S.fmt.label = false);
modeCmd('ExprOn', () => S.fmt.expr = true); modeCmd('ExprOff', () => S.fmt.expr = false);
cmd('DelVar ', args => {
  for (const a of args) {
    if (a.t === 'var') delete S.vars[a.n];
    else if (a.t === 'lvar') S.lists[a.n] = [];
    else if (a.t === 'mvar') delete S.mats[a.n];
    else err('SYNTAX');
  }
  return 'Done';
});
cmd('ClrAllLists', () => { for (const n of LISTS) S.lists[n] = []; return 'Done'; });

/* ---------- MODE screen ---------- */
function modeScreen() {
  const opt = (opts, get, set, extra = {}) => Object.assign({ type: 'opt', opts, get, set }, extra);
  return new Form([
    opt(['NORMAL', 'SCI', 'ENG'], () => ['NORMAL', 'SCI', 'ENG'].indexOf(S.mode.notation), i => S.mode.notation = ['NORMAL', 'SCI', 'ENG'][i]),
    opt(['FLOAT', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9'], () => S.mode.float + 1, i => S.mode.float = i - 1, { tight: true }),
    opt(['RADIAN', 'DEGREE'], () => S.mode.angle === 'RADIAN' ? 0 : 1, i => S.mode.angle = i ? 'DEGREE' : 'RADIAN'),
    opt(['FUNC'], () => 0, () => { }),
    opt(['CONNECTED', 'DOT'], () => S.mode.draw === 'DOT' ? 1 : 0, i => { S.mode.draw = i ? 'DOT' : 'CONNECTED'; Graph.dirty = true; }),
    opt(['SEQUENTIAL'], () => 0, () => { }),
    opt(['REAL'], () => 0, () => { }),
    opt(['FULL'], () => 0, () => { }),
  ]);
}
