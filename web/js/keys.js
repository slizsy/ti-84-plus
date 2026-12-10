'use strict';
/* ===== Keypad: layout, labels, 2nd/alpha maps, mouse + PC keyboard input ===== */

// id: [label, main, second, alpha, getKey code, class, 2nd label, alpha label]
const KEYDEFS = {
  'y=': ['Y=', '#Y=', '#STATPLOT', null, 11, 'f', 'STAT PLOT', 'F1'],
  window: ['WINDOW', '#WINDOW', '#TBLSET', null, 12, 'f', 'TBLSET', 'F2'],
  zoom: ['ZOOM', '#ZOOM', '#FORMAT', null, 13, 'f', 'FORMAT', 'F3'],
  trace: ['TRACE', '#TRACE', '#CALC', null, 14, 'f', 'CALC', 'F4'],
  graph: ['GRAPH', '#GRAPH', '#TABLE', null, 15, 'f', 'TABLE', 'F5'],
  '2nd': ['2ND', null, null, null, 21, 'second left'],
  mode: ['MODE', '#MODE', '#QUIT', null, 22, 'sm', 'QUIT'],
  del: ['DEL', '#DEL', '#INS', null, 23, 'sm', 'INS'],
  alpha: ['ALPHA', null, null, null, 31, 'alpha left sm', 'A-LOCK'],
  xt: ['X,T,θ,n', 'X', '#LINK', null, 32, 'sm', 'LINK'],
  stat: ['STAT', '#STAT', '#LIST', null, 33, 'sm', 'LIST'],
  math: ['MATH', '#MATH', '#TEST', 'A', 41, 'left sm', 'TEST', 'A'],
  apps: ['APPS', '#APPS', '#ANGLE', 'B', 42, 'sm', 'ANGLE', 'B'],
  prgm: ['PRGM', '#PRGM', '#DRAW', 'C', 43, 'sm', 'DRAW', 'C'],
  vars: ['VARS', '#VARS', '#DISTR', null, 44, 'sm', 'DISTR'],
  clear: ['CLEAR', '#CLEAR', null, null, 45, 'sm'],
  inv: ['x⁻¹', '⁻¹', '#MATRIX', 'D', 51, 'left', 'MATRIX', 'D'],
  sin: ['SIN', 'sin(', 'sin⁻¹(', 'E', 52, 'sm', 'SIN⁻¹', 'E'],
  cos: ['COS', 'cos(', 'cos⁻¹(', 'F', 53, 'sm', 'COS⁻¹', 'F'],
  tan: ['TAN', 'tan(', 'tan⁻¹(', 'G', 54, 'sm', 'TAN⁻¹', 'G'],
  pow: ['^', '^', 'π', 'H', 55, '', 'π', 'H'],
  sq: ['x²', '²', '√(', 'I', 61, 'left', '√', 'I'],
  comma: [',', ',', 'ᴇ', 'J', 62, '', 'EE', 'J'],
  lp: ['(', '(', '{', 'K', 63, '', '{', 'K'],
  rp: [')', ')', '}', 'L', 64, '', '}', 'L'],
  div: ['÷', '/', 'e', 'M', 65, 'op', 'e', 'M'],
  log: ['LOG', 'log(', '10^(', 'N', 71, 'left sm', '10ˣ', 'N'],
  7: ['7', '7', 'u', 'O', 72, 'num', 'u', 'O'],
  8: ['8', '8', 'v', 'P', 73, 'num', 'v', 'P'],
  9: ['9', '9', 'w', 'Q', 74, 'num', 'w', 'Q'],
  mul: ['×', '*', '[', 'R', 75, 'op', '[', 'R'],
  ln: ['LN', 'ln(', 'e^(', 'S', 81, 'left sm', 'eˣ', 'S'],
  4: ['4', '4', 'L₄', 'T', 82, 'num', 'L4', 'T'],
  5: ['5', '5', 'L₅', 'U', 83, 'num', 'L5', 'U'],
  6: ['6', '6', 'L₆', 'V', 84, 'num', 'L6', 'V'],
  sub: ['−', '-', ']', 'W', 85, 'op', ']', 'W'],
  sto: ['STO▸', '→', '#RCL', 'X', 91, 'left sm', 'RCL', 'X'],
  1: ['1', '1', 'L₁', 'Y', 92, 'num', 'L1', 'Y'],
  2: ['2', '2', 'L₂', 'Z', 93, 'num', 'L2', 'Z'],
  3: ['3', '3', 'L₃', 'θ', 94, 'num', 'L3', 'θ'],
  add: ['+', '+', '#MEM', '"', 95, 'op', 'MEM', '"'],
  on: ['ON', '#ON', '#OFF', null, 0, 'left sm', 'OFF'],
  0: ['0', '0', '#CATALOG', ' ', 102, 'num', 'CATALOG', '␣'],
  dot: ['.', '.', 'i', ':', 103, 'num', 'i', ':'],
  neg: ['(−)', '⁻', 'Ans', '?', 104, 'num', 'ANS', '?'],
  enter: ['ENTER', '#ENTER', '#ENTRY', '#SOLVE', 105, 'op enter', 'ENTRY', 'SOLVE'],
  up: ['', '#UP', '#CONTRAST+', null, 25],
  down: ['', '#DOWN', '#CONTRAST-', null, 34],
  left: ['', '#LEFT', '#BOL', null, 24],
  right: ['', '#RIGHT', '#EOL', null, 26],
};
const KEYMAP = {};
for (const id in KEYDEFS) {
  const [label, m, s, a, code, cls, l2, la] = KEYDEFS[id];
  KEYMAP[id] = { label, m, s, a, code, cls: cls || '', l2: l2 || '', la: la || '' };
}
// the 'i' token is not supported in real mode
KEYMAP.dot.s = 'i';

const LAYOUT = [
  ['2nd', 'mode', 'del', null, null],
  ['alpha', 'xt', 'stat', null, null],
  ['math', 'apps', 'prgm', 'vars', 'clear'],
  ['inv', 'sin', 'cos', 'tan', 'pow'],
  ['sq', 'comma', 'lp', 'rp', 'div'],
  ['log', '7', '8', '9', 'mul'],
  ['ln', '4', '5', '6', 'sub'],
  ['sto', '1', '2', '3', 'add'],
  ['on', '0', 'dot', 'neg', 'enter'],
];

const Keys = {
  els: {},
  build() {
    const fk = document.getElementById('fkeys');
    for (const id of ['y=', 'window', 'zoom', 'trace', 'graph']) {
      const K = KEYMAP[id];
      const d = document.createElement('div'); d.className = 'fk';
      d.innerHTML = `<div class="lbl">${K.l2}<b>${K.la}</b></div>`;
      const b = document.createElement('button'); b.textContent = K.label;
      this.wire(b, id); d.appendChild(b); fk.appendChild(d);
    }
    const kp = document.getElementById('keypad');
    for (const row of LAYOUT) for (const id of row) {
      const d = document.createElement('div'); d.className = 'k';
      if (!id) { kp.appendChild(d); continue; }
      const K = KEYMAP[id];
      const lbl = document.createElement('div');
      lbl.className = 'lbl' + (K.l2 && K.la ? '' : ' solo');
      if (K.l2) lbl.innerHTML += `<span class="s">${K.l2}</span>`;
      if (K.la) lbl.innerHTML += `<span class="a">${K.la}</span>`;
      if (id === 'alpha') lbl.innerHTML = `<span class="s">A-LOCK</span>`;
      const b = document.createElement('button');
      b.className = 'key ' + K.cls;
      b.textContent = K.label;
      this.wire(b, id);
      d.appendChild(lbl); d.appendChild(b); kp.appendChild(d);
    }
    const dp = document.createElement('div'); dp.id = 'dpad';
    dp.innerHTML = '<div class="ring"></div><div class="hub"></div>';
    for (const id of ['up', 'down', 'left', 'right']) {
      const b = document.createElement('button'); b.className = id; this.wire(b, id); dp.appendChild(b);
    }
    kp.appendChild(dp);
  },
  wire(el, id) {
    this.els[id] = el;
    let rep = null;
    const stop = () => { clearTimeout(rep); clearInterval(rep); rep = null; el.classList.remove('down'); };
    el.addEventListener('pointerdown', e => {
      e.preventDefault();
      el.classList.add('down');
      App.press(id);
      if (/^(up|down|left|right|del)$/.test(id) || /^[0-9]$/.test(id)) {
        rep = setTimeout(() => { rep = setInterval(() => App.press(id), 70); }, 450);
      }
    });
    el.addEventListener('pointerup', stop);
    el.addEventListener('pointerleave', stop);
    el.addEventListener('contextmenu', e => e.preventDefault());
  },
  flash(id) {
    const el = this.els[id]; if (!el) return;
    el.classList.add('down'); setTimeout(() => el.classList.remove('down'), 90);
  },
  sync() {
    if (this.els['2nd']) this.els['2nd'].classList.toggle('lit', App.second);
    if (this.els.alpha) this.els.alpha.classList.toggle('lit', App.alpha);
  },
};

/* ---------- PC keyboard ---------- */
const PCKEYS = {
  Enter: 'enter', Backspace: 'del', Delete: 'del', Escape: 'clear',
  ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right',
  '+': 'add', '-': 'sub', '*': 'mul', '/': 'div', '^': 'pow', '(': 'lp', ')': 'rp', ',': 'comma', '.': 'dot',
  F1: 'y=', F2: 'window', F3: 'zoom', F4: 'trace', F5: 'graph',
  '0': '0', '1': '1', '2': '2', '3': '3', '4': '4', '5': '5', '6': '6', '7': '7', '8': '8', '9': '9',
};
const PCTOKENS = { '=': '=', '<': '<', '>': '>', '{': '{', '}': '}', '[': '[', ']': ']', '"': '"', ':': ':', '!': '!', '%': '%', '~': '⁻', ' ': ' ', '?': '?' };
addEventListener('keydown', e => {
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  const k = e.key;
  let id = PCKEYS[k];
  if (k === 'Tab') { id = '2nd'; }
  if (k === 'Home') { e.preventDefault(); App.act('#QUIT'); return; }
  if (k === 'Insert') { App.act('#INS'); return; }
  if (k === 'PageUp' || k === 'PageDown') { e.preventDefault(); App.act(k === 'PageUp' ? '#CONTRAST+' : '#CONTRAST-'); return; }
  if (id) {
    e.preventDefault();
    if (App.alpha && !App.second && /^[0-9.]$/.test(k)) { App.alpha = false; App.alphaLock = false; }
    Keys.flash(id); App.press(id); return;
  }
  if (/^[a-zA-Z]$/.test(k) && App.on) {
    e.preventDefault();
    if (App.prog && App.prog.running && !App.prog.wait) return;
    App.second = false;
    App.act(k.toUpperCase()); return;
  }
  if (PCTOKENS[k] && App.on) { e.preventDefault(); App.second = false; App.act(PCTOKENS[k]); }
});

/* ---------- fit calculator to window ---------- */
function fit() {
  const c = document.getElementById('calc');
  const s = Math.min(innerWidth / 392, innerHeight / 892);
  c.style.transform = `scale(${s})`;
  c.style.marginTop = (innerHeight - 880 * s) / 2 + 'px';
}
addEventListener('resize', fit);

Keys.build();
fit();
App.init();
