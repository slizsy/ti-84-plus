'use strict';
/* ===== Statistics: list editor, 1/2-var stats, regressions, stat plots, matrix editor ===== */

/* ---------- list editor (STAT > Edit...) ---------- */
const ListEdit = {
  col: 0, row: 0, top: 0, cOff: 0, ed: null, onHead: false,
  open() { this.ed = null; this.onHead = false; return this; },
  list() { return S.lists[LISTS[this.col]]; },
  render() {
    const W = 32;
    for (let k = 0; k < 3; k++) {
      const n = LISTS[this.cOff + k], head = n.replace('₁', '1').replace('₂', '2').replace('₃', '3').replace('₄', '4').replace('₅', '5').replace('₆', '6');
      const inv = this.onHead && this.col === this.cOff + k;
      if (inv) LCD.fill(k * W + 1, 0, W - 2, 7);
      LCD.textPx(k * W + (W - head.length * 5) / 2, 0, head, inv);
      const l = S.lists[n];
      for (let r = 0; r < 6; r++) {
        const i = this.top + r;
        const s = i < l.length ? fmtFit(l[i], 6) : (i === l.length && this.col === this.cOff + k ? '' : (i === l.length ? '------' : ''));
        const sel = !this.onHead && this.col === this.cOff + k && this.row === i;
        if (sel) LCD.fill(k * W + 1, (r + 1) * 8, W - 2, 8);
        if (s === '------') { for (let x = 4; x < 28; x += 2) LCD.pix(k * W + x, (r + 1) * 8 + 4); }
        else LCD.textPx(k * W + W - 1 - clen(s) * 5, r + 1, s, sel);
      }
    }
    for (let k = 1; k < 3; k++) for (let y = 0; y < 56; y++) LCD.pix(k * W - 1, y);
    for (let x = 0; x < 96; x++) LCD.pix(x, 7);
    const name = LISTS[this.col], l = this.list();
    if (this.onHead) {
      if (this.ed) drawWrapped(7, name + '=', this.ed, true);
      else LCD.text(7, 0, chars(name + '={' + l.map(v => fmtNum(v)).join(',') + '}').slice(0, 16).join(''));
    } else {
      const pre = name + '(' + (this.row + 1) + ')=';
      if (this.ed) drawWrapped(7, pre, this.ed, true);
      else LCD.text(7, 0, chars(pre + (this.row < l.length ? fmtNum(l[this.row]) : '')).slice(0, 16).join(''));
    }
  },
  fix() {
    const l = this.list();
    if (this.row > l.length) this.row = l.length;
    if (this.row < this.top) this.top = this.row;
    if (this.row >= this.top + 6) this.top = this.row - 5;
    if (this.col < this.cOff) this.cOff = this.col;
    if (this.col > this.cOff + 2) this.cOff = this.col - 2;
  },
  commit() {
    if (!this.ed) return;
    const l = this.list();
    if (this.onHead) {
      if (this.ed.empty) S.lists[LISTS[this.col]] = [];
      else { const v = evalTokens(this.ed.t); if (!isList(v)) err('DATA TYPE'); S.lists[LISTS[this.col]] = v.slice(); }
    } else if (!this.ed.empty) {
      const v = evalNum(this.ed.t);
      if (this.row >= l.length) l.push(v); else l[this.row] = v;
    }
    this.ed = null; Graph.dirty = true;
  },
  key(a) {
    try {
      if (a === '#ENTER') { const wasNew = !this.onHead && this.ed && this.row >= this.list().length; const wasHead = this.onHead && !!this.ed; this.commit(); if (wasHead) { this.onHead = false; this.row = 0; } else if (!this.onHead && (wasNew || this.row < this.list().length)) this.row++; this.fix(); return true; }
      if (a === '#UP' || a === '#DOWN') {
        this.commit();
        if (a === '#UP') { if (this.onHead) return true; if (this.row === 0) this.onHead = true; else this.row--; }
        else { if (this.onHead) this.onHead = false; else if (this.row < this.list().length) this.row++; }
        this.fix(); return true;
      }
      if ((a === '#LEFT' || a === '#RIGHT') && !this.ed) {
        this.col = Math.max(0, Math.min(5, this.col + (a === '#LEFT' ? -1 : 1)));
        this.fix(); return true;
      }
    } catch (e) { this.ed = null; App.error(e, null, () => App.show(this)); return true; }
    if (a === '#CLEAR') { this.ed = new Line(); return true; }
    if (a === '#DEL' && !this.ed) {
      const l = this.list();
      if (!this.onHead && this.row < l.length) { l.splice(this.row, 1); Graph.dirty = true; this.fix(); }
      return true;
    }
    if (this.ed) return this.ed.edit(a) || !a.startsWith('#') || false;
    if (!a.startsWith('#')) { this.ed = new Line(); this.ed.ins(a); return true; }
    return false;
  },
  ins(t) { if (this.rcl) { this.rcl = false; if (!this.ed) this.ed = new Line(); this.ed.recall(t); return; } this.key(t); },
};

/* ---------- argument helpers ---------- */
function listArg(node, dflt) {
  if (!node) return S.lists[dflt] || [];
  const v = ev(node);
  if (!isList(v)) err('DATA TYPE');
  return v;
}
function needLists(xs, ys) {
  if (!xs.length) err('INVALID DIM');
  if (ys && ys.length !== xs.length) err('DIM MISMATCH');
}

/* ---------- 1-Var / 2-Var stats ---------- */
cmd('1-Var Stats ', args => {
  const xs = listArg(args[0], 'L₁');
  let f = args[1] ? listArg(args[1]) : null;
  needLists(xs, f);
  const data = f ? xs.flatMap((x, i) => { if (f[i] < 0 || !Number.isInteger(f[i])) err('DOMAIN'); return Array(f[i]).fill(x); }) : xs;
  if (!data.length) err('INVALID DIM');
  const n = data.length, sx = M.sum(data), sx2 = data.reduce((a, x) => a + x * x, 0), mean = sx / n;
  const pop = Math.sqrt(Math.max(0, sx2 / n - mean * mean)), samp = n > 1 ? Math.sqrt(data.reduce((a, x) => a + (x - mean) ** 2, 0) / (n - 1)) : NaN;
  const [q1, med, q3] = M.quartiles(data);
  Object.assign(S.stats, { 'x̄': mean, 'Σx': sx, 'Σx²': sx2, Sx: samp, 'σx': pop, n, minX: Math.min(...data), maxX: Math.max(...data), 'Q₁': q1, Med: med, 'Q₃': q3 });
  const fv = v => Number.isNaN(v) ? '' : fmtNum(v);
  return ['1-Var Stats', ' x̄=' + fv(mean), ' Σx=' + fv(sx), ' Σx²=' + fv(sx2), ' Sx=' + fv(samp), ' σx=' + fv(pop), ' n=' + n,
    ' minX=' + fv(S.stats.minX), ' Q₁=' + fv(q1), ' Med=' + fv(med), ' Q₃=' + fv(q3), ' maxX=' + fv(S.stats.maxX)];
});
cmd('2-Var Stats ', args => {
  const xs = listArg(args[0], 'L₁'), ys = listArg(args[1], 'L₂');
  needLists(xs, ys);
  const n = xs.length, s = a => a.reduce((p, q) => p + q, 0);
  const mx = s(xs) / n, my = s(ys) / n;
  const sd = (a, m, k) => Math.sqrt(a.reduce((p, x) => p + (x - m) ** 2, 0) / k);
  const st = {
    'x̄': mx, 'Σx': s(xs), 'Σx²': s(xs.map(x => x * x)), Sx: n > 1 ? sd(xs, mx, n - 1) : NaN, 'σx': sd(xs, mx, n),
    'ȳ': my, 'Σy': s(ys), 'Σy²': s(ys.map(y => y * y)), Sy: n > 1 ? sd(ys, my, n - 1) : NaN, 'σy': sd(ys, my, n),
    'Σxy': s(xs.map((x, i) => x * ys[i])), n, minX: Math.min(...xs), maxX: Math.max(...xs), minY: Math.min(...ys), maxY: Math.max(...ys),
  };
  Object.assign(S.stats, st);
  const fv = v => Number.isNaN(v) ? '' : fmtNum(v);
  return ['2-Var Stats', ...['x̄', 'Σx', 'Σx²', 'Sx', 'σx', 'ȳ', 'Σy', 'Σy²', 'Sy', 'σy', 'Σxy', 'n', 'minX', 'maxX', 'minY', 'maxY'].map(k => ' ' + k + '=' + fv(st[k]))];
});

/* ---------- regressions ---------- */
function regArgs(args) {
  let yvar = null;
  const a = args.slice();
  if (a.length && a[a.length - 1].t === 'ycall' && !a[a.length - 1].x) yvar = a.pop().n;
  const xs = listArg(a[0], 'L₁'), ys = listArg(a[1], 'L₂');
  needLists(xs, ys);
  return { xs, ys, yvar };
}
const numTok = v => chars(fmtNum(v, 10, true));
function finishReg(name, form, coef, xs, ys, f, eqToks, yvar, showR) {
  S.stats.a = coef.a; S.stats.b = coef.b;
  if (coef.c !== undefined) S.stats.c = coef.c; else delete S.stats.c;
  if (coef.d !== undefined) S.stats.d = coef.d; else delete S.stats.d;
  const r2 = M.r2(xs, ys, f);
  const lines = [name, form];
  for (const k of ['a', 'b', 'c', 'd', 'e']) if (coef[k] !== undefined) lines.push(k + '=' + fmtNum(coef[k]));
  if (showR) {
    S.stats.r = showR; S.stats['r²'] = showR * showR;
    lines.push('r²=' + fmtNum(showR * showR), 'r=' + fmtNum(showR));
  } else { S.stats['R²'] = r2; lines.push('R²=' + fmtNum(r2)); }
  S.stats.RegEQ = eqToks;
  if (yvar) { S.Y[YN.indexOf(yvar)].t = eqToks.slice(); S.Y[YN.indexOf(yvar)].on = true; Graph.dirty = true; }
  return lines;
}
const plusTerm = (v, rest) => [v < 0 ? '-' : '+', ...numTok(Math.abs(v)), ...rest];
function polyReg(deg, name) {
  return args => {
    const { xs, ys, yvar } = regArgs(args);
    const c = M.polyfit(xs, ys, deg);
    const keys = ['a', 'b', 'c', 'd', 'e'], coef = {};
    c.forEach((v, i) => coef[keys[i]] = v);
    const f = x => c.reduce((s, v) => s * x + v, 0);
    const eq = [];
    c.forEach((v, i) => {
      const p = deg - i;
      const tail = p === 0 ? [] : p === 1 ? ['X'] : p === 2 ? ['X', '²'] : ['X', '^', String(p)];
      if (i === 0) eq.push(...numTok(v), ...tail); else eq.push(...plusTerm(v, tail));
    });
    const forms = { 2: 'y=ax²+bx+c', 3: 'y=ax³+bx²+cx+d', 4: 'y=ax⁴+bx³+…+e' };
    return finishReg(name, forms[deg], coef, xs, ys, f, eq, yvar, null);
  };
}
cmd('LinReg(ax+b) ', args => {
  const { xs, ys, yvar } = regArgs(args);
  const [a, b] = M.polyfit(xs, ys, 1);
  return finishReg('LinReg', 'y=ax+b', { a, b }, xs, ys, x => a * x + b, [...numTok(a), 'X', ...plusTerm(b, [])], yvar, M.corr(xs, ys));
});
cmd('LinReg(a+bx) ', args => {
  const { xs, ys, yvar } = regArgs(args);
  const [b, a] = M.polyfit(xs, ys, 1);
  return finishReg('LinReg', 'y=a+bx', { a, b }, xs, ys, x => a + b * x, [...numTok(a), ...plusTerm(b, ['X'])], yvar, M.corr(xs, ys));
});
cmd('Med-Med ', args => {
  const { xs, ys, yvar } = regArgs(args);
  const pts = xs.map((x, i) => [x, ys[i]]).sort((p, q) => p[0] - q[0]), n = pts.length;
  if (n < 3) err('DIM MISMATCH');
  const k = Math.floor(n / 3), sz = n % 3 === 2 ? [k + 1, k, k + 1] : n % 3 === 1 ? [k, k + 1, k] : [k, k, k];
  const g = [pts.slice(0, sz[0]), pts.slice(sz[0], sz[0] + sz[1]), pts.slice(sz[0] + sz[1])];
  const med = (arr, i) => M.median(arr.map(p => p[i]));
  const [x1, y1, x2, y2, x3, y3] = [med(g[0], 0), med(g[0], 1), med(g[1], 0), med(g[1], 1), med(g[2], 0), med(g[2], 1)];
  const a = (y3 - y1) / (x3 - x1), b0 = y1 - a * x1, b = (2 * b0 + (y2 - a * x2)) / 3 + 0 * 0;
  const bb = ((y1 - a * x1) + (y2 - a * x2) + (y3 - a * x3)) / 3;
  return finishReg('Med-Med', 'y=ax+b', { a, b: bb }, xs, ys, x => a * x + bb, [...numTok(a), 'X', ...plusTerm(bb, [])], yvar, null);
});
cmd('QuadReg ', polyReg(2, 'QuadReg'));
cmd('CubicReg ', polyReg(3, 'CubicReg'));
cmd('QuartReg ', polyReg(4, 'QuartReg'));
cmd('LnReg ', args => {
  const { xs, ys, yvar } = regArgs(args);
  if (xs.some(x => x <= 0)) err('DOMAIN');
  const lx = xs.map(Math.log), [b, a] = M.polyfit(lx, ys, 1);
  return finishReg('LnReg', 'y=a+blnx', { a, b }, xs, ys, x => a + b * Math.log(x), [...numTok(a), ...plusTerm(b, ['ln(', 'X', ')'])], yvar, M.corr(lx, ys));
});
cmd('ExpReg ', args => {
  const { xs, ys, yvar } = regArgs(args);
  if (ys.some(y => y <= 0)) err('DOMAIN');
  const ly = ys.map(Math.log), [k, c] = M.polyfit(xs, ly, 1), a = Math.exp(c), b = Math.exp(k);
  return finishReg('ExpReg', 'y=a*b^x', { a, b }, xs, ys, x => a * b ** x, [...numTok(a), '*', ...numTok(b), '^', 'X'], yvar, M.corr(xs, ly));
});
cmd('PwrReg ', args => {
  const { xs, ys, yvar } = regArgs(args);
  if (xs.some(x => x <= 0) || ys.some(y => y <= 0)) err('DOMAIN');
  const lx = xs.map(Math.log), ly = ys.map(Math.log), [b, c] = M.polyfit(lx, ly, 1), a = Math.exp(c);
  return finishReg('PwrReg', 'y=a*x^b', { a, b }, xs, ys, x => a * x ** b, [...numTok(a), '*', 'X', '^', ...(b < 0 ? ['⁻', ...numTok(-b)] : numTok(b))], yvar, M.corr(lx, ly));
});

/* ---------- list commands ---------- */
function sortCmd(dir) {
  return args => {
    if (!args.length || args.some(a => a.t !== 'lvar')) err('SYNTAX');
    const key = S.lists[args[0].n];
    const idx = key.map((v, i) => i).sort((i, j) => dir * (key[i] - key[j]));
    for (const a of args) {
      const l = S.lists[a.n];
      if (l.length !== key.length) err('DIM MISMATCH');
      S.lists[a.n] = idx.map(i => l[i]);
    }
    Graph.dirty = true;
    return 'Done';
  };
}
cmd('SortA(', sortCmd(1));
cmd('SortD(', sortCmd(-1));
cmd('ClrList ', args => { for (const a of args) { if (a.t !== 'lvar') err('SYNTAX'); S.lists[a.n] = []; } Graph.dirty = true; return 'Done'; });
cmd('SetUpEditor', () => 'Done');

/* ---------- stat plots ---------- */
const PLOT_TYPES = ['Scat', 'xyLn', 'Hist'], MARKS = ['□', '+', '·'];
MENUS.STATPLOT = () => [['STAT PLOTS', [
  ...S.plots.map((p, k) => ({
    l: () => 'Plot' + (k + 1) + '…' + (p.on ? 'On ' : 'Off') + PLOT_TYPES[p.type][0] + p.x + p.y,
    fn: () => App.show(plotScreen(k)),
  })),
  'PlotsOff ', 'PlotsOn ',
]]];
function plotScreen(k) {
  const p = S.plots[k];
  const dirty = () => Graph.dirty = true;
  return new Form([
    { type: 'title', text: 'Plot' + (k + 1), inv: true },
    { type: 'opt', opts: ['On', 'Off'], get: () => p.on ? 0 : 1, set: i => { p.on = i === 0; dirty(); } },
    { type: 'opt', label: 'Type:', opts: PLOT_TYPES, get: () => p.type, set: i => { p.type = i; dirty(); } },
    { type: 'opt', label: 'X:', opts: LISTS, get: () => LISTS.indexOf(p.x), set: i => { p.x = LISTS[i]; dirty(); }, tight: false },
    { type: 'opt', label: 'Y:', opts: LISTS, get: () => LISTS.indexOf(p.y), set: i => { p.y = LISTS[i]; dirty(); } },
    { type: 'opt', label: 'Mark:', opts: MARKS, get: () => p.mark, set: i => { p.mark = i; dirty(); } },
  ]);
}
function drawPlots(set, line, X, Y) {
  const w = S.win;
  S.plots.forEach(p => {
    if (!p.on) return;
    const xs = S.lists[p.x] || [], ys = S.lists[p.y] || [];
    if (p.type === 2) {
      if (!xs.length || !(w.Xscl > 0)) return;
      const bins = {};
      xs.forEach(v => { const b = Math.floor((v - w.Xmin) / w.Xscl + 1e-9); bins[b] = (bins[b] || 0) + 1; });
      for (const b in bins) {
        const x0 = X(w.Xmin + b * w.Xscl), x1 = X(w.Xmin + (+b + 1) * w.Xscl), y0 = Y(0), y1 = Y(bins[b]);
        line(x0, y0, x0, y1); line(x0, y1, x1, y1); line(x1, y1, x1, y0);
      }
      return;
    }
    const n = Math.min(xs.length, ys.length);
    let prev = null;
    for (let i = 0; i < n; i++) {
      const px = Math.round(X(xs[i])), py = Math.round(Y(ys[i]));
      if (p.type === 1 && prev) line(prev[0], prev[1], px, py);
      prev = [px, py];
      if (p.mark === 0) { for (const [a, b] of [[-1, -1], [0, -1], [1, -1], [-1, 0], [1, 0], [-1, 1], [0, 1], [1, 1]]) set(px + a, py + b); }
      else if (p.mark === 1) { for (const [a, b] of [[0, 0], [-1, 0], [1, 0], [0, -1], [0, 1]]) set(px + a, py + b); }
      else set(px, py);
    }
  });
}

/* ---------- matrix editor ---------- */
const MatEdit = {
  name: '[A]', stage: 0, dimSel: 0, r: 0, c: 0, top: 0, left: 0, ed: null,
  open(n) {
    this.name = n; this.ed = null; this.r = this.c = this.top = this.left = 0;
    if (!S.mats[n]) S.mats[n] = new Mat([[0]]);
    this.stage = 0; this.dimSel = 0;
    return this;
  },
  m() { return S.mats[this.name]; },
  render() {
    const m = this.m();
    const head = 'MATRIX' + this.name;
    LCD.text(0, 0, head);
    const rs = String(m.rows), cs = String(m.cols), c0 = 11;
    if (this.stage === 0 && this.ed) {
      const pos = this.dimSel === 0 ? c0 : c0 + 3;
      const s = this.ed.t.join('');
      LCD.text(0, pos, s); LCD.cursor(0, pos + clen(s), ' ');
      LCD.text(0, this.dimSel === 0 ? c0 + 3 : c0, this.dimSel === 0 ? cs : rs);
      LCD.cell(0, c0 + 2, '×');
    } else {
      LCD.text(0, c0, rs); LCD.cell(0, c0 + 2, '×'); LCD.text(0, c0 + 3, cs);
      if (this.stage === 0) LCD.cursor(0, this.dimSel === 0 ? c0 : c0 + 3, this.dimSel === 0 ? rs[0] : cs[0]);
    }
    for (let k = 0; k < 6; k++) {
      const i = this.top + k; if (i >= m.rows) break;
      LCD.cell(k + 1, 0, '[');
      for (let j = 0; j < 3; j++) {
        const jj = this.left + j; if (jj >= m.cols) break;
        const s = fmtFit(m.r[i][jj], 4);
        const sel = this.stage === 1 && i === this.r && jj === this.c;
        LCD.text(k + 1, 1 + j * 5 + (4 - clen(s)), s, sel);
      }
      if (this.left + 3 >= m.cols) LCD.cell(k + 1, Math.min(15, 1 + Math.min(3, m.cols - this.left) * 5 - 1), ']');
    }
    if (this.stage === 1) {
      const pre = (this.r + 1) + ',' + (this.c + 1) + '=';
      if (this.ed) drawWrapped(7, pre, this.ed, true);
      else LCD.text(7, 0, chars(pre + fmtNum(m.r[this.r][this.c])).slice(0, 16).join(''));
    }
  },
  resize(R, C) {
    if (!Number.isInteger(R) || !Number.isInteger(C) || R < 1 || C < 1 || R > 99 || C > 99) err('INVALID DIM');
    const m = this.m();
    S.mats[this.name] = new Mat(Array.from({ length: R }, (_, i) => Array.from({ length: C }, (_, j) => (m.r[i] && m.r[i][j] !== undefined) ? m.r[i][j] : 0)));
  },
  commit() {
    if (!this.ed) return;
    if (!this.ed.empty) {
      const v = evalNum(this.ed.t), m = this.m();
      if (this.stage === 0) this.resize(this.dimSel === 0 ? v : m.rows, this.dimSel === 1 ? v : m.cols);
      else m.r[this.r][this.c] = v;
    }
    this.ed = null;
  },
  fix() {
    const m = this.m();
    this.r = Math.max(0, Math.min(m.rows - 1, this.r)); this.c = Math.max(0, Math.min(m.cols - 1, this.c));
    if (this.r < this.top) this.top = this.r; if (this.r >= this.top + 6) this.top = this.r - 5;
    if (this.c < this.left) this.left = this.c; if (this.c >= this.left + 3) this.left = this.c - 2;
  },
  key(a) {
    try {
      if (['#UP', '#DOWN', '#LEFT', '#RIGHT', '#ENTER'].includes(a)) {
        const had = !!this.ed;
        this.commit();
        if (this.stage === 0) {
          if (a === '#ENTER' || a === '#RIGHT') { if (this.dimSel === 0) this.dimSel = 1; else { this.stage = 1; this.r = this.c = 0; } }
          else if (a === '#LEFT') this.dimSel = 0;
          else if (a === '#DOWN') this.stage = 1;
          return true;
        }
        const m = this.m();
        if (a === '#ENTER') { if (this.c < m.cols - 1) this.c++; else if (this.r < m.rows - 1) { this.r++; this.c = 0; } }
        else if (a === '#UP') { if (this.r === 0) { this.stage = 0; this.dimSel = 0; } else this.r--; }
        else if (a === '#DOWN') this.r++;
        else if (a === '#LEFT') this.c--;
        else if (a === '#RIGHT') this.c++;
        this.fix();
        return true;
      }
    } catch (e) { this.ed = null; App.error(e, null, () => App.show(this)); return true; }
    if (a === '#CLEAR') { this.ed = new Line(); return true; }
    if (this.ed) return this.ed.edit(a) || !a.startsWith('#') || false;
    if (!a.startsWith('#')) { this.ed = new Line(); this.ed.ins(a); return true; }
    return a === '#DEL';
  },
  ins(t) { this.key(t); },
};
