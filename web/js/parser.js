'use strict';
/* ===== Token parser -> AST -> evaluator ===== */

const VARNAMES = new Set([...LETTERS, 'u', 'v', 'w']);
const WINVARS = ['Xmin', 'Xmax', 'Xscl', 'Ymin', 'Ymax', 'Yscl', 'Xres'];
const STATVARS = ['n', 'x̄', 'Sx', 'σx', 'ȳ', 'Sy', 'σy', 'Σx', 'Σx²', 'Σy', 'Σy²', 'Σxy', 'minX', 'maxX', 'minY', 'maxY', 'Q₁', 'Med', 'Q₃', 'a', 'b', 'c', 'd', 'r', 'r²', 'R²', 'RegEQ'];
const SPECIAL = new Set([...WINVARS, 'ΔX', 'ΔY', 'XFact', 'YFact', 'TblStart', 'ΔTbl', ...STATVARS]);
const REL = new Set(['=', '≠', '>', '≥', '<', '≤']);
const POSTFIX = new Set(['²', '³', '⁻¹', '!', '°', 'ʳ', 'ᵀ', '%']);
const isDigitTok = t => t !== undefined && (t === '.' || (t.length === 1 && t >= '0' && t <= '9'));

const LOCAL = [];
let yDepth = 0;

function getVar(n) {
  for (let i = LOCAL.length - 1; i >= 0; i--) if (n in LOCAL[i]) return LOCAL[i][n];
  return S.vars[n] ?? 0;
}
function getSpecial(n) {
  const w = S.win;
  if (n in w) return w[n];
  switch (n) {
    case 'ΔX': return (w.Xmax - w.Xmin) / 94;
    case 'ΔY': return (w.Ymax - w.Ymin) / 62;
    case 'XFact': return S.zfact ? S.zfact[0] : 4;
    case 'YFact': return S.zfact ? S.zfact[1] : 4;
    case 'TblStart': return S.tbl.start;
    case 'ΔTbl': return S.tbl.step;
    case 'RegEQ':
      if (!S.stats.RegEQ) err('UNDEFINED');
      return evalTokens(S.stats.RegEQ);
  }
  if (S.stats[n] === undefined) err('UNDEFINED');
  return S.stats[n];
}
function setSpecial(n, v) {
  M.num(v);
  const w = S.win;
  if (n in w) {
    if (n === 'Xres' && (!Number.isInteger(v) || v < 1 || v > 8)) err('DOMAIN');
    w[n] = v;
  } else if (n === 'ΔX') w.Xmax = w.Xmin + 94 * v;
  else if (n === 'ΔY') w.Ymax = w.Ymin + 62 * v;
  else if (n === 'XFact' || n === 'YFact') { S.zfact = S.zfact || [4, 4]; S.zfact[n === 'XFact' ? 0 : 1] = v; }
  else if (n === 'TblStart') S.tbl.start = v;
  else if (n === 'ΔTbl') S.tbl.step = v;
  else err('SYNTAX');
  if (window.Graph) Graph.dirty = true;
}

/* ---------- parser ---------- */
class Parser {
  constructor(t) { this.t = t; this.i = 0; }
  get p() { return this.t[this.i]; }
  eat(x) { if (this.t[this.i] === x) { this.i++; return true; } return false; }
  end() { return this.i >= this.t.length; }
  fail() { err('SYNTAX', Math.min(this.i, this.t.length)); }
  endish() { return this.end() || this.p === '→' || this.p === ':' || this.p === '▶Frac' || this.p === '▶Dec' || this.p === '▶DMS'; }
  close(ch = ')') { if (this.eat(ch)) return; if (this.endish()) return; this.fail(); }

  stmt() {
    const tk = this.p;
    if (tk !== undefined && CMDS[tk]) {
      this.i++;
      const args = [];
      if (tk.endsWith('(')) {
        if (this.p !== ')' && !this.end()) do args.push(this.expr()); while (this.eat(','));
        this.close();
      } else if (tk.endsWith(' ')) {
        if (!this.end()) do args.push(this.expr()); while (this.eat(','));
      }
      if (!this.end()) this.fail();
      return { t: 'cmd', name: tk, args };
    }
    const e = this.expr();
    let conv = null, target = null;
    while (!this.end()) {
      if (this.eat('▶Frac')) conv = 'frac';
      else if (this.eat('▶Dec')) conv = 'dec';
      else if (this.eat('▶DMS')) conv = 'dms';
      else if (this.eat('→')) { if (target) this.fail(); target = this.target(); }
      else this.fail();
    }
    return { t: 'stmt', e, conv, target };
  }
  target() {
    const tk = this.p, at = this.i;
    if (tk === undefined) this.fail();
    this.i++;
    if (VARNAMES.has(tk)) return { k: 'var', n: tk };
    if (SPECIAL.has(tk) && !STATVARS.includes(tk)) return { k: 'svar', n: tk };
    if (LISTS.includes(tk)) {
      if (this.eat('(')) { const idx = this.expr(); this.close(); return { k: 'lidx', n: tk, idx }; }
      return { k: 'lvar', n: tk };
    }
    if (MATS.includes(tk)) {
      if (this.eat('(')) { const r = this.expr(); if (!this.eat(',')) this.fail(); const c = this.expr(); this.close(); return { k: 'midx', n: tk, r, c }; }
      return { k: 'mvar', n: tk };
    }
    if (YN.includes(tk)) return { k: 'yvar', n: tk };
    if (tk === 'dim(') { const l = this.p; this.i++; this.close(); if (!LISTS.includes(l)) this.fail(); return { k: 'dim', n: l }; }
    err('SYNTAX', at);
  }

  expr() { return this.orx(); }
  orx() {
    let a = this.andx();
    for (;;) {
      if (this.eat(' or ')) a = { t: 'logic', op: 'or', a, b: this.andx() };
      else if (this.eat(' xor ')) a = { t: 'logic', op: 'xor', a, b: this.andx() };
      else return a;
    }
  }
  andx() { let a = this.rel(); while (this.eat(' and ')) a = { t: 'logic', op: 'and', a, b: this.rel() }; return a; }
  rel() { let a = this.sum(); while (REL.has(this.p)) { const op = this.t[this.i++]; a = { t: 'bin', op, a, b: this.sum() }; } return a; }
  sum() {
    let a = this.prod();
    for (;;) {
      const op = this.p;
      if (op === '+' || op === '-') { this.i++; a = { t: 'bin', op, a, b: this.prod() }; }
      else return a;
    }
  }
  prod() {
    let a = this.negx();
    for (;;) {
      const op = this.p;
      if (op === '*' || op === '/') { this.i++; a = { t: 'bin', op, a, b: this.negx() }; }
      else if (this.startsPrim(op)) a = { t: 'bin', op: '*', a, b: this.negx() };
      else return a;
    }
  }
  negx() { if (this.eat('⁻')) return { t: 'neg', a: this.negx() }; return this.combo(); }
  combo() {
    let a = this.pow();
    for (;;) {
      const op = this.p;
      if (op === ' nPr ' || op === ' nCr ' || op === 'ˣ√') { this.i++; a = { t: 'bin', op, a, b: this.pow() }; }
      else return a;
    }
  }
  pow() { let a = this.post(); while (this.eat('^')) a = { t: 'bin', op: '^', a, b: this.powArg() }; return a; }
  powArg() { if (this.eat('⁻')) return { t: 'neg', a: this.powArg() }; return this.post(); }
  post() {
    let a = this.prim();
    while (POSTFIX.has(this.p)) a = { t: 'post', op: this.t[this.i++], a };
    return a;
  }
  startsPrim(tk) {
    if (tk === undefined) return false;
    return isDigitTok(tk) || tk === 'ᴇ' || tk === '(' || tk === '{' || tk === '[' || tk === '⁻' || tk === '"' ||
      !!FN[tk] || LISTS.includes(tk) || MATS.includes(tk) || YN.includes(tk) || tk === 'π' || tk === 'e' ||
      tk === 'Ans' || tk === 'rand' || tk === 'getKey' || VARNAMES.has(tk) || SPECIAL.has(tk);
  }
  number() {
    let s = '', dot = false; const start = this.i;
    while (isDigitTok(this.p)) { if (this.p === '.') { if (dot) this.fail(); dot = true; } s += this.p; this.i++; }
    if (s === '.') err('SYNTAX', start);
    if (this.p === 'ᴇ') {
      this.i++;
      let sign = '';
      if (this.eat('⁻')) sign = '-';
      let d = '';
      while (this.p && this.p.length === 1 && this.p >= '0' && this.p <= '9') { d += this.p; this.i++; }
      if (!d) this.fail();
      s = (s || '1') + 'e' + sign + d;
    }
    return { t: 'num', v: M.chk(parseFloat(s)) };
  }
  prim() {
    const tk = this.p, start = this.i;
    if (tk === undefined) this.fail();
    if (isDigitTok(tk) || tk === 'ᴇ') return this.number();
    if (tk === '(') { this.i++; const e = this.expr(); this.close(); return e; }
    if (tk === '{') {
      this.i++; const items = [];
      if (!this.eat('}')) { do items.push(this.expr()); while (this.eat(',')); this.close('}'); }
      return { t: 'list', items };
    }
    if (tk === '[') {
      this.i++; const rows = [];
      while (this.eat('[')) {
        const row = []; do row.push(this.expr()); while (this.eat(','));
        this.close(']'); rows.push(row);
      }
      this.close(']');
      if (!rows.length || rows.some(r => r.length !== rows[0].length)) err('INVALID DIM', start);
      return { t: 'mat', rows };
    }
    if (tk === '"') {
      this.i++; let s = '';
      while (!this.end() && this.p !== '"') s += this.t[this.i++];
      this.eat('"');
      return { t: 'str', v: s };
    }
    if (tk === 'rand') {
      this.i++;
      if (this.eat('(')) { const n = this.expr(); this.close(); return { t: 'call', f: 'rand', args: [n], pos: start }; }
      return { t: 'call', f: 'rand', args: [], pos: start };
    }
    if (FN[tk]) {
      this.i++; const args = [];
      if (this.p !== ')' && !this.endish()) do args.push(this.expr()); while (this.eat(','));
      this.close();
      return { t: 'call', f: tk, args, pos: start };
    }
    if (LISTS.includes(tk)) {
      this.i++;
      if (this.eat('(')) { const idx = this.expr(); this.close(); return { t: 'lidx', n: tk, idx }; }
      return { t: 'lvar', n: tk };
    }
    if (MATS.includes(tk)) {
      this.i++;
      if (this.eat('(')) { const r = this.expr(); if (!this.eat(',')) this.fail(); const c = this.expr(); this.close(); return { t: 'midx', n: tk, r, c }; }
      return { t: 'mvar', n: tk };
    }
    if (YN.includes(tk)) {
      this.i++;
      if (this.eat('(')) { const x = this.expr(); this.close(); return { t: 'ycall', n: tk, x }; }
      return { t: 'ycall', n: tk, x: null };
    }
    if (tk === 'i') err('NONREAL ANS', start);
    if (tk === 'π') { this.i++; return { t: 'num', v: Math.PI }; }
    if (tk === 'e') { this.i++; return { t: 'num', v: Math.E }; }
    if (tk === 'Ans') { this.i++; return { t: 'ans' }; }
    if (tk === 'getKey') { this.i++; return { t: 'getkey' }; }
    if (VARNAMES.has(tk)) { this.i++; return { t: 'var', n: tk }; }
    if (SPECIAL.has(tk)) { this.i++; return { t: 'svar', n: tk }; }
    this.fail();
  }
}

/* ---------- evaluator ---------- */
const BIN = {
  '+': M.add, '-': M.sub, '*': M.mul, '/': M.div, '^': M.pow,
  '=': (a, b) => cmpEq(a, b, false), '≠': (a, b) => cmpEq(a, b, true),
  '>': (a, b) => M.bin(a, b, (x, y) => +(x > y)), '≥': (a, b) => M.bin(a, b, (x, y) => +(x >= y)),
  '<': (a, b) => M.bin(a, b, (x, y) => +(x < y)), '≤': (a, b) => M.bin(a, b, (x, y) => +(x <= y)),
  ' nPr ': (a, b) => M.bin(a, b, M.nPr), ' nCr ': (a, b) => M.bin(a, b, M.nCr),
  'ˣ√': (a, b) => M.bin(a, b, (n, x) => { if (n === 0) err('DOMAIN'); return M.powNum(x, 1 / n); }),
};
function cmpEq(a, b, ne) {
  if (isStr(a) && isStr(b)) return +((a === b) !== ne);
  if (isMat(a) && isMat(b)) {
    const eq = a.rows === b.rows && a.cols === b.cols && a.r.every((r, i) => r.every((v, j) => v === b.r[i][j]));
    return +(eq !== ne);
  }
  return M.bin(a, b, (x, y) => +((Math.abs(x - y) <= 1e-12 * Math.max(Math.abs(x), Math.abs(y))) !== ne));
}
const POST = {
  '²': M.sq, '³': M.cube, '⁻¹': M.inv, '!': a => M.un(a, M.fact),
  '°': a => M.un(a, x => S.mode.angle === 'DEGREE' ? x : x * Math.PI / 180),
  'ʳ': a => M.un(a, x => S.mode.angle === 'RADIAN' ? x : x * 180 / Math.PI),
  'ᵀ': M.transpose, '%': a => M.un(a, x => x / 100),
};

const yCache = {};
function yAst(name) {
  const i = YN.indexOf(name);
  const toks = S.Y[i].t, key = toks.join('\u0001');
  let c = yCache[name];
  if (!c || c.key !== key) {
    if (!toks.length) c = { key, ast: null };
    else {
      const p = new Parser(toks); const ast = p.expr();
      if (!p.end()) p.fail();
      c = { key, ast };
    }
    yCache[name] = c;
  }
  return c.ast;
}
function evalY(name, x) {
  const ast = yAst(name);
  if (!ast) err('INVALID');
  if (++yDepth > 30) { yDepth = 0; err('MEMORY'); }
  LOCAL.push({ X: x });
  try { return ev(ast); } finally { LOCAL.pop(); yDepth--; }
}
/* fast numeric evaluator for graphing: NaN on any error */
function yFunc(name) {
  let ast;
  try { ast = yAst(name); } catch (e) { return null; }
  if (!ast) return null;
  return x => {
    LOCAL.push({ X: x });
    try { const v = ev(ast); return isNum(v) ? v : NaN; }
    catch (e) { if (e.type === 'BREAK') throw e; return NaN; }
    finally { LOCAL.pop(); }
  };
}

function ev(n) {
  switch (n.t) {
    case 'num': return n.v;
    case 'str': return n.v;
    case 'var': return getVar(n.n);
    case 'svar': return getSpecial(n.n);
    case 'ans': return S.ans;
    case 'getkey': { const k = App.lastKey || 0; App.lastKey = 0; return k; }
    case 'list': return n.items.map(x => { const v = ev(x); if (!isNum(v)) err('DATA TYPE'); return v; });
    case 'mat': return new Mat(n.rows.map(r => r.map(x => M.num(ev(x)))));
    case 'lvar': { const l = S.lists[n.n]; if (!l || !l.length) err('INVALID DIM'); return l.slice(); }
    case 'lidx': {
      const l = S.lists[n.n] || [], i = ev(n.idx);
      if (!isNum(i) || !Number.isInteger(i) || i < 1 || i > l.length) err('INVALID DIM');
      return l[i - 1];
    }
    case 'mvar': { const m = S.mats[n.n]; if (!m) err('UNDEFINED'); return new Mat(m.r.map(r => r.slice())); }
    case 'midx': {
      const m = S.mats[n.n]; if (!m) err('UNDEFINED');
      const r = ev(n.r), c = ev(n.c);
      if (r < 1 || c < 1 || r > m.rows || c > m.cols || !Number.isInteger(r) || !Number.isInteger(c)) err('INVALID DIM');
      return m.r[r - 1][c - 1];
    }
    case 'ycall': {
      const x = n.x ? ev(n.x) : getVar('X');
      if (isList(x)) return x.map(v => M.num(evalY(n.n, v)));
      return evalY(n.n, M.num(x));
    }
    case 'neg': return M.neg(ev(n.a));
    case 'bin': return BIN[n.op](ev(n.a), ev(n.b));
    case 'post': return POST[n.op](ev(n.a));
    case 'logic': {
      const f = n.op === 'and' ? (x, y) => +(!!x && !!y) : n.op === 'or' ? (x, y) => +(!!x || !!y) : (x, y) => +(!!x !== !!y);
      return M.bin(ev(n.a), ev(n.b), f);
    }
    case 'call': {
      const fn = FN[n.f] || FN.rand;
      if (n.args.length < fn.a[0] || n.args.length > fn.a[1]) err('ARGUMENT', n.pos);
      return fn.lazy ? fn.f(n.args) : fn.f(n.args.map(ev));
    }
  }
  err('SYNTAX');
}

/* lazy helpers: build x -> value from (expr, var) arg nodes */
function lazyFn(exprNode, varNode) {
  if (!varNode || varNode.t !== 'var') err('SYNTAX');
  const v = varNode.n;
  return x => { LOCAL.push({ [v]: x }); try { return M.num(ev(exprNode)); } finally { LOCAL.pop(); } };
}

/* ---------- function table ---------- */
const FN = {};
function def(name, min, max, f, lazy) { FN[name] = { a: [min, max], f, lazy }; }
const un1 = f => a => M.un(a[0], f);
def('sin(', 1, 1, un1(M.sin)); def('cos(', 1, 1, un1(M.cos)); def('tan(', 1, 1, un1(M.tan));
def('sin⁻¹(', 1, 1, un1(M.asin)); def('cos⁻¹(', 1, 1, un1(M.acos)); def('tan⁻¹(', 1, 1, un1(M.atan));
def('sinh(', 1, 1, un1(Math.sinh)); def('cosh(', 1, 1, un1(Math.cosh)); def('tanh(', 1, 1, un1(Math.tanh));
def('sinh⁻¹(', 1, 1, un1(Math.asinh));
def('cosh⁻¹(', 1, 1, un1(x => { if (x < 1) err('NONREAL ANS'); return Math.acosh(x); }));
def('tanh⁻¹(', 1, 1, un1(x => { if (x <= -1 || x >= 1) err('DOMAIN'); return Math.atanh(x); }));
def('log(', 1, 1, un1(M.log)); def('ln(', 1, 1, un1(M.ln));
def('10^(', 1, 1, un1(x => 10 ** x)); def('e^(', 1, 1, un1(Math.exp));
def('√(', 1, 1, un1(M.sqrt)); def('³√(', 1, 1, un1(Math.cbrt));
def('abs(', 1, 1, a => isMat(a[0]) ? a[0].map(Math.abs) : M.un(a[0], Math.abs));
def('round(', 1, 2, a => isMat(a[0]) ? a[0].map(v => M.round(v, a[1] ?? 9)) : M.bin(a[0], a[1] ?? 9, M.round));
def('iPart(', 1, 1, un1(M.ipart)); def('fPart(', 1, 1, un1(M.fpart)); def('int(', 1, 1, un1(Math.floor));
def('min(', 1, 2, a => a.length === 1 ? Math.min(...M.list(a[0])) : M.bin(a[0], a[1], Math.min));
def('max(', 1, 2, a => a.length === 1 ? Math.max(...M.list(a[0])) : M.bin(a[0], a[1], Math.max));
def('lcm(', 2, 2, a => M.bin(a[0], a[1], M.lcm)); def('gcd(', 2, 2, a => M.bin(a[0], a[1], M.gcd));
def('not(', 1, 1, un1(x => +(x === 0)));
def('rand', 0, 1, a => a.length ? Array.from({ length: M.int(a[0]) }, Math.random) : Math.random());
def('randInt(', 2, 3, a => a[2] !== undefined ? Array.from({ length: M.int(a[2]) }, () => M.randInt(a[0], a[1])) : M.randInt(a[0], a[1]));
def('randNorm(', 2, 3, a => a[2] !== undefined ? Array.from({ length: M.int(a[2]) }, () => M.randNorm(a[0], a[1])) : M.randNorm(a[0], a[1]));
def('randBin(', 2, 3, a => a[2] !== undefined ? Array.from({ length: M.int(a[2]) }, () => M.randBin(a[0], a[1])) : M.randBin(a[0], a[1]));
def('randM(', 2, 2, a => new Mat(Array.from({ length: M.int(a[0]) }, () => Array.from({ length: M.int(a[1]) }, () => M.randInt(-9, 9)))));
def('dim(', 1, 1, a => isList(a[0]) ? a[0].length : isMat(a[0]) ? [a[0].rows, a[0].cols] : err('DATA TYPE'));
def('sum(', 1, 1, a => M.sum(a[0])); def('prod(', 1, 1, a => M.prod(a[0]));
def('mean(', 1, 2, a => M.mean(a[0], a[1])); def('median(', 1, 1, a => M.median(a[0]));
def('stdDev(', 1, 1, a => M.stdDev(a[0])); def('variance(', 1, 1, a => M.variance(a[0]));
def('cumSum(', 1, 1, a => M.cumSum(a[0])); def('ΔList(', 1, 1, a => M.dList(a[0]));
def('augment(', 2, 2, a => M.augment(a[0], a[1]));
def('det(', 1, 1, a => M.det(a[0])); def('identity(', 1, 1, a => M.identity(a[0]));
def('rref(', 1, 1, a => M.rref(a[0])); def('ref(', 1, 1, a => M.rref(a[0], false));
def('real(', 1, 1, un1(x => x)); def('imag(', 1, 1, un1(() => 0)); def('conj(', 1, 1, un1(x => x));
def('angle(', 1, 1, un1(x => x < 0 ? M.fromRad(Math.PI) : 0));
def('R▶Pr(', 2, 2, a => M.bin(a[0], a[1], (x, y) => Math.hypot(x, y)));
def('R▶Pθ(', 2, 2, a => M.bin(a[0], a[1], (x, y) => M.fromRad(Math.atan2(y, x))));
def('P▶Rx(', 2, 2, a => M.bin(a[0], a[1], (r, t) => clean(r * Math.cos(M.toRad(t)))));
def('P▶Ry(', 2, 2, a => M.bin(a[0], a[1], (r, t) => clean(r * Math.sin(M.toRad(t)))));
def('normalpdf(', 1, 3, a => M.un(a[0], x => M.normalpdf(x, a[1], a[2])));
def('normalcdf(', 2, 4, a => M.normalcdf(a[0], a[1], a[2], a[3]));
def('invNorm(', 1, 3, a => M.invNorm(a[0], a[1], a[2]));
def('binompdf(', 2, 3, a => M.binompdf(a[0], a[1], a[2]));
def('binomcdf(', 2, 3, a => M.binomcdf(a[0], a[1], a[2]));
def('poissonpdf(', 2, 2, a => M.poissonpdf(a[0], a[1]));
def('poissoncdf(', 2, 2, a => M.poissoncdf(a[0], a[1]));
def('geometpdf(', 2, 2, a => M.geometpdf(a[0], a[1]));
def('geometcdf(', 2, 2, a => M.geometcdf(a[0], a[1]));
def('seq(', 4, 5, a => {
  const f = lazyFn(a[0], a[1]);
  const lo = M.num(ev(a[2])), hi = M.num(ev(a[3])), st = a[4] ? M.num(ev(a[4])) : 1;
  if (st === 0 || (hi - lo) / st > 999) err('INVALID DIM');
  const out = [];
  for (let x = lo; st > 0 ? x <= hi + 1e-12 : x >= hi - 1e-12; x += st) out.push(f(x));
  return out;
}, true);
def('nDeriv(', 3, 4, a => {
  const f = lazyFn(a[0], a[1]);
  return M.chk(M.nDeriv(f, M.num(ev(a[2])), a[3] ? ev(a[3]) : 1e-3));
}, true);
def('fnInt(', 4, 5, a => M.chk(M.integrate(lazyFn(a[0], a[1]), M.num(ev(a[2])), M.num(ev(a[3])))), true);
def('fMin(', 4, 5, a => M.fmin(lazyFn(a[0], a[1]), M.num(ev(a[2])), M.num(ev(a[3])), 1), true);
def('fMax(', 4, 5, a => M.fmin(lazyFn(a[0], a[1]), M.num(ev(a[2])), M.num(ev(a[3])), -1), true);
def('solve(', 3, 4, a => {
  const f = lazyFn(a[0], a[1]);
  let lo = -1e99, hi = 1e99;
  if (a[3]) { const b = ev(a[3]); if (!isList(b) || b.length !== 2) err('DATA TYPE'); [lo, hi] = b; }
  return M.solve(f, M.num(ev(a[2])), lo, hi);
}, true);

/* ---------- storing ---------- */
function store(t, v) {
  switch (t.k) {
    case 'var': if (!isNum(v)) err('DATA TYPE'); S.vars[t.n] = v; break;
    case 'svar': setSpecial(t.n, v); break;
    case 'lvar': if (!isList(v)) err('DATA TYPE'); S.lists[t.n] = v.slice(); break;
    case 'lidx': {
      const l = S.lists[t.n], i = ev(t.idx);
      if (!isNum(v)) err('DATA TYPE');
      if (!Number.isInteger(i) || i < 1 || i > l.length + 1) err('INVALID DIM');
      l[i - 1] = v; break;
    }
    case 'dim': {
      const n = M.int(v); if (n < 0 || n > 999) err('INVALID DIM');
      const l = S.lists[t.n]; l.length = n; for (let i = 0; i < n; i++) if (l[i] === undefined) l[i] = 0;
      break;
    }
    case 'mvar': if (!isMat(v)) err('DATA TYPE'); S.mats[t.n] = v; break;
    case 'midx': {
      const m = S.mats[t.n]; if (!m) err('UNDEFINED');
      const r = ev(t.r), c = ev(t.c);
      if (r < 1 || c < 1 || r > m.rows || c > m.cols) err('INVALID DIM');
      m.r[r - 1][c - 1] = M.num(v); break;
    }
    case 'yvar': {
      if (!isStr(v)) err('DATA TYPE');
      S.Y[YN.indexOf(t.n)].t = tokenizeText(v);
      Graph.dirty = true; break;
    }
  }
}

/* split token array on ':' (outside strings) */
function splitStmts(toks) {
  const out = [[]]; let q = false;
  for (const t of toks) {
    if (t === '"') q = !q;
    if (t === ':' && !q) out.push([]); else out[out.length - 1].push(t);
  }
  return out;
}

/* run one statement; returns {v, conv} or {cmd:true, v} */
function runStmt(toks) {
  const p = new Parser(toks);
  const s = p.stmt();
  if (s.t === 'cmd') {
    const r = CMDS[s.name].run(s.args);
    return { v: r === undefined ? 'Done' : r, cmd: true };
  }
  let v = ev(s.e);
  if (s.target) store(s.target, v);
  if (!isStr(v)) S.ans = v;
  return { v, conv: s.conv };
}
function evalTokens(toks) {
  const p = new Parser(toks);
  const e = p.expr();
  if (!p.end()) p.fail();
  return ev(e);
}
function evalNum(toks) { return M.num(evalTokens(toks)); }

/* turn typed text (e.g. from a string or the PC keyboard) into tokens, greedy longest match */
let _tokList = null;
function tokenizeText(s) {
  if (!_tokList) {
    _tokList = [...Object.keys(FN), ...Object.keys(CMDS), ...LISTS, ...YN, ...MATS, ...SPECIAL, 'Ans', 'π', 'ˣ√', ' and ', ' or ', ' xor ', ' nPr ', ' nCr ', '⁻¹', '▶Frac', '▶Dec', '▶DMS', 'getKey']
      .sort((a, b) => b.length - a.length);
  }
  const out = []; let i = 0;
  while (i < s.length) {
    const m = _tokList.find(t => s.startsWith(t, i));
    if (m) { out.push(m); i += m.length; }
    else { const c = chars(s.slice(i))[0]; out.push(c); i += c.length; }
  }
  return out;
}
