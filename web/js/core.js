'use strict';
/* ===== Core: state, errors, value types, number formatting ===== */

const LISTS = ['L₁', 'L₂', 'L₃', 'L₄', 'L₅', 'L₆'];
const YN = ['Y₁', 'Y₂', 'Y₃', 'Y₄', 'Y₅', 'Y₆', 'Y₇', 'Y₈', 'Y₉', 'Y₀'];
const MATS = ['[A]', '[B]', '[C]', '[D]', '[E]', '[F]', '[G]', '[H]', '[I]', '[J]'];
const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZθ'.split('');

function defaultState() {
  return {
    mode: { notation: 'NORMAL', float: -1, angle: 'RADIAN', draw: 'CONNECTED' },
    fmt: { coord: true, grid: false, axes: true, label: false, expr: true },
    vars: {},
    ans: 0,
    lists: Object.fromEntries(LISTS.map(n => [n, []])),
    mats: {},
    Y: YN.map(() => ({ t: [], on: true })),
    win: { Xmin: -10, Xmax: 10, Xscl: 1, Ymin: -10, Ymax: 10, Yscl: 1, Xres: 1 },
    zprev: null, zsto: null,
    tbl: { start: 0, step: 1 },
    plots: [0, 1, 2].map(() => ({ on: false, type: 0, x: 'L₁', y: 'L₂', mark: 0 })),
    stats: {},
    progs: {},
    entries: [],
    draw: [],
    contrast: 0,
    solverEq: [],
    zfact: [4, 4],
  };
}

let S = defaultState();
const STORE_KEY = 'gx84-state-v1';
function saveState() {
  try { localStorage.setItem(STORE_KEY, JSON.stringify(S, (k, v) => v instanceof Mat ? { __mat: v.r } : v)); } catch (e) { }
}
function loadState() {
  try {
    const raw = localStorage.getItem(STORE_KEY);
    if (!raw) return;
    const o = JSON.parse(raw, (k, v) => v && v.__mat ? new Mat(v.__mat) : v);
    const d = defaultState();
    for (const k in d) if (o[k] !== undefined) S[k] = o[k];
    for (const k in d.mode) if (S.mode[k] === undefined) S.mode[k] = d.mode[k];
  } catch (e) { S = defaultState(); }
}

/* ---- errors ---- */
class CalcErr extends Error {
  constructor(type, pos) { super(type); this.type = type; this.pos = pos; }
}
function err(type, pos) { throw new CalcErr(type, pos); }

/* ---- matrix value ---- */
class Mat {
  constructor(r) { this.r = r; }
  get rows() { return this.r.length; }
  get cols() { return this.r[0] ? this.r[0].length : 0; }
  map(f) { return new Mat(this.r.map((row, i) => row.map((v, j) => f(v, i, j)))); }
}
const isMat = v => v instanceof Mat;
const isList = v => Array.isArray(v);
const isStr = v => typeof v === 'string';
const isNum = v => typeof v === 'number';

/* ---- graphemes ---- */
const _seg = typeof Intl !== 'undefined' && Intl.Segmenter ? new Intl.Segmenter() : null;
const _gcache = new Map();
function chars(s) {
  if (_gcache.has(s)) return _gcache.get(s);
  const r = _seg ? Array.from(_seg.segment(s), g => g.segment) : Array.from(s);
  if (_gcache.size > 4000) _gcache.clear();
  _gcache.set(s, r);
  return r;
}
const clen = s => chars(s).length;

/* ---- number formatting ---- */
function negs(s) { return s.replace(/-/g, '⁻'); }

function fmtNum(x, sig = 10, forceFloat = false) {
  if (typeof x !== 'number') return fmtVal(x);
  if (Number.isNaN(x)) return 'undef';
  if (!isFinite(x)) return x > 0 ? '9.999999999ᴇ99' : '⁻9.999999999ᴇ99';
  const fl = forceFloat ? -1 : S.mode.float, nt = S.mode.notation;
  if (x === 0) return fl >= 0 && nt === 'NORMAL' ? (fl ? '0.' + '0'.repeat(fl) : '0') : (fl >= 0 ? (fl ? '0.' + '0'.repeat(fl) : '0') + (nt === 'NORMAL' ? '' : 'ᴇ0') : '0');
  const neg = x < 0;
  let ax = Math.abs(x);
  ax = +ax.toPrecision(Math.min(sig, 15));
  let s;
  if (nt === 'NORMAL' && ax < 10 ** sig && ax >= 1e-3) {
    if (fl < 0) {
      s = String(+ax.toPrecision(sig));
      if (s.includes('e')) s = ax.toFixed(Math.max(0, sig - 1 - Math.floor(Math.log10(ax)))).replace(/\.?0+$/, '');
    } else {
      s = ax.toFixed(fl);
      const digits = s.replace('.', '').replace(/^0+/, '').length;
      if (digits > sig) s = String(+ax.toPrecision(sig));
    }
    if (s.startsWith('0.')) s = s.slice(1);
  } else {
    let [m, e] = ax.toExponential(fl < 0 ? sig - 1 : Math.min(fl, sig - 1)).split('e');
    e = +e;
    if (nt === 'ENG') {
      const k = ((e % 3) + 3) % 3;
      if (k) {
        m = (+m * 10 ** k).toFixed(fl < 0 ? Math.max(0, sig - 1 - k) : fl);
        e -= k;
      }
    }
    if (fl < 0 && m.includes('.')) m = m.replace(/\.?0+$/, '');
    s = m + 'ᴇ' + (e < 0 ? '⁻' + (-e) : e);
  }
  return (neg ? '⁻' : '') + s;
}

/* format a number to fit within n characters (tables, list editor) */
function fmtFit(x, n) {
  if (typeof x !== 'number') return '';
  for (let sig = 10; sig >= 1; sig--) {
    const s = fmtNum(x, sig);
    if (clen(s) <= n) return s;
  }
  return fmtNum(x, 1).slice(0, n);
}

function toFrac(x) {
  if (typeof x !== 'number') return null;
  if (Number.isInteger(x)) return fmtNum(x);
  const ax = Math.abs(x);
  let h1 = 1, h0 = 0, k1 = 0, k0 = 1, b = ax;
  for (let i = 0; i < 40; i++) {
    const a = Math.floor(b);
    [h1, h0] = [a * h1 + h0, h1];
    [k1, k0] = [a * k1 + k0, k1];
    if (k1 >= 10000) return null;
    if (Math.abs(ax - h1 / k1) <= 1e-11 * Math.max(1, ax)) return (x < 0 ? '⁻' : '') + h1 + '/' + k1;
    const f = b - a;
    if (f < 1e-14) break;
    b = 1 / f;
  }
  return null;
}

function toDMS(x) {
  const neg = x < 0; let a = Math.abs(x);
  let d = Math.floor(a), mf = (a - d) * 60, m = Math.floor(mf), s = (mf - m) * 60;
  s = +s.toPrecision(8);
  if (s >= 60) { s -= 60; m++; } if (m >= 60) { m -= 60; d++; }
  return (neg ? '⁻' : '') + d + '°' + m + "'" + fmtNum(s, 8, true) + '"';
}

/* value -> array of display lines (matrices produce several lines) */
function fmtVal(v, how) {
  if (isStr(v)) return v;
  if (isNum(v)) {
    if (how === 'frac') return toFrac(v) || fmtNum(v);
    if (how === 'dms') return toDMS(v);
    return fmtNum(v);
  }
  if (isList(v)) return '{' + v.map(x => how === 'frac' ? (toFrac(x) || fmtNum(x)) : fmtNum(x)).join(' ') + '}';
  if (isMat(v)) return fmtMatLines(v, how).join('\n');
  return String(v);
}
function fmtMatLines(m, how) {
  const cols = [];
  for (let j = 0; j < m.cols; j++) {
    const col = m.r.map(r => how === 'frac' ? (toFrac(r[j]) || fmtNum(r[j])) : fmtNum(r[j]));
    const w = Math.max(...col.map(clen));
    cols.push(col.map(s => ' '.repeat(w - clen(s)) + s));
  }
  return m.r.map((_, i) => (i === 0 ? '[' : ' ') + '[' + cols.map(c => c[i]).join(' ') + ']' + (i === m.rows - 1 ? ']' : ''));
}

/* tokens -> string */
const tstr = t => t.join('');
/* a number string -> tokens (one char each) */
const numToks = s => chars(s);
