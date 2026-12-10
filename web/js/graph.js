'use strict';
/* ===== Graphing: Y= editor, WINDOW/FORMAT/TBLSET, graph screen, trace, CALC, ZOOM, DRAW, TABLE ===== */

const GW = 95, GH = 63;

const Graph = {
  dirty: true, buf: new Uint8Array(GW * GH), mode: 'free', cx: 47, cy: 31,
  ti: 0, tx: 0, pi: 0, calc: null, msg: null, xed: null, box: null, shade: null,

  win() { const w = S.win; return { w, dx: (w.Xmax - w.Xmin) / 94, dy: (w.Ymax - w.Ymin) / 62 }; },
  X(x) { const { w, dx } = this.win(); return (x - w.Xmin) / dx; },
  Y(y) { const { w, dy } = this.win(); return (w.Ymax - y) / dy; },
  xOf(i) { const { w, dx } = this.win(); return w.Xmin + i * dx; },
  yOf(j) { const { w, dy } = this.win(); return w.Ymax - j * dy; },

  validate() {
    const w = S.win;
    if (!(w.Xmin < w.Xmax) || !(w.Ymin < w.Ymax)) err('WINDOW RANGE');
    for (let n = 0; n < 10; n++) if (S.Y[n].on && S.Y[n].t.length) {
      try { yAst(YN[n]); }
      catch (e) { e.yIndex = n; throw e; }
    }
  },
  open(mode) {
    try { this.validate(); }
    catch (e) {
      App.error(e, e.yIndex !== undefined ? () => { App.show(YEdit); YEdit.focus(e.yIndex, e.pos); } : null);
      return;
    }
    this.calc = null; this.msg = null; this.xed = null; this.box = null; this.shade = null;
    if (mode === 'trace') this.startTrace(); else this.mode = 'free';
    App.show(this);
  },

  /* ---------- rasterize ---------- */
  build() {
    const B = this.buf = new Uint8Array(GW * GH);
    this.dirty = false;
    const { w, dx, dy } = this.win();
    if (!(w.Xmin < w.Xmax && w.Ymin < w.Ymax)) return;
    const X = x => (x - w.Xmin) / dx, Y = y => (w.Ymax - y) / dy;
    const set = (i, j) => { i = Math.round(i); j = Math.round(j); if (i >= 0 && i < GW && j >= 0 && j < GH) B[j * GW + i] = 1; };
    const line = (x0, y0, x1, y1) => {
      const cl = v => Math.max(-2000, Math.min(2000, v));
      x0 = Math.round(cl(x0)); y0 = Math.round(cl(y0)); x1 = Math.round(cl(x1)); y1 = Math.round(cl(y1));
      if ((y0 < 0 && y1 < 0) || (y0 >= GH && y1 >= GH) || (x0 < 0 && x1 < 0) || (x0 >= GW && x1 >= GW)) return;
      const ddx = Math.abs(x1 - x0), ddy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
      let e = ddx + ddy;
      for (let n = 0; n < 5000; n++) {
        set(x0, y0);
        if (x0 === x1 && y0 === y1) break;
        const e2 = 2 * e;
        if (e2 >= ddy) { e += ddy; x0 += sx; }
        if (e2 <= ddx) { e += ddx; y0 += sy; }
      }
    };
    this._set = set; this._line = line;
    // grid
    if (S.fmt.grid && w.Xscl > 0 && w.Yscl > 0 && (w.Xmax - w.Xmin) / w.Xscl < 95 && (w.Ymax - w.Ymin) / w.Yscl < 63)
      for (let gx = Math.ceil(w.Xmin / w.Xscl) * w.Xscl; gx <= w.Xmax; gx += w.Xscl)
        for (let gy = Math.ceil(w.Ymin / w.Yscl) * w.Yscl; gy <= w.Ymax; gy += w.Yscl) set(X(gx), Y(gy));
    // axes + ticks
    if (S.fmt.axes) {
      const ay = Math.round(Y(0)), ax = Math.round(X(0));
      if (ay >= 0 && ay < GH) {
        for (let i = 0; i < GW; i++) set(i, ay);
        if (w.Xscl > 0 && (w.Xmax - w.Xmin) / w.Xscl <= 47)
          for (let k = Math.ceil(w.Xmin / w.Xscl); k * w.Xscl <= w.Xmax; k++) { set(X(k * w.Xscl), ay - 1); set(X(k * w.Xscl), ay + 1); }
      }
      if (ax >= 0 && ax < GW) {
        for (let j = 0; j < GH; j++) set(ax, j);
        if (w.Yscl > 0 && (w.Ymax - w.Ymin) / w.Yscl <= 31)
          for (let k = Math.ceil(w.Ymin / w.Yscl); k * w.Yscl <= w.Ymax; k++) { set(ax - 1, Y(k * w.Yscl)); set(ax + 1, Y(k * w.Yscl)); }
      }
    }
    // functions
    const step = Math.max(1, Math.min(8, Math.round(w.Xres) || 1));
    const plotF = (f, conn = S.mode.draw === 'CONNECTED') => {
      let pi = null, pj = null;
      for (let i = 0; i <= 94; i += step) {
        const v = f(w.Xmin + i * dx);
        if (!isFinite(v)) { pi = null; continue; }
        const j = Y(v);
        if (conn && pi !== null) {
          if (!((pj < -GH && j > 2 * GH) || (j < -GH && pj > 2 * GH))) line(pi, pj, i, j);
        } else set(i, j);
        pi = i; pj = j;
      }
    };
    this._plotF = plotF;
    for (let n = 0; n < 10; n++) {
      if (!S.Y[n].on || !S.Y[n].t.length) continue;
      const f = yFunc(YN[n]);
      if (f) plotF(f);
    }
    // stat plots
    if (window.drawPlots) drawPlots(set, line, X, Y);
    // DRAW menu items
    for (const d of S.draw) {
      try { this.drawItem(d, set, line, X, Y, plotF); } catch (e) { }
    }
  },
  drawItem(d, set, line, X, Y, plotF) {
    const { w, dx, dy } = this.win();
    const fnOf = ast => x => { LOCAL.push({ X: x }); try { const v = ev(ast); return isNum(v) ? v : NaN; } catch (e) { return NaN; } finally { LOCAL.pop(); } };
    switch (d.t) {
      case 'line': line(X(d.a), Y(d.b), X(d.c), Y(d.d)); break;
      case 'h': line(0, Y(d.v), 94, Y(d.v)); break;
      case 'v': line(X(d.v), 0, X(d.v), 62); break;
      case 'circle': {
        let pa = null;
        for (let k = 0; k <= 96; k++) {
          const t = k / 96 * 2 * Math.PI, p = [X(d.x + d.r * Math.cos(t)), Y(d.y + d.r * Math.sin(t))];
          if (pa) line(pa[0], pa[1], p[0], p[1]);
          pa = p;
        }
        break;
      }
      case 'fn': plotF(fnOf(d.ast)); break;
      case 'inv': {
        let p = null;
        // DrawInv plots x=f(y): sample over the x-range as the free variable
        const g = fnOf(d.ast); p = null;
        for (let i = 0; i <= 94; i++) {
          const t = w.Xmin + i * dx, v = g(t);
          if (!isFinite(v)) { p = null; continue; }
          const q = [X(v), Y(t)];
          if (p) line(p[0], p[1], q[0], q[1]);
          p = q;
        }
        break;
      }
      case 'tan': {
        const f = fnOf(d.ast); plotF(f);
        const y0 = f(d.x), m = M.nDeriv(f, d.x);
        if (isFinite(y0) && isFinite(m)) line(0, Y(y0 + m * (w.Xmin - d.x)), 94, Y(y0 + m * (w.Xmax - d.x)));
        break;
      }
      case 'shade': {
        const lo = fnOf(d.lo), hi = fnOf(d.hi);
        const a = d.a ?? w.Xmin, b = d.b ?? w.Xmax;
        for (let i = Math.max(0, Math.ceil(X(a))); i <= Math.min(94, Math.floor(X(b))); i++) {
          const x = w.Xmin + i * dx, l = lo(x), h = hi(x);
          if (!isFinite(l) || !isFinite(h) || h < l) continue;
          for (let j = Math.max(0, Math.round(Y(h))); j <= Math.min(62, Math.round(Y(l))); j++) if ((i + j) % 2 === 0) set(i, j);
        }
        break;
      }
    }
  },

  /* ---------- traceable items ---------- */
  traceables() {
    const out = [];
    for (let n = 0; n < 10; n++) if (S.Y[n].on && S.Y[n].t.length) out.push({ y: n });
    S.plots.forEach((p, k) => { if (p.on && S.lists[p.x] && S.lists[p.x].length && p.type < 2) out.push({ plot: k }); });
    return out;
  },
  startTrace(keepX) {
    const T = this.traceables();
    if (!T.length) { this.mode = 'free'; return; }
    this.mode = 'trace';
    if (this.ti >= T.length) this.ti = 0;
    if (!keepX) this.tx = this.xOf(47);
    this.pi = 0;
  },
  cur() { return this.traceables()[this.ti]; },
  tracePoint() {
    const t = this.cur();
    if (!t) return null;
    if (t.plot !== undefined) {
      const p = S.plots[t.plot], xs = S.lists[p.x], ys = S.lists[p.y] || [];
      this.pi = Math.max(0, Math.min(xs.length - 1, this.pi));
      return { x: xs[this.pi], y: ys[this.pi], label: 'P' + (t.plot + 1) + ':' + p.x + ',' + p.y };
    }
    let y;
    try { y = evalY(YN[t.y], this.tx); if (!isNum(y)) y = NaN; } catch (e) { y = NaN; }
    return { x: this.tx, y, label: YN[t.y].replace(/[₀-₉]/, c => '0123456789'['₀₁₂₃₄₅₆₇₈₉'.indexOf(c)]) + '=' + S.Y[t.y].t.join('') };
  },
  fOf(n) { return x => { const v = evalY(YN[n], x); return M.num(v); }; },
  pan(dir) {
    const { w } = this.win(), sh = (w.Xmax - w.Xmin) / 4 * dir;
    w.Xmin += sh; w.Xmax += sh; this.dirty = true;
  },
  recenter(x, y) {
    const { w } = this.win(), hx = (w.Xmax - w.Xmin) / 2, hy = (w.Ymax - w.Ymin) / 2;
    zSave();
    w.Xmin = x - hx; w.Xmax = x + hx;
    if (isFinite(y)) { w.Ymin = y - hy; w.Ymax = y + hy; }
    this.dirty = true;
  },

  /* ---------- render ---------- */
  render() {
    if (this.dirty) this.build();
    const B = this.buf;
    for (let j = 0; j < GH; j++) for (let i = 0; i < GW; i++) if (B[j * GW + i]) LCD.pix(i, j);
    for (const d of S.draw) if (d.t === 'text') LCD.small(d.c, d.r, d.s, false, true);
    if (this.shade) this.drawShade();
    if (S.fmt.label && S.fmt.axes) {
      const ay = Math.round(this.Y(0)), ax = Math.round(this.X(0));
      if (ay >= 0 && ay < GH) LCD.small(Math.min(90, 91), Math.max(0, Math.min(55, ay - 7)), 'x', false, false);
      if (ax >= 0 && ax < GW) LCD.small(Math.min(91, ax + 2), 0, 'y', false, false);
    }
    const xor = (i, j) => { if (i < 0 || j < 0 || i >= GW || j >= GH) return; LCD.pix(i, j, !B[j * GW + i]); };
    if (this.mode === 'trace' || (this.calc && this.calc.trace)) {
      const p = this.tracePoint();
      if (p) {
        const i = Math.round(this.X(p.x)), j = Math.round(this.Y(p.y));
        if (isFinite(j) && App.blink) for (const [a, b] of [[0, 0], [-1, -1], [1, 1], [-1, 1], [1, -1], [-2, -2], [2, 2], [-2, 2], [2, -2]]) xor(i + a, j + b);
        else if (isFinite(j)) for (const [a, b] of [[-2, -2], [2, 2], [-2, 2], [2, -2]]) xor(i + a, j + b);
        if (S.fmt.expr && !this.calc && !this.msg) LCD.small(0, 0, chars(p.label).slice(0, 23).join(''));
        this.bottom(p.x, p.y);
      }
    } else if (this.mode !== 'plain') {
      const i = this.cx, j = this.cy;
      for (const [a, b] of [[-2, 0], [-1, 0], [1, 0], [2, 0], [0, -2], [0, -1], [0, 1], [0, 2]]) xor(i + a, j + b);
      if (this.box && this.box.p1) {
        const [a, b] = this.box.p1;
        for (let x = Math.min(a, i); x <= Math.max(a, i); x++) { xor(x, b); xor(x, j); }
        for (let y = Math.min(b, j) + 1; y < Math.max(b, j); y++) { xor(a, y); xor(i, y); }
      }
      if (S.fmt.coord || this.box || this.mode.startsWith('zoom')) this.bottom(this.xOf(i), this.yOf(j));
    }
    if (this.calc) {
      if (this.calc.markers) for (const mx of this.calc.markers) {
        const i = Math.round(this.X(mx.x));
        for (let k = 0; k < 3; k++) xor(i + (mx.dir * k), k);
      }
      if (this.calc.prompt) LCD.small(0, 50, this.calc.prompt);
      if (this.calc.top) LCD.small(0, 0, chars(this.calc.top).slice(0, 23).join(''));
    }
    if (this.msg) LCD.small(0, 50, this.msg);
    if (this.xed) {
      LCD.fill(0, 56, 96, 8, false);
      const s = 'X=' + this.xed.t.join('');
      const w = LCD.small(0, 57, s);
      if (App.blink) LCD.fill(w / 1 + 0.5, 57, 3, 6);
    }
  },
  bottom(x, y) {
    if (this.xed) return;
    LCD.small(0, 57, 'X=' + fmtFit(x, 9));
    LCD.small(48, 57, 'Y=' + (isFinite(y) ? fmtFit(y, 9) : ''));
  },
  drawShade() {
    const { f, a, b } = this.shade;
    for (let i = Math.max(0, Math.ceil(this.X(Math.min(a, b)))); i <= Math.min(94, Math.floor(this.X(Math.max(a, b)))); i++) {
      const y = M.safe(f, this.xOf(i));
      if (!isFinite(y)) continue;
      const j0 = Math.round(this.Y(0)), j1 = Math.round(this.Y(y));
      for (let j = Math.max(0, Math.min(j0, j1)); j <= Math.min(62, Math.max(j0, j1)); j++) LCD.pix(i, j);
    }
  },

  /* ---------- keys ---------- */
  key(a) {
    if (this.xed) {
      if (a === '#ENTER') {
        const x = evalNum(this.xed.t); this.xed = null;
        const { w } = this.win();
        if (x < w.Xmin || x > w.Xmax) err('INVALID');
        this.tx = x; this.msg = null;
        if (this.calc) return this.calcEnter();
        return true;
      }
      if (a === '#CLEAR') { this.xed = null; return true; }
      if (this.xed.edit(a)) return true;
      return true;
    }
    const tracing = this.mode === 'trace' || (this.calc && this.calc.trace);
    if (tracing) {
      const t = this.cur();
      switch (a) {
        case '#LEFT': case '#RIGHT': {
          const d = a === '#LEFT' ? -1 : 1;
          this.msg = null;
          if (t && t.plot !== undefined) { this.pi += d; return true; }
          this.tx += d * this.win().dx * (S.win.Xres || 1);
          const i = this.X(this.tx);
          if (i < -0.5 || i > 94.5) this.pan(d);
          return true;
        }
        case '#UP': case '#DOWN': {
          if (this.calc && this.calc.lockFn) return true;
          const T = this.traceables();
          if (T.length) this.ti = (this.ti + (a === '#UP' ? -1 : 1) + T.length) % T.length;
          if (this.cur() && this.cur().plot !== undefined) this.pi = 0;
          this.msg = null;
          return true;
        }
        case '#ENTER':
          if (this.calc) return this.calcEnter();
          { const p = this.tracePoint(); if (p) this.recenter(p.x, p.y); }
          return true;
        case '#CLEAR':
          if (this.calc) { this.calc = null; this.shade = null; this.mode = 'trace'; return true; }
          App.show(Home); return true;
        case '#TRACE': this.calc = null; this.msg = null; this.startTrace(true); return true;
        case '#GRAPH': this.calc = null; this.msg = null; this.shade = null; this.mode = 'free'; return true;
      }
      if (/^[0-9.⁻]$/.test(a) && t && t.plot === undefined) { this.xed = new Line(); this.xed.ins(a); return true; }
      return false;
    }
    // free cursor / zoom box / zoom in-out
    if (this.mode === 'plain' && /^#(UP|DOWN|LEFT|RIGHT)$/.test(a)) this.mode = 'free';
    switch (a) {
      case '#LEFT': this.cx = Math.max(0, this.cx - 1); return true;
      case '#RIGHT': this.cx = Math.min(94, this.cx + 1); return true;
      case '#UP': this.cy = Math.max(0, this.cy - 1); return true;
      case '#DOWN': this.cy = Math.min(62, this.cy + 1); return true;
      case '#ENTER': return this.freeEnter();
      case '#CLEAR': if (this.mode !== 'free') { this.mode = 'free'; this.box = null; return true; } App.show(Home); return true;
      case '#GRAPH': this.mode = 'free'; this.box = null; return true;
    }
    return false;
  },
  freeEnter() {
    const { w } = this.win(), x = this.xOf(this.cx), y = this.yOf(this.cy);
    if (this.mode === 'zbox') {
      if (!this.box.p1) { this.box.p1 = [this.cx, this.cy]; return true; }
      const [a, b] = this.box.p1;
      if (a === this.cx || b === this.cy) return true;
      zSave();
      const x1 = this.xOf(a), y1 = this.yOf(b);
      w.Xmin = Math.min(x, x1); w.Xmax = Math.max(x, x1); w.Ymin = Math.min(y, y1); w.Ymax = Math.max(y, y1);
      this.box = null; this.mode = 'free'; this.cx = 47; this.cy = 31; this.dirty = true;
      return true;
    }
    if (this.mode === 'zoomin' || this.mode === 'zoomout') {
      const [fx, fy] = S.zfact || [4, 4];
      const k = this.mode === 'zoomin' ? 1 : -1;
      const hx = (w.Xmax - w.Xmin) / 2 / (k > 0 ? fx : 1 / fx), hy = (w.Ymax - w.Ymin) / 2 / (k > 0 ? fy : 1 / fy);
      zSave();
      w.Xmin = x - hx; w.Xmax = x + hx; w.Ymin = y - hy; w.Ymax = y + hy;
      this.cx = 47; this.cy = 31; this.dirty = true;
      return true;
    }
    return true;
  },

  /* ---------- CALC menu flows ---------- */
  startCalc(type) {
    this.open('trace');
    if (App.scr !== this) return;
    if (!this.traceables().some(t => t.y !== undefined)) { this.mode = 'free'; return; }
    if (this.cur().plot !== undefined) this.ti = 0;
    this.msg = null; this.shade = null;
    const C = this.calc = { type, step: 0, picks: [], trace: true, markers: [] };
    C.steps = {
      value: [],
      zero: ['Left Bound?', 'Right Bound?', 'Guess?'],
      minimum: ['Left Bound?', 'Right Bound?', 'Guess?'],
      maximum: ['Left Bound?', 'Right Bound?', 'Guess?'],
      intersect: ['First curve?', 'Second curve?', 'Guess?'],
      dydx: [''],
      integral: ['Lower Limit?', 'Upper Limit?'],
    }[type];
    if (type === 'value') { this.xed = new Line(); C.prompt = ''; return; }
    C.prompt = C.steps[0];
    C.top = this.tracePoint().label;
  },
  calcEnter() {
    const C = this.calc, t = this.cur();
    if (!C || !t || t.y === undefined) return true;
    const x = this.tx;
    if (C.type === 'value') {
      this.calc = null; this.mode = 'trace'; return true;
    }
    if (C.type === 'dydx') {
      const d = M.nDeriv(this.fOf(t.y), x);
      this.calc = null; this.mode = 'trace'; this.msg = 'dy/dx=' + fmtFit(d, 10);
      return true;
    }
    C.picks.push({ x, fn: t.y });
    if (C.type !== 'intersect' && C.step === 0) { C.markers.push({ x, dir: 1 }); C.lockFn = true; }
    if (C.type !== 'intersect' && C.step === 1) C.markers.push({ x, dir: -1 });
    C.step++;
    if (C.type === 'intersect' && C.step === 1) {
      const T = this.traceables(); let k = this.ti;
      for (let s = 1; s <= T.length; s++) { const c = (this.ti + s) % T.length; if (T[c].y !== undefined && c !== this.ti) { k = c; break; } }
      this.ti = k;
    }
    if (C.type === 'intersect' && C.step === 2) C.lockFn = true;
    if (C.step < C.steps.length) {
      C.prompt = C.steps[C.step];
      C.top = this.tracePoint().label;
      return true;
    }
    // finish
    const P = C.picks;
    let res, label;
    if (C.type === 'integral') {
      const f = this.fOf(P[0].fn), a = P[0].x, b = P[1].x;
      const v = M.integrate(f, a, b);
      this.shade = { f, a, b };
      this.calc = null; this.mode = 'plain';
      this.msg = '∫f(x)dx=' + fmtFit(v, 10);
      S.ans = v;
      return true;
    }
    if (C.type === 'intersect') {
      const f1 = this.fOf(P[0].fn), f2 = this.fOf(P[1].fn);
      res = M.solve(x => f1(x) - f2(x), P[2].x);
      this.ti = this.traceables().findIndex(q => q.y === P[0].fn);
      label = 'Intersection';
    } else {
      const lo = Math.min(P[0].x, P[1].x), hi = Math.max(P[0].x, P[1].x), g = P[2].x;
      if (g < lo || g > hi) err('BOUND');
      const f = this.fOf(P[0].fn);
      if (C.type === 'zero') {
        const sf = x => M.safe(f, x);
        if (sf(lo) * sf(hi) <= 0) res = M.brent(sf, lo, hi);
        else res = M.solve(f, g, lo, hi);
        label = 'Zero';
      } else {
        res = M.fmin(f, lo, hi, C.type === 'minimum' ? 1 : -1);
        label = C.type === 'minimum' ? 'Minimum' : 'Maximum';
      }
    }
    if (Math.abs(res) < 1e-12) res = 0;
    this.tx = res; S.ans = res;
    this.calc = null; this.mode = 'trace'; this.msg = label;
    return true;
  },
};

/* ---------------- zoom ---------------- */
function zSave() { S.zprev = Object.assign({}, S.win); }
function setWin(o) { zSave(); Object.assign(S.win, o); Graph.dirty = true; }
const Z = {
  ZStandard: () => setWin({ Xmin: -10, Xmax: 10, Xscl: 1, Ymin: -10, Ymax: 10, Yscl: 1 }),
  ZDecimal: () => setWin({ Xmin: -4.7, Xmax: 4.7, Xscl: 1, Ymin: -3.1, Ymax: 3.1, Yscl: 1 }),
  ZTrig: () => S.mode.angle === 'DEGREE'
    ? setWin({ Xmin: -352.5, Xmax: 352.5, Xscl: 90, Ymin: -4, Ymax: 4, Yscl: 1 })
    : setWin({ Xmin: -47 / 24 * Math.PI, Xmax: 47 / 24 * Math.PI, Xscl: Math.PI / 2, Ymin: -4, Ymax: 4, Yscl: 1 }),
  ZSquare: () => {
    const w = S.win, dx = (w.Xmax - w.Xmin) / 94, dy = (w.Ymax - w.Ymin) / 62;
    if (dx > dy) { const c = (w.Ymin + w.Ymax) / 2, h = dx * 31; setWin({ Ymin: c - h, Ymax: c + h }); }
    else { const c = (w.Xmin + w.Xmax) / 2, h = dy * 47; setWin({ Xmin: c - h, Xmax: c + h }); }
  },
  ZInteger: () => {
    const w = S.win, cx = Math.round((w.Xmin + w.Xmax) / 2), cy = Math.round((w.Ymin + w.Ymax) / 2);
    setWin({ Xmin: cx - 47, Xmax: cx + 47, Xscl: 10, Ymin: cy - 31, Ymax: cy + 31, Yscl: 10 });
  },
  ZoomStat: () => {
    const xs = [], ys = []; let hist = false;
    S.plots.forEach(p => {
      if (!p.on) return;
      const lx = S.lists[p.x] || [], ly = S.lists[p.y] || [];
      xs.push(...lx);
      if (p.type === 2) hist = true; else ys.push(...ly.slice(0, lx.length));
    });
    if (!xs.length) err('INVALID DIM');
    let x0 = Math.min(...xs), x1 = Math.max(...xs);
    if (hist) {
      const sc = Math.max(1, Math.ceil((x1 - x0 + 1) / 47));
      const bins = {}; xs.forEach(v => { const b = Math.floor((v - x0) / sc); bins[b] = (bins[b] || 0) + 1; });
      setWin({ Xmin: x0, Xmax: x1 + sc, Xscl: sc, Ymin: -Math.max(...Object.values(bins)) / 4, Ymax: Math.max(...Object.values(bins)) * 1.25, Yscl: 1 });
      return;
    }
    let y0 = Math.min(...ys), y1 = Math.max(...ys);
    if (x0 === x1) { x0 -= 1; x1 += 1; } if (y0 === y1) { y0 -= 1; y1 += 1; }
    const px = (x1 - x0) * 0.1, py = (y1 - y0) * 0.17;
    setWin({ Xmin: x0 - px, Xmax: x1 + px, Ymin: y0 - py, Ymax: y1 + py });
  },
  ZoomFit: () => {
    const w = S.win; let lo = Infinity, hi = -Infinity;
    for (let n = 0; n < 10; n++) {
      if (!S.Y[n].on || !S.Y[n].t.length) continue;
      const f = yFunc(YN[n]); if (!f) continue;
      for (let i = 0; i <= 94; i++) { const v = f(w.Xmin + i * (w.Xmax - w.Xmin) / 94); if (isFinite(v)) { lo = Math.min(lo, v); hi = Math.max(hi, v); } }
    }
    if (!isFinite(lo)) return;
    if (lo === hi) { lo -= 1; hi += 1; }
    setWin({ Ymin: lo, Ymax: hi });
  },
  ZPrevious: () => { if (S.zprev) { const p = S.zprev; zSave(); Object.assign(S.win, p); Graph.dirty = true; } },
  ZoomSto: () => { S.zsto = Object.assign({}, S.win); },
  ZoomRcl: () => { if (S.zsto) setWin(S.zsto); },
};
for (const k in Z) cmd(k, () => { Z[k](); return 'GRAPH'; });

const zoomItem = (l, f) => ({ l, fn: () => { f(); Graph.open(); } });
MENUS.ZOOM = [
  ['ZOOM', [
    { l: 'ZBox', fn: () => { Graph.open(); Graph.mode = 'zbox'; Graph.box = {}; } },
    { l: 'Zoom In', fn: () => { Graph.open(); Graph.mode = 'zoomin'; } },
    { l: 'Zoom Out', fn: () => { Graph.open(); Graph.mode = 'zoomout'; } },
    zoomItem('ZDecimal', Z.ZDecimal), zoomItem('ZSquare', Z.ZSquare), zoomItem('ZStandard', Z.ZStandard),
    zoomItem('ZTrig', Z.ZTrig), zoomItem('ZInteger', Z.ZInteger), zoomItem('ZoomStat', Z.ZoomStat), zoomItem('ZoomFit', Z.ZoomFit),
  ]],
  ['MEMORY', [
    zoomItem('ZPrevious', Z.ZPrevious),
    { l: 'ZoomSto', fn: () => { Z.ZoomSto(); App.show(Home); Home.printLeft('ZoomSto'); Home.printRight('Done'); } },
    zoomItem('ZoomRcl', Z.ZoomRcl),
    { l: 'SetFactors...', fn: () => App.show(new Form([{ type: 'title', text: 'ZOOM FACTORS' },
      { type: 'num', label: 'XFact', get: () => (S.zfact || [4, 4])[0], set: v => { if (v < 1) err('DOMAIN'); S.zfact = [v, (S.zfact || [4, 4])[1]]; } },
      { type: 'num', label: 'YFact', get: () => (S.zfact || [4, 4])[1], set: v => { if (v < 1) err('DOMAIN'); S.zfact = [(S.zfact || [4, 4])[0], v]; } }])) },
  ]],
];
MENUS.CALC = [['CALCULATE', [
  { l: 'value', fn: () => Graph.startCalc('value') },
  { l: 'zero', fn: () => Graph.startCalc('zero') },
  { l: 'minimum', fn: () => Graph.startCalc('minimum') },
  { l: 'maximum', fn: () => Graph.startCalc('maximum') },
  { l: 'intersect', fn: () => Graph.startCalc('intersect') },
  { l: 'dy/dx', fn: () => Graph.startCalc('dydx') },
  { l: '∫f(x)dx', fn: () => Graph.startCalc('integral') },
]]];

/* ---------------- DRAW commands ---------------- */
const drawCmd = (name, f) => cmd(name, args => { f(args); Graph.dirty = true; return 'GRAPH'; });
cmd('ClrDraw', () => { S.draw = []; Graph.dirty = true; return 'Done'; });
drawCmd('Line(', a => { const [x1, y1, x2, y2] = evArgs(a).map(M.num); S.draw.push({ t: 'line', a: x1, b: y1, c: x2, d: y2 }); });
drawCmd('Horizontal ', a => S.draw.push({ t: 'h', v: M.num(ev(a[0])) }));
drawCmd('Vertical ', a => S.draw.push({ t: 'v', v: M.num(ev(a[0])) }));
drawCmd('Circle(', a => { const [x, y, r] = evArgs(a).map(M.num); S.draw.push({ t: 'circle', x, y, r }); });
drawCmd('DrawF ', a => { if (!a[0]) err('ARGUMENT'); S.draw.push({ t: 'fn', ast: a[0] }); });
drawCmd('DrawInv ', a => { if (!a[0]) err('ARGUMENT'); S.draw.push({ t: 'inv', ast: a[0] }); });
drawCmd('Tangent(', a => { if (a.length < 2) err('ARGUMENT'); S.draw.push({ t: 'tan', ast: a[0], x: M.num(ev(a[1])) }); });
drawCmd('Shade(', a => {
  if (a.length < 2) err('ARGUMENT');
  S.draw.push({ t: 'shade', lo: a[0], hi: a[1], a: a[2] ? M.num(ev(a[2])) : undefined, b: a[3] ? M.num(ev(a[3])) : undefined });
});
drawCmd('Text(', a => {
  const v = evArgs(a); if (v.length < 3) err('ARGUMENT');
  S.draw.push({ t: 'text', r: M.num(v[0]), c: M.num(v[1]), s: isStr(v[2]) ? v[2] : fmtVal(v[2]) });
});
cmd('DispGraph', () => { Graph.validate(); return 'GRAPH'; });
cmd('DispTable', () => 'TABLE');

/* ---------------- Y= editor ---------------- */
const YEdit = {
  sel: 0, onEq: false, top: 0, pIdx: 0, eds: [],
  ed(i) {
    if (!this.eds[i] || this.eds[i]._src !== S.Y[i].t) { const l = new Line(S.Y[i].t); l.c = l.t.length; l._src = S.Y[i].t; this.eds[i] = l; }
    return this.eds[i];
  },
  sync(i) { const l = this.eds[i]; S.Y[i].t = l.t.slice(); l._src = S.Y[i].t; Graph.dirty = true; },
  focus(i, pos) { this.sel = i; this.onEq = false; const l = this.ed(i); l.c = pos !== undefined ? Math.min(pos, l.t.length) : l.t.length; },
  enter() { if (this.sel >= 0) { const l = this.ed(this.sel); if (l.c > l.t.length) l.c = l.t.length; } },
  prefix(i) { return '\\' + YN[i] + '='; },
  render() {
    // plots row
    ['Plot1', 'Plot2', 'Plot3'].forEach((p, k) => {
      const here = this.sel < 0 && this.pIdx === k;
      LCD.small(k * 26 + 2, 0, p, S.plots[k].on !== (here && !App.blink));
    });
    if (this.sel >= 0) {
      if (this.sel < this.top) this.top = this.sel;
      for (;;) {
        let r = 1;
        for (let i = this.top; i <= this.sel; i++) r += rowsFor(this.prefix(i), this.ed(i), i === this.sel);
        if (r <= 8 || this.top === this.sel) break;
        this.top++;
      }
    }
    let r = 1;
    for (let i = this.top; i < 10 && r < 8; i++) {
      const active = i === this.sel && !this.onEq;
      const used = drawWrapped(r, this.prefix(i), this.ed(i), active);
      const eqHere = i === this.sel && this.onEq;
      LCD.cell(r, 3, '=', (S.Y[i].on && S.Y[i].t.length > 0) !== (eqHere && !App.blink));
      r += used;
    }
  },
  key(a) {
    if (this.sel < 0) {
      if (a === '#LEFT') { this.pIdx = Math.max(0, this.pIdx - 1); return true; }
      if (a === '#RIGHT') { this.pIdx = Math.min(2, this.pIdx + 1); return true; }
      if (a === '#ENTER') { S.plots[this.pIdx].on = !S.plots[this.pIdx].on; Graph.dirty = true; return true; }
      if (a === '#DOWN') { this.sel = 0; this.top = 0; return true; }
      if (a === '#UP') return true;
      return a.startsWith('#') ? false : true;
    }
    const l = this.ed(this.sel);
    switch (a) {
      case '#UP': if (this.sel === 0) this.sel = -1; else { this.sel--; this.focus(this.sel); } this.onEq = false; App.insert = false; return true;
      case '#DOWN': case '#ENTER':
        if (this.onEq && a === '#ENTER') { S.Y[this.sel].on = !S.Y[this.sel].on; Graph.dirty = true; return true; }
        if (this.sel < 9) { this.sel++; this.focus(this.sel); } this.onEq = false; App.insert = false; return true;
      case '#LEFT': if (this.onEq) return true; if (l.c === 0) { this.onEq = true; return true; } l.c--; App.insert = false; return true;
      case '#RIGHT': if (this.onEq) { this.onEq = false; l.c = 0; return true; } if (l.c < l.t.length) l.c++; App.insert = false; return true;
      case '#CLEAR': l.clear(); this.onEq = false; this.sync(this.sel); return true;
      case '#DEL': if (this.onEq) return true; l.del(); this.sync(this.sel); return true;
      case '#BOL': l.c = 0; this.onEq = false; return true;
      case '#EOL': l.c = l.t.length; this.onEq = false; return true;
    }
    if (!a.startsWith('#')) { this.ins(a); return true; }
    return false;
  },
  ins(tok) {
    if (this.sel < 0) return;
    this.onEq = false;
    const l = this.ed(this.sel);
    if (this.rcl) { this.rcl = false; l.recall(tok); }
    else l.ins(tok);
    this.sync(this.sel);
  },
};

/* ---------------- WINDOW / FORMAT / TBLSET ---------------- */
function windowScreen() {
  const num = k => ({ type: 'num', label: k, get: () => S.win[k], set: v => { setSpecial(k, v); } });
  return new Form([{ type: 'title', text: 'WINDOW' }, ...WINVARS.map(num)], { onChange: () => Graph.dirty = true });
}
function formatScreen() {
  const o = (opts, key, invert) => ({
    type: 'opt', opts,
    get: () => (S.fmt[key] ? 0 : 1) ^ (invert ? 1 : 0),
    set: i => { S.fmt[key] = invert ? i === 1 : i === 0; Graph.dirty = true; },
  });
  return new Form([
    { type: 'opt', opts: ['RectGC'], get: () => 0, set: () => { } },
    o(['CoordOn', 'CoordOff'], 'coord'),
    o(['GridOff', 'GridOn'], 'grid', true),
    o(['AxesOn', 'AxesOff'], 'axes'),
    o(['LabelOff', 'LabelOn'], 'label', true),
    o(['ExprOn', 'ExprOff'], 'expr'),
  ]);
}
function tblsetScreen() {
  return new Form([
    { type: 'title', text: 'TABLE SETUP' },
    { type: 'num', label: 'TblStart', get: () => S.tbl.start, set: v => S.tbl.start = v },
    { type: 'num', label: 'ΔTbl', get: () => S.tbl.step, set: v => { if (v === 0) err('DOMAIN'); S.tbl.step = v; } },
    { type: 'opt', label: 'Indpnt:', opts: ['Auto', 'Ask'], get: () => S.tbl.ask ? 1 : 0, set: i => S.tbl.ask = !!i },
    { type: 'opt', label: 'Depend:', opts: ['Auto', 'Ask'], get: () => 0, set: () => { } },
  ]);
}

/* ---------------- TABLE ---------------- */
const Table = {
  start: 0, row: 0, col: 0, cOff: 0, xs: null,
  enter() {
    this.start = S.tbl.start; this.row = 0; this.col = Math.min(this.col, 1); this.cOff = 0;
    this.xs = S.tbl.ask ? (this.xs || []) : null;
  },
  funcs() { const o = []; for (let n = 0; n < 10; n++) if (S.Y[n].on && S.Y[n].t.length) o.push(n); return o; },
  xAt(r) { return this.xs ? this.xs[r] : +(this.start + r * S.tbl.step).toPrecision(13); },
  yAt(n, x) { if (x === undefined) return ''; try { const v = evalY(YN[n], x); return isNum(v) ? v : NaN; } catch (e) { return NaN; } },
  cellText(v) { return v === '' ? '' : Number.isNaN(v) ? 'ERROR' : fmtFit(v, 6); },
  render() {
    const F = this.funcs(), cols = [null, ...F.slice(this.cOff, this.cOff + 2)];
    const W = 32;
    cols.forEach((n, k) => {
      const head = n === null ? 'X' : YN[n].replace(/[₀-₉]/, c => '0123456789'['₀₁₂₃₄₅₆₇₈₉'.indexOf(c)]);
      LCD.textPx(k * W + (W - clen(head) * 5) / 2, 0, head);
    });
    for (let r = 0; r < 6; r++) {
      const x = this.xAt(r);
      cols.forEach((n, k) => {
        const v = n === null ? (x === undefined ? '' : x) : this.yAt(n, x);
        const s = this.cellText(v);
        const ci = n === null ? 0 : this.cOff + k;
        const inv = this.row === r && this.col === ci;
        if (inv) LCD.fill(k * W + 1, (r + 1) * 8, W - 2, 8);
        LCD.textPx(k * W + W - 1 - clen(s) * 5, r + 1, s, inv);
      });
    }
    for (let k = 1; k < 3; k++) for (let y = 0; y < 56; y++) LCD.pix(k * W - 1, y);
    for (let x = 0; x < 96; x++) LCD.pix(x, 7);
    // bottom
    const x = this.xAt(this.row);
    let label, val;
    if (this.col === 0) { label = 'X='; val = x === undefined ? '' : fmtNum(x); }
    else {
      const n = F[this.col - 1];
      label = YN[n].replace(/[₀-₉]/, c => '0123456789'['₀₁₂₃₄₅₆₇₈₉'.indexOf(c)]) + '=';
      const v = this.yAt(n, x); val = v === '' ? '' : Number.isNaN(v) ? 'ERROR' : fmtNum(v);
    }
    if (this.ed) drawWrapped(7, 'X=', this.ed, true);
    else LCD.text(7, 0, chars(label + val).slice(0, 16).join(''));
  },
  key(a) {
    const F = this.funcs();
    if (this.ed) {
      if (a === '#ENTER') { const v = evalNum(this.ed.t); this.xs[this.row] = v; this.ed = null; return true; }
      if (a === '#CLEAR') { this.ed = null; return true; }
      return this.ed.edit(a) || true;
    }
    switch (a) {
      case '#UP': if (this.row > 0) this.row--; else if (!this.xs) this.start -= S.tbl.step; return true;
      case '#DOWN': if (this.row < 5) this.row++; else if (!this.xs) this.start += S.tbl.step; return true;
      case '#LEFT': if (this.col > 0) this.col--; if (this.col > 0 && this.col - 1 < this.cOff) this.cOff = this.col - 1; return true;
      case '#RIGHT': if (this.col < F.length) this.col++; if (this.col - 1 > this.cOff + 1) this.cOff = this.col - 2; return true;
      case '#CLEAR': App.show(Home); return true;
      case '#DEL': if (this.xs && this.col === 0) { this.xs.splice(this.row, 1); } return true;
    }
    if (this.xs && this.col === 0 && !a.startsWith('#')) { this.ed = new Line(); this.ed.ins(a); return true; }
    return false;
  },
};

/* table text helper: large glyphs at a 5px advance, positioned by LCD pixel x */
LCD.textPx = function (px, row, s, inv = false) {
  const cs = chars(s), P = this.P;
  for (let i = 0; i < cs.length; i++)
    this.glyph((px + i * 5 + 2.5) * P, row * 8 * P + 4 * P + 2, cs[i], inv ? this.bg : this.ink, 38, 1.0);
};
