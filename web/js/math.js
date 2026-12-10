'use strict';
/* ===== Numeric library: checked arithmetic, lists, matrices, special functions, solvers ===== */

const M = {};

M.chk = function (x) {
  if (typeof x === 'number') {
    if (Number.isNaN(x)) err('DOMAIN');
    if (!isFinite(x) || Math.abs(x) >= 1e100) err('OVERFLOW');
    if (Math.abs(x) < 1e-99) return 0;
  }
  return x;
};
M.num = function (v) { if (!isNum(v)) err('DATA TYPE'); return v; };
M.int = function (v) { M.num(v); if (!Number.isInteger(v)) err('DOMAIN'); return v; };

/* elementwise for lists; scalars pass through */
M.bin = function (a, b, f) {
  if (isStr(a) || isStr(b)) err('DATA TYPE');
  if (isList(a) || isList(b)) {
    if (isMat(a) || isMat(b)) err('DATA TYPE');
    if (isList(a) && isList(b)) {
      if (a.length !== b.length) err('DIM MISMATCH');
      return a.map((x, i) => M.chk(f(x, b[i])));
    }
    return isList(a) ? a.map(x => M.chk(f(x, b))) : b.map(x => M.chk(f(a, x)));
  }
  if (isMat(a) || isMat(b)) err('DATA TYPE');
  return M.chk(f(a, b));
};
M.un = function (a, f) {
  if (isList(a)) return a.map(x => M.chk(f(x)));
  if (isMat(a) || isStr(a)) err('DATA TYPE');
  return M.chk(f(a));
};
const lift = f => a => M.un(a, f);

/* exact-ish cleanup for trig */
const clean = r => Math.abs(r) < 1e-13 ? 0 : r;
M.toRad = x => S.mode.angle === 'DEGREE' ? x * Math.PI / 180 : x;
M.fromRad = x => S.mode.angle === 'DEGREE' ? x * 180 / Math.PI : x;

M.add = (a, b) => {
  if (isStr(a) && isStr(b)) return a + b;
  if (isMat(a) && isMat(b)) {
    if (a.rows !== b.rows || a.cols !== b.cols) err('DIM MISMATCH');
    return a.map((v, i, j) => M.chk(v + b.r[i][j]));
  }
  return M.bin(a, b, (x, y) => x + y);
};
M.sub = (a, b) => {
  if (isMat(a) && isMat(b)) {
    if (a.rows !== b.rows || a.cols !== b.cols) err('DIM MISMATCH');
    return a.map((v, i, j) => M.chk(v - b.r[i][j]));
  }
  return M.bin(a, b, (x, y) => x - y);
};
M.mul = (a, b) => {
  if (isMat(a) && isMat(b)) return M.matmul(a, b);
  if (isMat(a) && isNum(b)) return a.map(v => M.chk(v * b));
  if (isNum(a) && isMat(b)) return b.map(v => M.chk(v * a));
  return M.bin(a, b, (x, y) => x * y);
};
M.div = (a, b) => {
  if (isMat(a) && isNum(b)) { if (b === 0) err('DIVIDE BY 0'); return a.map(v => M.chk(v / b)); }
  return M.bin(a, b, (x, y) => { if (y === 0) err('DIVIDE BY 0'); return x / y; });
};
M.powNum = (x, y) => {
  if (x === 0) { if (y === 0) err('DOMAIN'); if (y < 0) err('DIVIDE BY 0'); return 0; }
  if (x < 0 && !Number.isInteger(y)) {
    const inv = 1 / y, ri = Math.round(inv);
    if (Math.abs(inv - ri) < 1e-10 && Math.abs(ri) % 2 === 1) return -Math.pow(-x, y);
    // rational p/q with odd q
    for (let q = 3; q < 100; q += 2) {
      const p = y * q;
      if (Math.abs(p - Math.round(p)) < 1e-9) return (Math.round(p) % 2 ? -1 : 1) * Math.pow(-x, y);
    }
    err('NONREAL ANS');
  }
  return Math.pow(x, y);
};
M.pow = (a, b) => {
  if (isMat(a)) {
    if (!isNum(b) || !Number.isInteger(b) || b < 0) err('DOMAIN');
    if (a.rows !== a.cols) err('INVALID DIM');
    let r = M.identity(a.rows);
    for (let i = 0; i < b; i++) r = M.matmul(r, a);
    return r;
  }
  return M.bin(a, b, M.powNum);
};
M.neg = a => isMat(a) ? a.map(v => -v) : M.un(a, x => -x);
M.sq = a => isMat(a) ? M.pow(a, 2) : M.un(a, x => x * x);
M.cube = a => isMat(a) ? M.pow(a, 3) : M.un(a, x => x * x * x);
M.inv = a => isMat(a) ? M.matinv(a) : M.un(a, x => { if (x === 0) err('DIVIDE BY 0'); return 1 / x; });

M.fact = x => {
  if (x < 0 || !Number.isInteger(x)) err('DOMAIN');
  if (x > 69) err('OVERFLOW');
  let r = 1; for (let i = 2; i <= x; i++) r *= i; return r;
};
M.nPr = (n, r) => {
  if (!Number.isInteger(n) || !Number.isInteger(r) || n < 0 || r < 0) err('DOMAIN');
  if (r > n) return 0;
  let p = 1; for (let i = 0; i < r; i++) p *= (n - i); return p;
};
M.nCr = (n, r) => {
  if (!Number.isInteger(n) || !Number.isInteger(r) || n < 0 || r < 0) err('DOMAIN');
  if (r > n) return 0;
  r = Math.min(r, n - r);
  let p = 1; for (let i = 1; i <= r; i++) p = p * (n - r + i) / i; return Math.round(p);
};
M.gcd = (a, b) => {
  if (!Number.isInteger(a) || !Number.isInteger(b)) err('DOMAIN');
  a = Math.abs(a); b = Math.abs(b);
  while (b) [a, b] = [b, a % b];
  return a;
};
M.lcm = (a, b) => { const g = M.gcd(a, b); return g ? Math.abs(a * b) / g : 0; };
M.round = (x, d = 9) => {
  if (d < 0 || d > 9 || !Number.isInteger(d)) err('DOMAIN');
  return +(Math.sign(x) * Math.round(Math.abs(x) * 10 ** d) / 10 ** d).toPrecision(14);
};
M.ipart = x => Math.trunc(x);
M.fpart = x => +(x - Math.trunc(x)).toPrecision(12);

/* ---- trig ---- */
M.sin = x => clean(Math.sin(M.toRad(x)));
M.cos = x => clean(Math.cos(M.toRad(x)));
M.tan = x => { const r = M.toRad(x); const c = clean(Math.cos(r)); if (c === 0) err('DOMAIN'); return clean(Math.sin(r) / Math.cos(r)); };
M.asin = x => { if (x < -1 || x > 1) err('DOMAIN'); return M.fromRad(Math.asin(x)); };
M.acos = x => { if (x < -1 || x > 1) err('DOMAIN'); return M.fromRad(Math.acos(x)); };
M.atan = x => M.fromRad(Math.atan(x));
M.ln = x => { if (x < 0) err('NONREAL ANS'); if (x === 0) err('DOMAIN'); return Math.log(x); };
M.log = x => { if (x < 0) err('NONREAL ANS'); if (x === 0) err('DOMAIN'); return Math.log10(x); };
M.sqrt = x => { if (x < 0) err('NONREAL ANS'); return Math.sqrt(x); };

/* ---- list helpers ---- */
M.list = v => { if (!isList(v)) err('DATA TYPE'); return v; };
M.sum = l => M.list(l).reduce((a, b) => a + b, 0);
M.prod = l => M.list(l).reduce((a, b) => a * b, 1);
M.mean = (l, f) => {
  M.list(l); if (!l.length) err('INVALID DIM');
  if (f) { const n = M.sum(f); return l.reduce((a, x, i) => a + x * f[i], 0) / n; }
  return M.sum(l) / l.length;
};
M.sorted = l => M.list(l).slice().sort((a, b) => a - b);
M.median = l => {
  const s = M.sorted(l); if (!s.length) err('INVALID DIM');
  const n = s.length; return n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2;
};
M.variance = l => {
  M.list(l); if (l.length < 2) err('INVALID DIM');
  const m = M.mean(l); return l.reduce((a, x) => a + (x - m) ** 2, 0) / (l.length - 1);
};
M.stdDev = l => Math.sqrt(M.variance(l));
M.cumSum = l => { let s = 0; return M.list(l).map(x => s += x); };
M.dList = l => { M.list(l); if (l.length < 2) err('INVALID DIM'); return l.slice(1).map((x, i) => x - l[i]); };

/* ---- matrices ---- */
M.identity = n => {
  if (!Number.isInteger(n) || n < 1 || n > 99) err('INVALID DIM');
  return new Mat(Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => +(i === j))));
};
M.matmul = (a, b) => {
  if (a.cols !== b.rows) err('DIM MISMATCH');
  return new Mat(a.r.map(row => b.r[0].map((_, j) => M.chk(row.reduce((s, v, k) => s + v * b.r[k][j], 0)))));
};
M.transpose = a => { if (!isMat(a)) err('DATA TYPE'); return new Mat(a.r[0].map((_, j) => a.r.map(r => r[j]))); };
M.det = a => {
  if (!isMat(a)) err('DATA TYPE');
  if (a.rows !== a.cols) err('INVALID DIM');
  const n = a.rows, m = a.r.map(r => r.slice());
  let d = 1;
  for (let c = 0; c < n; c++) {
    let p = c;
    for (let r = c + 1; r < n; r++) if (Math.abs(m[r][c]) > Math.abs(m[p][c])) p = r;
    if (Math.abs(m[p][c]) < 1e-14) return 0;
    if (p !== c) { [m[p], m[c]] = [m[c], m[p]]; d = -d; }
    d *= m[c][c];
    for (let r = c + 1; r < n; r++) {
      const f = m[r][c] / m[c][c];
      for (let k = c; k < n; k++) m[r][k] -= f * m[c][k];
    }
  }
  return +d.toPrecision(13);
};
M.rref = (a, reduced = true) => {
  if (!isMat(a)) err('DATA TYPE');
  const m = a.r.map(r => r.slice()), R = a.rows, C = a.cols;
  let lead = 0;
  for (let r = 0; r < R && lead < C; r++, lead++) {
    let p = r;
    for (let i = r; i < R; i++) if (Math.abs(m[i][lead]) > Math.abs(m[p][lead])) p = i;
    if (Math.abs(m[p][lead]) < 1e-13) { r--; continue; }
    [m[p], m[r]] = [m[r], m[p]];
    const lv = m[r][lead];
    for (let k = 0; k < C; k++) m[r][k] /= lv;
    for (let i = reduced ? 0 : r + 1; i < R; i++) {
      if (i === r) continue;
      const f = m[i][lead];
      for (let k = 0; k < C; k++) m[i][k] -= f * m[r][k];
    }
  }
  return new Mat(m.map(r => r.map(v => Math.abs(v) < 1e-12 ? 0 : +v.toPrecision(13))));
};
M.matinv = a => {
  if (a.rows !== a.cols) err('INVALID DIM');
  const n = a.rows;
  if (Math.abs(M.det(a)) < 1e-14) err('SINGULAR MAT');
  const aug = new Mat(a.r.map((row, i) => row.concat(Array.from({ length: n }, (_, j) => +(i === j)))));
  const r = M.rref(aug);
  return new Mat(r.r.map(row => row.slice(n)));
};
M.augment = (a, b) => {
  if (isList(a) && isList(b)) return a.concat(b);
  if (isMat(a) && isMat(b)) {
    if (a.rows !== b.rows) err('DIM MISMATCH');
    return new Mat(a.r.map((r, i) => r.concat(b.r[i])));
  }
  err('DATA TYPE');
};

/* ---- random ---- */
M.randInt = (lo, hi) => {
  if (lo > hi) [lo, hi] = [hi, lo];
  return lo + Math.floor(Math.random() * (hi - lo + 1));
};
M.randNorm = (mu, sd) => {
  let u = 0, v = 0; while (!u) u = Math.random(); while (!v) v = Math.random();
  return mu + sd * Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v);
};
M.randBin = (n, p) => { let k = 0; for (let i = 0; i < n; i++) if (Math.random() < p) k++; return k; };

/* ---- distributions ---- */
function erfSeries(x) { // positive-term series, accurate for |x| < ~6
  const x2 = x * x;
  let term = x, sum = x;
  for (let n = 1; n < 200; n++) {
    term *= 2 * x2 / (2 * n + 1);
    sum += term;
    if (term < sum * 1e-17) break;
  }
  return 2 / Math.sqrt(Math.PI) * Math.exp(-x2) * sum;
}
M.erfc = function erfc(x) {
  if (x < 0) return 2 - erfc(-x);
  if (x < 3) return 1 - erfSeries(x);
  let f = x;
  for (let k = 80; k >= 1; k--) f = x + (k / 2) / f;
  return Math.exp(-x * x) / Math.sqrt(Math.PI) / f;
};
M.Phi = z => 0.5 * M.erfc(-z / Math.SQRT2);
M.normalpdf = (x, mu = 0, sd = 1) => {
  if (sd <= 0) err('DOMAIN');
  return Math.exp(-((x - mu) ** 2) / (2 * sd * sd)) / (sd * Math.sqrt(2 * Math.PI));
};
M.normalcdf = (lo, hi, mu = 0, sd = 1) => {
  if (sd <= 0) err('DOMAIN');
  const a = (lo - mu) / sd, b = (hi - mu) / sd;
  if (a > 0) return 0.5 * (M.erfc(a / Math.SQRT2) - M.erfc(b / Math.SQRT2));
  return M.Phi(b) - M.Phi(a);
};
M.invNorm = (p, mu = 0, sd = 1) => {
  if (p <= 0 || p >= 1 || sd <= 0) err('DOMAIN');
  // Acklam's approximation + Halley refinement
  const a = [-3.969683028665376e+01, 2.209460984245205e+02, -2.759285104469687e+02, 1.383577518672690e+02, -3.066479806614716e+01, 2.506628277459239e+00];
  const b = [-5.447609879822406e+01, 1.615858368580409e+02, -1.556989798598866e+02, 6.680131188771972e+01, -1.328068155288572e+01];
  const c = [-7.784894002430293e-03, -3.223964580411365e-01, -2.400758277161838e+00, -2.549732539343734e+00, 4.374664141464968e+00, 2.938163982698783e+00];
  const d = [7.784695709041462e-03, 3.224671290700398e-01, 2.445134137142996e+00, 3.754408661907416e+00];
  const pl = 0.02425; let q, r, x;
  if (p < pl) { q = Math.sqrt(-2 * Math.log(p)); x = (((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1); }
  else if (p <= 1 - pl) { q = p - 0.5; r = q * q; x = (((((a[0] * r + a[1]) * r + a[2]) * r + a[3]) * r + a[4]) * r + a[5]) * q / (((((b[0] * r + b[1]) * r + b[2]) * r + b[3]) * r + b[4]) * r + 1); }
  else { q = Math.sqrt(-2 * Math.log(1 - p)); x = -(((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1); }
  for (let i = 0; i < 2; i++) {
    const e = M.Phi(x) - p, u = e * Math.sqrt(2 * Math.PI) * Math.exp(x * x / 2);
    x = x - u / (1 + x * u / 2);
  }
  return mu + sd * x;
};
M.binompdf = (n, p, x) => {
  if (!Number.isInteger(n) || n < 0 || p < 0 || p > 1) err('DOMAIN');
  const f = k => (k < 0 || k > n || !Number.isInteger(k)) ? 0 : M.nCr(n, k) * p ** k * (1 - p) ** (n - k);
  if (x === undefined) return Array.from({ length: n + 1 }, (_, k) => f(k));
  return M.un(x, f);
};
M.binomcdf = (n, p, x) => {
  const all = M.binompdf(n, p), cum = M.cumSum(all);
  if (x === undefined) return cum;
  return M.un(x, k => k < 0 ? 0 : k >= n ? 1 : cum[Math.floor(k)]);
};
M.poissonpdf = (mu, x) => M.un(x, k => {
  if (mu <= 0) err('DOMAIN'); if (k < 0 || !Number.isInteger(k)) return 0;
  return Math.exp(-mu + k * Math.log(mu) - M.lnFact(k));
});
M.poissoncdf = (mu, x) => M.un(x, k => {
  let s = 0; for (let i = 0; i <= Math.floor(k); i++) s += Math.exp(-mu + i * Math.log(mu) - M.lnFact(i)); return Math.min(1, s);
});
M.geometpdf = (p, x) => M.un(x, k => { if (p <= 0 || p > 1) err('DOMAIN'); return k < 1 ? 0 : p * (1 - p) ** (k - 1); });
M.geometcdf = (p, x) => M.un(x, k => { if (p <= 0 || p > 1) err('DOMAIN'); return k < 1 ? 0 : 1 - (1 - p) ** Math.floor(k); });
M.lnFact = n => { let s = 0; for (let i = 2; i <= n; i++) s += Math.log(i); return s; };

/* ---- calculus / solvers (f: number -> number, may throw) ---- */
M.safe = (f, x) => { try { const y = f(x); return isNum(y) && isFinite(y) ? y : NaN; } catch (e) { if (e.type === 'BREAK') throw e; return NaN; } };

M.nDeriv = (f, x, h = 1e-3) => (f(x + h) - f(x - h)) / (2 * h);

M.integrate = (f, a, b) => {
  if (a === b) return 0;
  // adaptive Gauss–Kronrod 7/15
  const xgk = [0.991455371120813, 0.949107912342759, 0.864864423359769, 0.741531185599394, 0.586087235467691, 0.405845151377397, 0.207784955007898, 0];
  const wgk = [0.022935322010529, 0.063092092629979, 0.104790010322250, 0.140653259715525, 0.169004726639267, 0.190350578064785, 0.204432940075298, 0.209482141084728];
  const wg = [0.129484966168870, 0.279705391489277, 0.381830050505119, 0.417959183673469];
  const seg = (lo, hi) => {
    const c = (lo + hi) / 2, h = (hi - lo) / 2;
    const fc = f(c);
    let k = fc * wgk[7], g = fc * wg[3];
    for (let i = 0; i < 7; i++) {
      const dx = h * xgk[i], s = f(c - dx) + f(c + dx);
      k += wgk[i] * s;
      if (i % 2 === 1) g += wg[(i - 1) / 2] * s;
    }
    return [k * h, Math.abs((k - g) * h)];
  };
  let total = 0, budget = 400;
  const stack = [[a, b, 0]];
  while (stack.length) {
    const [lo, hi, depth] = stack.pop();
    const [v, e] = seg(lo, hi);
    if (!isFinite(v)) err('DOMAIN');
    if (e <= 1e-11 * Math.max(1, Math.abs(v)) || depth > 30 || --budget < 0) total += v;
    else { const m = (lo + hi) / 2; stack.push([lo, m, depth + 1], [m, hi, depth + 1]); }
  }
  return total;
};

M.fmin = (f, lo, hi, sign = 1) => {
  if (lo > hi) [lo, hi] = [hi, lo];
  const g = x => sign * f(x);
  // coarse scan, then golden section around best sample
  const N = 60; let bi = 0, bv = Infinity;
  for (let i = 0; i <= N; i++) { const v = M.safe(g, lo + (hi - lo) * i / N); if (v < bv) { bv = v; bi = i; } }
  let a = lo + (hi - lo) * Math.max(0, bi - 1) / N, b = lo + (hi - lo) * Math.min(N, bi + 1) / N;
  const r = (Math.sqrt(5) - 1) / 2;
  let c = b - r * (b - a), d = a + r * (b - a), fc = M.safe(g, c), fd = M.safe(g, d);
  for (let i = 0; i < 200 && Math.abs(b - a) > 1e-12 * Math.max(1, Math.abs(a)); i++) {
    if (fc < fd) { b = d; d = c; fd = fc; c = b - r * (b - a); fc = M.safe(g, c); }
    else { a = c; c = d; fc = fd; d = a + r * (b - a); fd = M.safe(g, d); }
  }
  const x = (a + b) / 2;
  return Math.abs(x) < 1e-11 ? 0 : x;
};

/* Brent's method on a bracket */
M.brent = (f, a, b) => {
  let fa = f(a), fb = f(b);
  if (fa === 0) return a; if (fb === 0) return b;
  if (fa * fb > 0) err('NO SIGN CHNG');
  let c = a, fc = fa, d = b - a, e = d;
  for (let i = 0; i < 200; i++) {
    if (fb * fc > 0) { c = a; fc = fa; d = e = b - a; }
    if (Math.abs(fc) < Math.abs(fb)) { a = b; b = c; c = a; fa = fb; fb = fc; fc = fa; }
    const tol = 2e-16 * Math.abs(b) + 1e-15, m = (c - b) / 2;
    if (Math.abs(m) <= tol || fb === 0) return b;
    if (Math.abs(e) >= tol && Math.abs(fa) > Math.abs(fb)) {
      let s = fb / fa, p, q;
      if (a === c) { p = 2 * m * s; q = 1 - s; }
      else { const qq = fa / fc, r = fb / fc; p = s * (2 * m * qq * (qq - r) - (b - a) * (r - 1)); q = (qq - 1) * (r - 1) * (s - 1); }
      if (p > 0) q = -q; else p = -p;
      if (2 * p < Math.min(3 * m * q - Math.abs(tol * q), Math.abs(e * q))) { e = d; d = p / q; }
      else { d = m; e = m; }
    } else { d = m; e = m; }
    a = b; fa = fb;
    b += Math.abs(d) > tol ? d : (m > 0 ? tol : -tol);
    fb = f(b);
    if (!isFinite(fb)) err('NO SIGN CHNG');
  }
  return b;
};

/* root near guess, optionally within [lo,hi] */
M.solve = (f, guess, lo = -1e99, hi = 1e99) => {
  const g = x => M.safe(f, x);
  if (g(guess) === 0) return guess;
  // Newton/secant first
  let x0 = guess, x1 = guess === 0 ? 1e-4 : guess * (1 + 1e-4);
  let f0 = g(x0), f1 = g(x1);
  for (let i = 0; i < 60 && isFinite(f0) && isFinite(f1); i++) {
    if (f0 * f1 < 0) return M.brent(g, Math.min(x0, x1), Math.max(x0, x1));
    if (f1 === f0) break;
    const x2 = x1 - f1 * (x1 - x0) / (f1 - f0);
    if (!isFinite(x2) || x2 < lo || x2 > hi) break;
    x0 = x1; f0 = f1; x1 = x2; f1 = g(x1);
    if (f1 === 0 || Math.abs(x1 - x0) < 1e-14 * Math.max(1, Math.abs(x1))) {
      if (Math.abs(f1) < 1e-9) return x1;
    }
  }
  // expanding scan for a sign change around the guess
  const fg = g(guess);
  for (let step = Math.max(1e-3, Math.abs(guess) * 1e-3); step < 1e12; step *= 1.6) {
    for (const s of [1, -1]) {
      const x = guess + s * step;
      if (x < lo || x > hi) continue;
      const fx = g(x);
      if (isFinite(fx) && isFinite(fg) && fx * fg <= 0) return M.brent(g, Math.min(guess, x), Math.max(guess, x));
    }
  }
  err('NO SIGN CHNG');
};

/* ---- regressions / statistics ---- */
M.polyfit = (xs, ys, deg) => {
  const n = deg + 1;
  if (xs.length < n) err('DIM MISMATCH');
  const A = Array.from({ length: n }, () => Array(n + 1).fill(0));
  for (let i = 0; i < xs.length; i++) {
    const p = []; for (let k = 0; k < 2 * n; k++) p.push(xs[i] ** k);
    for (let r = 0; r < n; r++) {
      for (let c = 0; c < n; c++) A[r][c] += p[r + c];
      A[r][n] += ys[i] * p[r];
    }
  }
  const sol = M.rref(new Mat(A)).r.map(r => r[n]); // coefficients c0..cdeg
  return sol.reverse(); // highest power first
};
M.corr = (xs, ys) => {
  const n = xs.length, mx = M.mean(xs), my = M.mean(ys);
  let sxy = 0, sxx = 0, syy = 0;
  for (let i = 0; i < n; i++) { sxy += (xs[i] - mx) * (ys[i] - my); sxx += (xs[i] - mx) ** 2; syy += (ys[i] - my) ** 2; }
  return sxy / Math.sqrt(sxx * syy);
};
M.r2 = (xs, ys, f) => {
  const my = M.mean(ys); let ssr = 0, sst = 0;
  for (let i = 0; i < xs.length; i++) { ssr += (ys[i] - f(xs[i])) ** 2; sst += (ys[i] - my) ** 2; }
  return 1 - ssr / sst;
};
M.quartiles = l => {
  const s = M.sorted(l), n = s.length;
  const med = a => { const k = a.length; return k % 2 ? a[(k - 1) / 2] : (a[k / 2 - 1] + a[k / 2]) / 2; };
  const lo = s.slice(0, Math.floor(n / 2)), hi = s.slice(Math.ceil(n / 2));
  return [lo.length ? med(lo) : s[0], med(s), hi.length ? med(hi) : s[n - 1]];
};
