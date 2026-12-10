'use strict';
/* ===== Menu definitions, solver, memory/link utilities ===== */

const tk = (l, t) => ({ l, t });
const MENUS = {
  MATH: [
    ['MATH', ['▶Frac', '▶Dec', '³', '³√(', 'ˣ√', 'fMin(', 'fMax(', 'nDeriv(', 'fnInt(', { l: 'Solver...', fn: () => App.show(Solver.open()) }]],
    ['NUM', ['abs(', 'round(', 'iPart(', 'fPart(', 'int(', 'min(', 'max(', 'lcm(', 'gcd(']],
    ['CPX', ['conj(', 'real(', 'imag(', 'angle(', 'abs(']],
    ['PRB', ['rand', tk('nPr', ' nPr '), tk('nCr', ' nCr '), '!', 'randInt(', 'randNorm(', 'randBin(']],
  ],
  TEST: [
    ['TEST', ['=', '≠', '>', '≥', '<', '≤']],
    ['LOGIC', [tk('and', ' and '), tk('or', ' or '), tk('xor', ' xor '), 'not(']],
  ],
  ANGLE: [['ANGLE', ['°', 'ʳ', '▶DMS', 'R▶Pr(', 'R▶Pθ(', 'P▶Rx(', 'P▶Ry(']]],
  LIST: [
    ['NAMES', LISTS],
    ['OPS', ['SortA(', 'SortD(', 'dim(', 'Fill(', 'seq(', 'cumSum(', 'ΔList(', 'augment(']],
    ['MATH', ['min(', 'max(', 'mean(', 'median(', 'sum(', 'prod(', 'stdDev(', 'variance(']],
  ],
  DISTR: [['DISTR', ['normalpdf(', 'normalcdf(', 'invNorm(', 'binompdf(', 'binomcdf(', 'poissonpdf(', 'poissoncdf(', 'geometpdf(', 'geometcdf(']]],
  DRAW: [['DRAW', ['ClrDraw', 'Line(', 'Horizontal ', 'Vertical ', 'Tangent(', 'DrawF ', 'Shade(', 'DrawInv ', 'Circle(', 'Text(']]],
  VARS: [
    ['VARS', [{ l: 'Window...', sub: 'VWIN' }, { l: 'Statistics...', sub: 'VSTAT' }, { l: 'Table...', sub: 'VTBL' }]],
    ['Y-VARS', [{ l: 'Function...', sub: 'YFUNC' }, { l: 'On/Off...', sub: 'FNONOFF' }]],
  ],
  VWIN: [['X/Y', ['Xmin', 'Xmax', 'Xscl', 'Ymin', 'Ymax', 'Yscl', 'Xres', 'ΔX', 'ΔY', 'XFact', 'YFact']]],
  VSTAT: [
    ['XY', ['n', 'x̄', 'Sx', 'σx', 'ȳ', 'Sy', 'σy', 'minX', 'maxX', 'minY', 'maxY']],
    ['Σ', ['Σx', 'Σx²', 'Σy', 'Σy²', 'Σxy']],
    ['EQ', ['RegEQ', 'a', 'b', 'c', 'd', 'r', 'r²', 'R²']],
    ['PTS', ['Q₁', 'Med', 'Q₃']],
  ],
  VTBL: [['TABLE', ['TblStart', 'ΔTbl']]],
  YFUNC: [['FUNCTION', YN]],
  FNONOFF: [['ON/OFF', ['FnOn ', 'FnOff ']]],
  STAT: [
    ['EDIT', [{ l: 'Edit...', fn: () => App.show(ListEdit.open()) }, 'SortA(', 'SortD(', 'ClrList ', 'SetUpEditor']],
    ['CALC', ['1-Var Stats ', '2-Var Stats ', 'Med-Med ', 'LinReg(ax+b) ', 'QuadReg ', 'CubicReg ', 'QuartReg ', 'LinReg(a+bx) ', 'LnReg ', 'ExpReg ', 'PwrReg ']],
  ],
  MATRIX: () => [
    ['NAMES', MATS.map(n => ({ l: n + (S.mats[n] ? ' ' + S.mats[n].rows + '×' + S.mats[n].cols : ''), t: n }))],
    ['MATH', ['det(', 'ᵀ', 'dim(', 'identity(', 'randM(', 'augment(', 'rref(', 'ref(']],
    ['EDIT', MATS.map(n => ({ l: n + (S.mats[n] ? ' ' + S.mats[n].rows + '×' + S.mats[n].cols : ''), fn: () => App.show(MatEdit.open(n)) }))],
  ],
  PRGM: parent => {
    if (parent && parent.isPrgmEditor) return [
      ['CTL', ['If ', 'Then', 'Else', 'For(', 'While ', 'Repeat ', 'End', 'Pause ', 'Lbl ', 'Goto ', 'Return', 'Stop', 'DelVar ']
        .concat(Object.keys(S.progs).sort().map(n => ({ l: 'prgm' + n, t: 'prgm' + n })))],
      ['I/O', ['Input ', 'Prompt ', 'Disp ', 'DispGraph', 'DispTable', 'Output(', 'getKey', 'ClrHome']],
    ];
    const names = Object.keys(S.progs).sort();
    return [
      ['EXEC', names.map(n => ({ l: n, fn: () => { App.show(Home); Home.ins('prgm' + n); } }))],
      ['EDIT', names.map(n => ({ l: n, fn: () => App.show(PrgmEdit.open(n)) }))],
      ['NEW', [{ l: 'Create New', fn: () => App.show(new NamePrompt()) },
        { l: 'Delete...', sub: 'PRGMDEL' }]],
    ];
  },
  PRGMDEL: () => [['DELETE', Object.keys(S.progs).sort().map(n => ({ l: n, fn: () => { delete S.progs[n]; saveState(); App.show(Home); } }))]],
  APPS: [['APPLICATIONS', [
    { l: 'Solver...', fn: () => App.show(Solver.open()) },
    { l: 'Clock', fn: () => App.show(new OutputScr(clockLines())) },
    { l: 'About', fn: () => App.show(new OutputScr(aboutLines())) },
  ]]],
  MEM: [['MEMORY', [
    { l: 'About', fn: () => App.show(new OutputScr(aboutLines())) },
    { l: 'Clear Entries', fn: () => { S.entries = []; App.show(Home); Home.printRight('Done'); } },
    { l: 'ClrAllLists', t: 'ClrAllLists' },
    { l: 'Reset...', sub: 'RESET' },
  ]]],
  RESET: [['RAM', [{ l: 'All RAM...', sub: 'RESETC' }]]],
  RESETC: [['RESET RAM', [
    { l: 'No', fn: () => App.show(Home) },
    { l: 'Reset', fn: () => { S = defaultState(); LCD.setContrast(0); Graph.dirty = true; saveState(); Home.clearScreen(); Home.line.clear(); App.show(Home); Home.printLeft('RAM cleared'); } },
  ]]],
  LINK: [
    ['SEND', [{ l: 'Copy to clipbd', fn: () => linkSend() }]],
    ['RECEIVE', [{ l: 'Paste from clp', fn: () => linkReceive() }]],
  ],
  CATALOG: () => {
    const extra = ['Ans', 'π', 'e', 'rand', 'getKey', ' and ', ' or ', ' xor ', ' nPr ', ' nCr ', '▶Frac', '▶Dec', '▶DMS', 'If ', 'Then', 'Else', 'For(', 'While ', 'Repeat ', 'End', 'Pause ', 'Lbl ', 'Goto ', 'Return', 'Stop', 'Input ', 'Prompt '];
    const all = [...new Set([...Object.keys(FN), ...Object.keys(CMDS), ...extra])];
    const key = s => s.trim().replace(/^[^A-Za-z]+/, '').toUpperCase() || '~' + s;
    all.sort((a, b) => key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0);
    return [['CATALOG', all.map(t => ({ l: t.trim(), t }))]];
  },
};

function aboutLines() {
  return ['GX-84 Plus', 'Web Edition 1.0', '', 'Graphing calc', 'emulation in', 'HTML5 canvas', '', '2ND QUIT=home'];
}
function clockLines() {
  const d = new Date(), p = n => String(n).padStart(2, '0');
  return ['CLOCK', '', d.getFullYear() + '/' + p(d.getMonth() + 1) + '/' + p(d.getDate()), p(d.getHours()) + ':' + p(d.getMinutes()) + ':' + p(d.getSeconds())];
}
function linkSend() {
  saveState();
  const data = localStorage.getItem(STORE_KEY) || '';
  App.show(Home);
  navigator.clipboard && navigator.clipboard.writeText(data).then(() => { Home.printLeft('Sent to clipbd'); App.render(); }, () => { Home.printLeft('Copy failed'); App.render(); });
}
function linkReceive() {
  App.show(Home);
  if (!navigator.clipboard) { Home.printLeft('No clipboard'); return; }
  navigator.clipboard.readText().then(txt => {
    try {
      JSON.parse(txt);
      localStorage.setItem(STORE_KEY, txt);
      S = defaultState(); loadState(); Graph.dirty = true;
      Home.printLeft('Received');
    } catch (e) { Home.printLeft('Bad data'); }
    App.render();
  }, () => { Home.printLeft('Paste failed'); App.render(); });
}

/* ---------------- equation solver ---------------- */
const Solver = {
  eq: new Line(), stage: 0, vars: [], sel: 0, ed: null, lo: -1e99, hi: 1e99, lr: null, solved: null, keepAlpha: false,
  open() {
    this.ed = null; this.lr = null; this.solved = null;
    if (S.solverEq) this.eq.set(S.solverEq);
    this.stage = this.eq.empty ? 0 : 1;
    if (this.stage) this.scan();
    return this;
  },
  scan() {
    const seen = [];
    for (const t of this.eq.t) if (VARNAMES.has(t) && !seen.includes(t)) seen.push(t);
    this.vars = seen; this.sel = 0;
  },
  rows() { return [...this.vars.map(v => ({ v })), { bound: true }]; },
  render() {
    if (this.stage === 0) {
      LCD.text(0, 0, 'EQUATION SOLVER');
      drawWrapped(1, 'eqn:0=', this.eq, true);
      return;
    }
    let s = chars('0=' + this.eq.t.join(''));
    if (s.length > 16) s = s.slice(0, 15).concat('…');
    LCD.text(0, 0, s.join(''));
    const rows = this.rows();
    const top = Math.max(0, this.sel - 5);
    for (let k = 0; k < 6 && top + k < rows.length; k++) {
      const i = top + k, row = rows[i], r = k + 1, active = i === this.sel;
      if (row.bound) {
        LCD.text(r, 0, 'bound={' + fmtFit(this.lo, 6) + ',' + fmtFit(this.hi, 6) + '}');
        continue;
      }
      const label = (this.solved === row.v ? '▪' : '') + row.v + '=';
      if (active && this.ed) drawWrapped(r, label, this.ed, true);
      else {
        const val = fmtNum(getVar(row.v), 10, true);
        LCD.text(r, 0, label + val);
        if (active) LCD.cursor(r, clen(label), chars(val)[0]);
      }
    }
    if (this.lr !== null) LCD.text(7, 0, '▪left-rt=' + fmtFit(this.lr, 7));
  },
  commit() {
    if (!this.ed) return;
    const row = this.rows()[this.sel];
    if (!this.ed.empty && row.v) S.vars[row.v] = evalNum(this.ed.t);
    this.ed = null;
  },
  key(a) {
    if (this.stage === 0) {
      if (a === '#ENTER') { if (!this.eq.empty) { S.solverEq = this.eq.t.slice(); this.scan(); this.stage = 1; } return true; }
      if (a === '#CLEAR') { this.eq.clear(); return true; }
      if (a === '#UP' || a === '#DOWN') return true;
      return this.eq.edit(a);
    }
    const rows = this.rows(), row = rows[this.sel];
    try {
      if (a === '#UP') { this.commit(); if (this.sel === 0) this.stage = 0; else this.sel--; return true; }
      if (a === '#DOWN' || a === '#ENTER') { this.commit(); this.sel = Math.min(rows.length - 1, this.sel + 1); return true; }
      if (a === '#SOLVE') {
        this.commit();
        if (!row.v) return true;
        const v = row.v, eq = this.eq.t;
        const f = x => { S.vars[v] = x; return evalNum(eq); };
        const guess = getVar(v);
        const x = M.solve(f, guess, this.lo, this.hi);
        S.vars[v] = x;
        this.lr = f(x); S.vars[v] = x;
        this.solved = v;
        return true;
      }
    } catch (e) { App.error(e, null, () => App.show(this)); return true; }
    if (!row.v) return a.startsWith('#') ? false : true;
    if (a === '#CLEAR') { this.ed = new Line(); return true; }
    if (this.ed) return this.ed.edit(a) || false;
    if (!a.startsWith('#')) { this.ed = new Line(); this.ed.ins(a); return true; }
    return false;
  },
  ins(t) { this.key(t); },
};
