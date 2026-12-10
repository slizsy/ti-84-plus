'use strict';
/* ===== App shell, line editor, generic screens (menu, form, error, output) ===== */

const App = {
  scr: null, on: true, second: false, alpha: false, alphaLock: false, lower: false,
  insert: false, blink: true, lastKey: 0, prog: null, busyPhase: 0,

  init() {
    loadState();
    LCD.init(document.getElementById('lcd'));
    this.show(Home);
    setInterval(() => { this.blink = !this.blink; if (this.on) this.render(); }, 480);
    setInterval(saveState, 4000);
    addEventListener('beforeunload', saveState);
  },
  show(s) {
    this.scr = s;
    if (s.enter) s.enter();
    this.render();
  },
  render() {
    if (!this.on) { LCD.clear(); return; }
    LCD.clear();
    try { this.scr.render(); } catch (e) { console.error(e); }
    if (this.prog && this.prog.running) LCD.busy(this.busyPhase = (this.busyPhase + 1) % 4);
    if (window.Keys) Keys.sync();
  },

  /* resolve a physical key through 2nd / alpha */
  press(id) {
    const K = KEYMAP[id];
    if (!K) return;
    if (this.prog && this.prog.running) this.lastKey = K.code || 0;
    if (!this.on) {
      if (id === 'on') { this.on = true; this.second = false; this.show(Home); }
      return;
    }
    if (id === '2nd') { this.second = !this.second; this.blink = true; this.render(); return; }
    if (id === 'alpha') {
      if (this.second) { this.second = false; this.alpha = true; this.alphaLock = true; }
      else if (this.alpha) { this.alpha = false; this.alphaLock = false; }
      else this.alpha = true;
      this.blink = true; this.render(); return;
    }
    let a;
    if (this.second) { a = K.s || K.m; this.second = false; }
    else if (this.alpha && K.a) { a = K.a; if (!this.alphaLock) this.alpha = false; }
    else { a = K.m; if (this.alpha && !this.alphaLock && !id.match(/^(up|down|left|right)$/)) this.alpha = false; }
    if (a === '#ENTER' || a === '#CLEAR' || a === '#QUIT') { if (!(this.scr && this.scr.keepAlpha)) { this.alpha = false; this.alphaLock = false; } }
    this.blink = true;
    this.act(a);
  },

  act(a) {
    const P = this.prog;
    if (P && P.running && !P.wait) { if (a === '#ON') P.brk = true; return; }
    if (P && P.wait === 'pause') {
      if (a === '#ENTER') P.resume();
      else if (a === '#ON') { P.brk = true; P.resume(); }
      return;
    }
    if (P && P.wait === 'input' && a === '#ON') { P.brk = true; P.resume(); return; }
    try {
      const s = this.scr;
      if (s.key && s.key(a)) { this.render(); return; }
      this.global(a);
    } catch (e) { this.error(e); return; }
    this.render();
  },

  global(a) {
    switch (a) {
      case '#OFF': saveState(); this.on = false; this.prog = null; return;
      case '#ON': return;
      case '#QUIT': this.show(Home); return;
      case '#INS': this.insert = !this.insert; return;
      case '#CONTRAST+': S.contrast = Math.min(4, (S.contrast || 0) + 1); LCD.setContrast(S.contrast); return;
      case '#CONTRAST-': S.contrast = Math.max(-4, (S.contrast || 0) - 1); LCD.setContrast(S.contrast); return;
      case '#MODE': this.show(modeScreen()); return;
      case '#Y=': this.show(YEdit); return;
      case '#WINDOW': this.show(windowScreen()); return;
      case '#TBLSET': this.show(tblsetScreen()); return;
      case '#FORMAT': this.show(formatScreen()); return;
      case '#GRAPH': Graph.open(); return;
      case '#TRACE': Graph.open('trace'); return;
      case '#TABLE': this.show(Table); return;
      case '#ZOOM': this.show(new Menu(MENUS.ZOOM, Graph)); return;
      case '#CALC': this.show(new Menu(MENUS.CALC, Graph)); return;
      case '#STATPLOT': this.show(new Menu(MENUS.STATPLOT, Home)); return;
      case '#STAT': this.openMenu('STAT'); return;
      case '#LIST': case '#MATH': case '#TEST': case '#ANGLE': case '#DRAW': case '#DISTR':
      case '#VARS': case '#MATRIX': case '#PRGM': case '#APPS': case '#MEM': case '#LINK':
        this.openMenu(a.slice(1)); return;
      case '#CATALOG': this.openMenu('CATALOG'); return;
      case '#RCL': { const t = this.insTarget(); if (t) { if (t !== this.scr) this.show(t); t.rcl = true; } return; }
      case '#ENTRY': case '#SOLVE': case '#ENTER':
        if (this.scr !== Home) return;
        return;
      case '#CLEAR': this.show(Home); return;
    }
    if (!a.startsWith('#')) {
      // a token typed on a screen without an editor: go home and type it there
      const t = this.insTarget();
      if (t) { if (t !== this.scr) this.show(t); t.ins(a); }
    }
  },
  insTarget() {
    const s = this.scr;
    if (s.ins && !s.isMenu) return s;
    if (s.isMenu && s.parent && s.parent.ins) return s.parent;
    if (s === Graph || s === Table || !s.ins) return Home;
    return Home;
  },
  openMenu(name) {
    const parent = this.insTarget();
    this.show(new Menu(MENUS[name], parent, name));
  },
  error(e, gotoFn, back) {
    if (!(e instanceof CalcErr)) {
      console.error(e);
      e = new CalcErr(e instanceof RangeError ? 'MEMORY' : 'SYNTAX');
    }
    this.insert = false;
    this.show(new ErrScr(e, gotoFn, back));
  },
};

/* ---------------- line editor ---------------- */
class Line {
  constructor(t = []) { this.t = t.slice(); this.c = this.t.length; }
  set(t, atStart) { this.t = t.slice(); this.c = atStart ? 0 : this.t.length; }
  get empty() { return this.t.length === 0; }
  ins(tok) {
    if (App.insert || this.c >= this.t.length) this.t.splice(this.c, 0, tok);
    else this.t[this.c] = tok;
    this.c++;
  }
  insMany(arr) { for (const t of arr) this.ins(t); }
  del() {
    if (this.c < this.t.length) this.t.splice(this.c, 1);
    else if (this.c > 0) { this.t.pop(); this.c--; }
  }
  clear() { this.t = []; this.c = 0; }
  cells() {
    const cs = []; let cur = -1;
    this.t.forEach((tok, i) => { if (i === this.c) cur = cs.length; for (const ch of chars(tok)) cs.push(ch); });
    if (cur < 0) cur = cs.length;
    return { cs, cur };
  }
  /* common editing keys; returns true if handled */
  edit(a) {
    switch (a) {
      case '#LEFT': if (this.c > 0) this.c--; App.insert = false; return true;
      case '#RIGHT': if (this.c < this.t.length) this.c++; App.insert = false; return true;
      case '#BOL': this.c = 0; return true;
      case '#EOL': this.c = this.t.length; return true;
      case '#DEL': this.del(); return true;
    }
    if (!a.startsWith('#')) { this.ins(a); return true; }
    return false;
  }
  /* recall (RCL) a variable's contents into the line */
  recall(tok) {
    let toks = null;
    try {
      if (YN.includes(tok)) toks = S.Y[YN.indexOf(tok)].t.slice();
      else if (VARNAMES.has(tok)) toks = chars(fmtNum(getVar(tok), 10, true));
      else if (LISTS.includes(tok)) toks = ['{'].concat(...(S.lists[tok] || []).map((v, i) => (i ? [','] : []).concat(chars(fmtNum(v, 10, true))))).concat('}');
      else if (SPECIAL.has(tok)) toks = chars(fmtNum(getSpecial(tok), 10, true));
      else if (MATS.includes(tok)) {
        const m = S.mats[tok]; if (!m) err('UNDEFINED');
        toks = ['['];
        m.r.forEach(r => { toks.push('['); r.forEach((v, j) => { if (j) toks.push(','); toks.push(...chars(fmtNum(v, 10, true))); }); toks.push(']'); });
        toks.push(']');
      }
    } catch (e) { throw e; }
    if (toks) this.insMany(toks);
    return !!toks;
  }
}

/* draw prefix + line wrapped across 16-col rows starting at `row`; returns rows used */
function drawWrapped(row, prefix, line, active, minRows = 1) {
  const pre = chars(prefix);
  const { cs, cur } = line ? line.cells() : { cs: [], cur: 0 };
  const all = pre.concat(cs), ci = pre.length + cur;
  const total = Math.max(all.length + (active && ci >= all.length ? 1 : 0), 1);
  const rows = Math.max(minRows, Math.ceil(total / 16));
  for (let i = 0; i < all.length; i++) LCD.cell(row + Math.floor(i / 16), i % 16, all[i]);
  if (active) LCD.cursor(row + Math.floor(ci / 16), ci % 16, all[ci]);
  return rows;
}
function rowsFor(prefix, line, active) {
  const n = clen(prefix) + line.cells().cs.length + (active ? 1 : 0);
  return Math.max(1, Math.ceil(n / 16));
}

/* ---------------- menu screen ---------------- */
class Menu {
  constructor(def, parent, name) {
    this.tabs = typeof def === 'function' ? def(parent) : def;
    this.ti = 0; this.sel = 0; this.top = 0; this.parent = parent; this.isMenu = true; this.name = name;
    this.catalog = name === 'CATALOG';
    if (this.catalog) { this.prevAlpha = App.alpha; App.alpha = true; App.alphaLock = true; }
  }
  get items() { return this.tabs[this.ti][1].map(it => typeof it === 'string' ? { l: it, t: it } : it); }
  keyChar(i) { return i < 9 ? String(i + 1) : i === 9 ? '0' : String.fromCharCode(65 + i - 10); }
  render() {
    let col = 0;
    this.tabs.forEach((tab, i) => { if (tab[0] && col < 16) col += LCD.text(0, col, tab[0], i === this.ti && (this.tabs.length > 1 || tab.inv !== false)) + 1; });
    const items = this.items, vis = 7;
    if (this.sel < this.top) this.top = this.sel;
    if (this.sel >= this.top + vis) this.top = this.sel - vis + 1;
    for (let r = 0; r < vis; r++) {
      const i = this.top + r;
      if (i >= items.length) break;
      const it = items[i];
      if (this.catalog) {
        if (i === this.sel) LCD.cell(r + 1, 0, '▶');
        LCD.text(r + 1, 1, it.l.slice(0, 15));
        continue;
      }
      LCD.text(r + 1, 0, this.keyChar(i), i === this.sel);
      let sep = ':';
      if (r === vis - 1 && i < items.length - 1) sep = '↓';
      if (r === 0 && i > 0) sep = '↑';
      LCD.cell(r + 1, 1, sep, i === this.sel);
      const lab = chars(typeof it.l === 'function' ? it.l() : it.l).slice(0, 14).join('');
      LCD.text(r + 1, 2, lab);
    }
  }
  key(a) {
    const items = this.items, n = items.length;
    switch (a) {
      case '#UP': this.sel = (this.sel - 1 + n) % n; return true;
      case '#DOWN': this.sel = (this.sel + 1) % n; return true;
      case '#LEFT': if (this.tabs.length > 1) { this.ti = (this.ti - 1 + this.tabs.length) % this.tabs.length; this.sel = this.top = 0; } return true;
      case '#RIGHT': if (this.tabs.length > 1) { this.ti = (this.ti + 1) % this.tabs.length; this.sel = this.top = 0; } return true;
      case '#ENTER': this.exitCatalog(); this.choose(items[this.sel]); return true;
      case '#CLEAR': this.exitCatalog(); App.show(this.parent && this.parent !== Graph ? this.parent : Home); return true;
      case '#QUIT': this.exitCatalog(); return false;
      case '#BOL': case '#EOL': return true;
    }
    if (a.startsWith('#')) { this.exitCatalog(); return false; }
    if (this.catalog) {
      const L = a.toUpperCase();
      const i = items.findIndex(it => it.l.replace(/^[^A-Za-zθ]+/, '').toUpperCase().startsWith(L));
      if (i >= 0) { this.sel = i; this.top = i; }
      return true;
    }
    for (let i = 0; i < n; i++) if (this.keyChar(i) === a) { this.choose(items[i]); return true; }
    return true;
  }
  exitCatalog() { if (this.catalog) { App.alpha = false; App.alphaLock = false; } }
  choose(it) {
    if (!it) return;
    if (it.sub) { App.show(new Menu(MENUS[it.sub], this.parent, it.sub)); return; }
    if (it.fn) { it.fn(this.parent); return; }
    const p = this.parent || Home;
    App.show(p);
    if (p.ins) p.ins(it.t);
  }
}

/* ---------------- settings form (MODE, WINDOW, FORMAT, TBLSET, plot setup) ---------------- */
class Form {
  constructor(rows, opts = {}) {
    this.rows = rows; this.opts = opts;
    this.r = rows.findIndex(r => r.type !== 'title');
    this.o = 0; this.ed = null; this.top = 0;
    const cur = this.rows[this.r];
    if (cur && cur.type === 'opt') this.o = cur.get();
  }
  layout(row) {
    let col = row.label ? clen(row.label) : 0;
    return row.opts.map((o, i) => {
      const p = col;
      col += clen(o) + (row.tight && i > 0 ? 0 : 1);
      return p;
    });
  }
  render() {
    const vis = this.rows.length > 8 ? 8 : this.rows.length;
    if (this.r < this.top) this.top = this.r;
    if (this.r >= this.top + vis) this.top = this.r - vis + 1;
    for (let k = 0; k < vis; k++) {
      const i = this.top + k, row = this.rows[i];
      if (!row) break;
      if (row.type === 'title') { LCD.text(k, 0, row.text, row.inv); continue; }
      if (row.type === 'num') {
        const active = i === this.r;
        if (active && this.ed) drawWrapped(k, row.label + '=', this.ed, true);
        else {
          const val = fmtNum(row.get(), 10, true);
          LCD.text(k, 0, row.label + '=');
          const c0 = clen(row.label) + 1;
          LCD.text(k, c0, val);
          if (active) LCD.cursor(k, c0, chars(val)[0]);
        }
        continue;
      }
      if (row.type === 'opt') {
        if (row.label) LCD.text(k, 0, row.label);
        const pos = this.layout(row), cur = row.get();
        row.opts.forEach((o, j) => {
          const here = i === this.r && j === this.o;
          const inv = (j === cur) !== (here && !App.blink);
          LCD.text(k, pos[j], o, inv);
        });
      }
    }
  }
  move(d) {
    let r = this.r;
    do { r += d; } while (r >= 0 && r < this.rows.length && this.rows[r].type === 'title');
    if (r < 0 || r >= this.rows.length) return;
    this.r = r;
    const row = this.rows[r];
    this.o = row.type === 'opt' ? Math.min(row.get(), row.opts.length - 1) : 0;
  }
  commit() {
    if (!this.ed) return true;
    const row = this.rows[this.r];
    if (this.ed.empty) { this.ed = null; return true; }
    const v = evalNum(this.ed.t);
    row.set(v);
    this.ed = null;
    if (this.opts.onChange) this.opts.onChange();
    return true;
  }
  key(a) {
    const row = this.rows[this.r];
    if (!row) return false;
    try {
      if (a === '#UP' || a === '#DOWN' || (a === '#ENTER' && row.type === 'num')) {
        this.commit();
        this.move(a === '#UP' ? -1 : 1);
        return true;
      }
    } catch (e) {
      const ed = this.ed; this.ed = null;
      App.error(e, () => { App.show(this); this.ed = ed; }, () => App.show(this));
      return true;
    }
    if (row.type === 'opt') {
      if (a === '#LEFT') { this.o = Math.max(0, this.o - 1); return true; }
      if (a === '#RIGHT') { this.o = Math.min(row.opts.length - 1, this.o + 1); return true; }
      if (a === '#ENTER') { row.set(this.o); if (this.opts.onChange) this.opts.onChange(); return true; }
      return a === '#DEL' || a === '#BOL' || a === '#EOL' || !a.startsWith('#');
    }
    if (row.type === 'num') {
      if (a === '#CLEAR') { this.ed = new Line(); return true; }
      if (this.ed) { if (this.ed.edit(a)) return true; }
      else if (a === '#DEL') { this.ed = new Line(chars(fmtNum(row.get(), 10, true))); this.ed.c = 0; this.ed.del(); return true; }
      else if (!a.startsWith('#')) { this.ed = new Line(); this.ed.ins(a); return true; }
      else if (a === '#LEFT' || a === '#RIGHT') { this.ed = new Line(chars(fmtNum(row.get(), 10, true))); if (a === '#LEFT') this.ed.c = 0; return true; }
    }
    if (a === '#QUIT' || a.startsWith('#')) { try { this.commit(); } catch (e) { this.ed = null; } }
    return false;
  }
  ins(t) { this.key(t); }
}

/* ---------------- error screen ---------------- */
class ErrScr {
  constructor(e, gotoFn, back) { this.e = e; this.gotoFn = gotoFn; this.back = back; this.sel = 0; }
  render() {
    LCD.text(0, 0, 'ERR:' + this.e.type);
    LCD.text(1, 0, '1', this.sel === 0); LCD.text(1, 1, ':', this.sel === 0); LCD.text(1, 2, 'Quit');
    if (this.gotoFn) { LCD.text(2, 0, '2', this.sel === 1); LCD.text(2, 1, ':', this.sel === 1); LCD.text(2, 2, 'Goto'); }
  }
  key(a) {
    const n = this.gotoFn ? 2 : 1;
    if (a === '#UP' || a === '#DOWN') { this.sel = (this.sel + 1) % n; return true; }
    let pick = -1;
    if (a === '#ENTER') pick = this.sel;
    if (a === '1') pick = 0;
    if (a === '2' && this.gotoFn) pick = 1;
    if (a === '#CLEAR' || a === '#QUIT') pick = 0;
    if (pick === 0) { if (this.back) this.back(); else App.show(Home); return true; }
    if (pick === 1) { this.gotoFn(); return true; }
    return true;
  }
}

/* ---------------- scrolling output (stat results etc.) ---------------- */
class OutputScr {
  constructor(lines) { this.lines = lines; this.top = 0; }
  render() {
    for (let r = 0; r < 8; r++) {
      const s = this.lines[this.top + r];
      if (s === undefined) break;
      LCD.text(r, 0, chars(s).slice(0, 16).join(''));
    }
    if (this.top + 8 < this.lines.length) LCD.cell(7, 15, '↓');
    if (this.top > 0) LCD.cell(0, 15, '↑');
  }
  key(a) {
    if (a === '#DOWN') { if (this.top + 8 < this.lines.length) this.top++; return true; }
    if (a === '#UP') { if (this.top > 0) this.top--; return true; }
    if (a === '#ENTER' || a === '#CLEAR') { App.show(Home); return true; }
    App.show(Home);
    return false;
  }
}
