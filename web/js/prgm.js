'use strict';
/* ===== Programs: name prompt, editor, async interpreter ===== */

for (const k of ['If ', 'Then', 'Else', 'End', 'For(', 'While ', 'Repeat ', 'Lbl ', 'Goto ', 'Stop', 'Return', 'Pause ', 'Input ', 'Prompt '])
  CMDS[k] = { run: () => err('INVALID') };

class NamePrompt {
  constructor() { this.line = new Line(); App.alpha = true; App.alphaLock = true; this.keepAlpha = true; }
  render() {
    LCD.text(0, 0, 'PROGRAM');
    drawWrapped(1, 'Name=', this.line, true);
  }
  key(a) {
    if (a === '#ENTER') {
      const name = this.line.t.join('');
      App.alpha = App.alphaLock = false;
      if (!name) { App.show(Home); return true; }
      if (!S.progs[name]) S.progs[name] = [[]];
      saveState();
      App.show(PrgmEdit.open(name));
      return true;
    }
    if (a === '#DEL') { this.line.del(); return true; }
    if (a === '#LEFT' || a === '#RIGHT') return true;
    if (a === '#CLEAR' || a === '#QUIT') { App.alpha = App.alphaLock = false; App.show(Home); return true; }
    if (!a.startsWith('#')) {
      const ok = /^[A-Zθ]$/.test(a) || (/^[0-9]$/.test(a) && this.line.t.length > 0);
      if (ok && this.line.t.length < 8) this.line.ins(a);
      return true;
    }
    return true;
  }
}

const PrgmEdit = {
  isPrgmEditor: true, name: '', lines: [], cur: 0, top: 0,
  open(n, line, pos) {
    this.name = n;
    this.lines = (S.progs[n] || [[]]).map(t => { const l = new Line(t); l.c = 0; return l; });
    if (!this.lines.length) this.lines = [new Line()];
    this.cur = Math.min(line || 0, this.lines.length - 1); this.top = 0;
    if (pos !== undefined) this.lines[this.cur].c = Math.min(pos, this.lines[this.cur].t.length);
    return this;
  },
  save() { S.progs[this.name] = this.lines.map(l => l.t.slice()); },
  render() {
    LCD.text(0, 0, 'PROGRAM:' + this.name);
    if (this.cur < this.top) this.top = this.cur;
    for (;;) {
      let r = 1;
      for (let i = this.top; i <= this.cur; i++) r += rowsFor(':', this.lines[i], i === this.cur);
      if (r <= 8 || this.top === this.cur) break;
      this.top++;
    }
    let r = 1;
    for (let i = this.top; i < this.lines.length && r < 8; i++) r += drawWrapped(r, ':', this.lines[i], i === this.cur);
  },
  key(a) {
    const l = this.lines[this.cur];
    switch (a) {
      case '#UP': if (this.cur > 0) { const c = l.c; this.cur--; this.lines[this.cur].c = Math.min(c, this.lines[this.cur].t.length); } App.insert = false; return true;
      case '#DOWN': if (this.cur < this.lines.length - 1) { const c = l.c; this.cur++; this.lines[this.cur].c = Math.min(c, this.lines[this.cur].t.length); } App.insert = false; return true;
      case '#ENTER':
        if (App.insert || this.cur === this.lines.length - 1) { this.lines.splice(this.cur + 1, 0, new Line()); }
        this.cur++; this.lines[this.cur].c = 0; this.save(); return true;
      case '#DEL':
        if (l.empty && this.lines.length > 1) { this.lines.splice(this.cur, 1); if (this.cur >= this.lines.length) this.cur--; }
        else l.del();
        this.save(); return true;
      case '#CLEAR': l.clear(); this.save(); return true;
      case '#QUIT': this.save(); saveState(); return false;
    }
    if (!a.startsWith('#')) { this.ins(a); return true; }
    if (l.edit(a)) return true;
    return false;
  },
  ins(t) {
    const l = this.lines[this.cur];
    if (this.rcl) { this.rcl = false; l.recall(t); } else l.ins(t);
    this.save();
  },
};

/* ---------- interpreter ---------- */
const sleep = ms => new Promise(r => setTimeout(r, ms));
const truthy = v => M.num(v) !== 0;

function splitArgs(toks) {
  const out = [[]]; let d = 0, q = false;
  for (const t of toks) {
    if (t === '"') q = !q;
    if (!q) {
      if (t === '(' || t === '{' || t === '[' || (t.length > 1 && t.endsWith('('))) d++;
      else if (t === ')' || t === '}' || t === ']') { d--; if (d < 0) { d = 0; continue; } }
      else if (t === ',' && d === 0) { out.push([]); continue; }
    }
    out[out.length - 1].push(t);
  }
  return out.filter((a, i) => a.length || i < out.length - 1);
}
function storeTo(varToks, val) {
  const p = new Parser(varToks);
  const t = p.target();
  if (!p.end()) p.fail();
  store(t, val);
}

const Prgm = {
  runFromHome(name) {
    if (!S.progs[name]) { App.error(new CalcErr('UNDEFINED')); return; }
    const P = App.prog = {
      running: true, wait: null, brk: false, resolve: null,
      resume(v) { const r = this.resolve; this.resolve = null; this.wait = null; if (r) r(v); },
    };
    this.lastVal = undefined;
    App.render();
    this.exec(name, 0).then(() => {
      App.prog = null;
      if (App.scr === Home) {
        if (this.lastVal !== undefined && !isStr(this.lastVal)) Home.printValue(this.lastVal);
        else Home.printRight('Done');
      }
      App.render();
    }).catch(e => {
      App.prog = null;
      Home.prompt = '';
      if (e && e.stop) { App.render(); return; }
      if (!(e instanceof CalcErr)) { console.error(e); e = new CalcErr('SYNTAX'); }
      const pn = e.prog;
      App.error(e, pn !== undefined ? () => App.show(PrgmEdit.open(pn, e.line, e.pos)) : null);
    });
  },
  wait(kind) {
    const P = App.prog;
    P.wait = kind;
    App.render();
    return new Promise(r => P.resolve = r);
  },
  async input(prompt) {
    App.show(Home);
    Home.prompt = prompt;
    Home.line.clear();
    for (;;) {
      const toks = await this.wait('input');
      Home.prompt = '';
      if (App.prog.brk) err('BREAK');
      try { return evalTokens(toks); }
      catch (e) { throw e; }
    }
  },
  async exec(name, depth) {
    if (depth > 30) err('MEMORY');
    const src = S.progs[name];
    if (!src) err('UNDEFINED');
    const st = [];
    src.forEach((toks, li) => splitStmts(toks).forEach(s => st.push({ t: s, li })));
    const findEnd = from => {
      let d = 0, els = -1;
      for (let i = from; i < st.length; i++) {
        const h = st[i].t[0];
        if (h === 'If ' && st[i + 1] && st[i + 1].t[0] === 'Then') { d++; i++; continue; }
        if (h === 'For(' || h === 'While ' || h === 'Repeat ') d++;
        else if (h === 'Else' && d === 0 && els < 0) els = i;
        else if (h === 'End') { if (d === 0) return { end: i, els }; d--; }
      }
      err('SYNTAX');
    };
    let pc = 0, n = 0;
    const stack = [];
    const P = App.prog;
    while (pc < st.length) {
      if (P.brk) err('BREAK');
      if (++n % 60 === 0) { App.render(); await sleep(0); }
      const cur = st[pc], t = cur.t, h = t[0];
      try {
        switch (h) {
          case undefined: pc++; continue;
          case 'If ': {
            const c = truthy(evalTokens(t.slice(1)));
            const nx = st[pc + 1];
            if (nx && nx.t[0] === 'Then') {
              const { end, els } = findEnd(pc + 2);
              if (c) { stack.push({ k: 'if', end }); pc += 2; }
              else if (els >= 0) { stack.push({ k: 'if', end }); pc = els + 1; }
              else pc = end + 1;
            } else pc += c ? 1 : 2;
            continue;
          }
          case 'Then': pc++; continue;
          case 'Else': {
            const top = stack.pop();
            if (!top || top.k !== 'if') err('SYNTAX');
            pc = top.end + 1; continue;
          }
          case 'End': {
            const top = stack[stack.length - 1];
            if (!top) err('SYNTAX');
            if (top.k === 'if') { stack.pop(); pc++; }
            else if (top.k === 'for') {
              const v = getVar(top.v) + top.step; S.vars[top.v] = v;
              if (top.step > 0 ? v <= top.to : v >= top.to) pc = top.body; else { stack.pop(); pc++; }
            } else if (top.k === 'while') { stack.pop(); pc = top.start; }
            else if (top.k === 'repeat') { if (truthy(evalTokens(top.cond))) { stack.pop(); pc++; } else pc = top.body; }
            continue;
          }
          case 'For(': {
            const a = splitArgs(t.slice(1));
            if (a.length < 3 || a[0].length !== 1 || !VARNAMES.has(a[0][0])) err('SYNTAX');
            const v = a[0][0], b = evalNum(a[1]), e = evalNum(a[2]), s = a[3] ? evalNum(a[3]) : 1;
            if (s === 0) err('INCREMENT');
            S.vars[v] = b;
            const { end } = findEnd(pc + 1);
            if (s > 0 ? b <= e : b >= e) { stack.push({ k: 'for', v, to: e, step: s, body: pc + 1 }); pc++; }
            else pc = end + 1;
            continue;
          }
          case 'While ': {
            const c = truthy(evalTokens(t.slice(1)));
            const { end } = findEnd(pc + 1);
            if (c) { stack.push({ k: 'while', start: pc }); pc++; } else pc = end + 1;
            continue;
          }
          case 'Repeat ': stack.push({ k: 'repeat', cond: t.slice(1), body: pc + 1 }); pc++; continue;
          case 'Lbl ': pc++; continue;
          case 'Goto ': {
            const lab = t.slice(1).join('');
            const i = st.findIndex(s => s.t[0] === 'Lbl ' && s.t.slice(1).join('') === lab);
            if (i < 0) err('LABEL');
            pc = i + 1; continue;
          }
          case 'Stop': throw { stop: true };
          case 'Return': return;
          case 'Pause ': {
            if (t.length > 1) { if (App.scr !== Home) App.show(Home); Home.printValue(evalTokens(t.slice(1))); }
            await this.wait('pause');
            if (P.brk) err('BREAK');
            pc++; continue;
          }
          case 'Input ': {
            const rest = t.slice(1);
            if (!rest.length) { App.show(Graph); await this.wait('pause'); pc++; continue; }
            const parts = splitArgs(rest);
            let prompt = '?', vt = parts[0];
            if (parts.length === 2) { const pv = evalTokens(parts[0]); prompt = isStr(pv) ? pv : fmtVal(pv); vt = parts[1]; }
            storeTo(vt, await this.input(prompt));
            pc++; continue;
          }
          case 'Prompt ': {
            for (const vt of splitArgs(t.slice(1))) storeTo(vt, await this.input(vt.join('') + '=?'));
            pc++; continue;
          }
          case 'DispGraph': Graph.validate(); App.show(Graph); Graph.mode = 'plain'; pc++; continue;
          case 'DispTable': App.show(Table); pc++; continue;
        }
        if (h.startsWith('prgm')) { await this.exec(h.slice(4), depth + 1); pc++; continue; }
        if (h === 'Disp ' || h === 'Output(' || h === 'ClrHome') { if (App.scr !== Home) App.show(Home); }
        if (h === 'Disp ' && t.length === 1) { pc++; continue; }
        const r = runStmt(t);
        if (r.v === 'GRAPH') { App.show(Graph); Graph.mode = 'plain'; }
        this.lastVal = r.cmd ? undefined : r.v;
        pc++;
      } catch (e) {
        if (e instanceof CalcErr && e.prog === undefined) { e.prog = name; e.line = cur.li; e.pos = undefined; }
        throw e;
      }
    }
  },
};
