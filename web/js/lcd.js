'use strict';
/* ===== 96x64 LCD emulation on a canvas (6 device px per LCD pixel) ===== */

const LCD = {
  W: 96, H: 64, P: 6, ROWS: 8, COLS: 16,
  bg: '#b7c0a6',
  init(canvas) {
    this.c = canvas;
    this.x = canvas.getContext('2d');
    this.setContrast(S.contrast || 0);
  },
  setContrast(k) {
    // k in -4..4 : darker/lighter ink
    const base = [26, 32, 24], t = (k + 4) / 8;
    const mix = (a, b) => Math.round(a + (b - a) * (1 - t) * 0.75);
    this.ink = `rgb(${mix(base[0], 150)},${mix(base[1], 160)},${mix(base[2], 140)})`;
    if (k >= 4) this.ink = '#0c0f0b';
  },
  clear() {
    const x = this.x;
    x.fillStyle = this.bg;
    x.fillRect(0, 0, this.c.width, this.c.height);
  },
  pix(px, py, on = true) {
    if (px < 0 || py < 0 || px >= this.W || py >= this.H) return;
    const P = this.P;
    this.x.fillStyle = on ? this.ink : this.bg;
    this.x.fillRect(px * P, py * P, P - 0.6, P - 0.6);
  },
  fill(px, py, w, h, on = true) {
    const P = this.P;
    this.x.fillStyle = on ? this.ink : this.bg;
    this.x.fillRect(px * P, py * P, w * P, h * P);
  },
  line(x0, y0, x1, y1, on = true) {
    x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
    const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    let e = dx + dy, n = 0;
    for (;;) {
      this.pix(x0, y0, on);
      if ((x0 === x1 && y0 === y1) || ++n > 400) break;
      const e2 = 2 * e;
      if (e2 >= dy) { e += dy; x0 += sx; }
      if (e2 <= dx) { e += dx; y0 += sy; }
    }
  },
  glyph(cx, cy, ch, color, size, stretch) {
    const x = this.x;
    x.save();
    x.translate(cx, cy);
    x.scale(stretch, 1);
    x.fillStyle = color;
    x.font = `700 ${size}px "Lucida Console", Consolas, "Cascadia Mono", "Segoe UI Symbol", monospace`;
    x.textAlign = 'center';
    x.textBaseline = 'middle';
    x.fillText(ch, 0, 0);
    x.restore();
  },
  /* character cell (row 0-7, col 0-15) */
  cell(row, col, ch, inv = false) {
    if (row < 0 || row >= this.ROWS || col < 0 || col >= this.COLS) return;
    const P = this.P, w = 6 * P, h = 8 * P, X = col * w, Y = row * h;
    this.x.fillStyle = inv ? this.ink : this.bg;
    this.x.fillRect(X, Y, w, h);
    if (ch && ch !== ' ') this.glyph(X + w / 2, Y + h / 2 + 2, ch, inv ? this.bg : this.ink, 40, 1.25);
  },
  text(row, col, s, inv = false) {
    const cs = chars(s);
    for (let i = 0; i < cs.length; i++) this.cell(row, col + i, cs[i], inv);
    return cs.length;
  },
  right(row, s, inv = false) {
    let cs = chars(s);
    if (cs.length > 16) cs = cs.slice(0, 15).concat('…');
    for (let i = 0; i < cs.length; i++) this.cell(row, 16 - cs.length + i, cs[i], inv);
  },
  /* cursor overlay in a cell */
  cursor(row, col, under) {
    if (!App.blink) { this.cell(row, col, under || ' '); return; }
    const P = this.P, w = 6 * P, h = 8 * P, X = col * w, Y = row * h;
    if (App.insert && !App.second && !App.alpha && !App.cursorNoIns) {
      this.cell(row, col, under || ' ');
      this.x.fillStyle = this.ink;
      this.x.fillRect(X, Y + h - P, w - P, P);
      return;
    }
    this.x.fillStyle = this.ink;
    this.x.fillRect(X, Y, w - P, h - P);
    const sym = App.second ? '↑' : App.alpha ? (App.lower ? 'a' : 'A') : '';
    if (sym) this.glyph(X + w / 2 - 2, Y + h / 2, sym, this.bg, 36, 1.1);
  },
  /* small font text at LCD pixel coordinates, 4px advance, ~6px tall */
  small(px, py, s, inv = false, bgFill = true) {
    const P = this.P, cs = chars(s), adv = 4 * P;
    if (bgFill) {
      this.x.fillStyle = inv ? this.ink : this.bg;
      this.x.fillRect(px * P, py * P, cs.length * adv + P, 7 * P);
    }
    for (let i = 0; i < cs.length; i++)
      this.glyph(px * P + i * adv + adv / 2 + P / 2, py * P + 3.6 * P, cs[i], inv ? this.bg : this.ink, 32, 0.95);
    return cs.length * 4;
  },
  smallWidth(s) { return chars(s).length * 4; },
  /* tiny "busy" indicator at top-right */
  busy(phase) {
    for (let i = 0; i < 4; i++) this.pix(91 + i, 0, ((i + phase) % 4) < 2);
  },
};
