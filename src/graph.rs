//! Graph screen, trace, CALC, ZOOM, DRAW rendering, Y= editor, WINDOW/FORMAT/TBLSET, TABLE.
use crate::calc::*;
use crate::home::opt_row;
use crate::mathlib as m;
use crate::parser::*;
use crate::state::{DrawItem, Win};
use crate::value::*;

const GW: i32 = 95;
const GH: i32 = 63;

#[derive(Clone, PartialEq, Debug)]
pub enum GMode { Free, Plain, Trace, ZBox(Option<(i32, i32)>), ZoomIn, ZoomOut }
#[derive(Clone, Copy, PartialEq)]
pub enum Tr { Y(usize), Plot(usize) }

pub struct CalcSt { kind: &'static str, step: usize, picks: Vec<(f64, usize)>, markers: Vec<(f64, i32)>, steps: Vec<&'static str>, prompt: String, lock_fn: bool }

pub struct Graph {
    pub dirty: bool, pub buf: Vec<u8>, pub mode: GMode, pub cx: i32, pub cy: i32, pub ti: usize, pub tx: f64, pub pi: usize,
    pub calc: Option<CalcSt>, pub msg: Option<String>, pub xed: Option<Line>, pub shade: Option<(usize, f64, f64)>,
}
impl Graph {
    pub fn new() -> Graph {
        Graph { dirty: true, buf: vec![0; (GW * GH) as usize], mode: GMode::Free, cx: 47, cy: 31, ti: 0, tx: 0.0, pi: 0, calc: None, msg: None, xed: None, shade: None }
    }
}
pub fn yname(i: usize) -> String { format!("Y{}", (i + 1) % 10) }

impl Calc {
    fn gx(&self, x: f64) -> f64 { (x - self.st.win.xmin) / self.st.win.dx() }
    fn gy(&self, y: f64) -> f64 { (self.st.win.ymax - y) / self.st.win.dy() }
    fn x_of(&self, i: i32) -> f64 { self.st.win.xmin + i as f64 * self.st.win.dx() }
    fn y_of(&self, j: i32) -> f64 { self.st.win.ymax - j as f64 * self.st.win.dy() }

    pub fn graph_validate(&mut self) -> R<()> {
        let w = &self.st.win;
        if !(w.xmin < w.xmax) || !(w.ymin < w.ymax) { return e("WINDOW RANGE"); }
        for n in 0..10 {
            if self.st.y[n].on && !self.st.y[n].t.is_empty() {
                if let Err(mut err) = self.yast(n) { err.y_index = Some(n); return Err(err); }
            }
        }
        Ok(())
    }
    pub fn graph_open(&mut self, mode: Option<&str>) {
        if let Err(err) = self.graph_validate() { self.error(err, None, None); return; }
        let g = &mut self.graph;
        g.calc = None; g.msg = None; g.xed = None; g.shade = None;
        if mode == Some("trace") { self.start_trace(false); } else { self.graph.mode = GMode::Plain; }
        self.show(Screen::Graph);
    }

    /* ---------- rasterize ---------- */
    fn bset(buf: &mut [u8], i: f64, j: f64) {
        let (i, j) = (i.round() as i32, j.round() as i32);
        if i >= 0 && i < GW && j >= 0 && j < GH { buf[(j * GW + i) as usize] = 1; }
    }
    fn bline(buf: &mut [u8], x0: f64, y0: f64, x1: f64, y1: f64) {
        let cl = |v: f64| v.clamp(-2000.0, 2000.0).round() as i32;
        let (mut x0, mut y0, x1, y1) = (cl(x0), cl(y0), cl(x1), cl(y1));
        if (y0 < 0 && y1 < 0) || (y0 >= GH && y1 >= GH) || (x0 < 0 && x1 < 0) || (x0 >= GW && x1 >= GW) { return; }
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        for _ in 0..5000 {
            Self::bset(buf, x0 as f64, y0 as f64);
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }
    /// plot y=f(x) across the window into buf
    fn plot_fn(&mut self, buf: &mut [u8], f: &mut dyn FnMut(&mut Calc, f64) -> f64) {
        let w = self.st.win.clone();
        let step = (w.xres.round() as i32).clamp(1, 8);
        let conn = !self.st.dot;
        let mut prev: Option<(f64, f64)> = None;
        let mut i = 0;
        while i <= 94 {
            let v = f(self, w.xmin + i as f64 * w.dx());
            if !v.is_finite() { prev = None; i += step; continue; }
            let j = (w.ymax - v) / w.dy();
            match prev {
                Some((pi, pj)) if conn => {
                    let gh = GH as f64;
                    if !((pj < -gh && j > 2.0 * gh) || (j < -gh && pj > 2.0 * gh)) { Self::bline(buf, pi, pj, i as f64, j); }
                }
                _ => Self::bset(buf, i as f64, j),
            }
            prev = Some((i as f64, j));
            i += step;
        }
    }
    fn graph_build(&mut self) {
        let mut buf = vec![0u8; (GW * GH) as usize];
        self.graph.dirty = false;
        let w = self.st.win.clone();
        if !(w.xmin < w.xmax && w.ymin < w.ymax) { self.graph.buf = buf; return; }
        let gx = |x: f64| (x - w.xmin) / w.dx();
        let gy = |y: f64| (w.ymax - y) / w.dy();
        if self.st.grid && w.xscl > 0.0 && w.yscl > 0.0 && (w.xmax - w.xmin) / w.xscl < 95.0 && (w.ymax - w.ymin) / w.yscl < 63.0 {
            let mut x = (w.xmin / w.xscl).ceil() * w.xscl;
            while x <= w.xmax {
                let mut y = (w.ymin / w.yscl).ceil() * w.yscl;
                while y <= w.ymax { Self::bset(&mut buf, gx(x), gy(y)); y += w.yscl; }
                x += w.xscl;
            }
        }
        if self.st.axes {
            let (ay, ax) = (gy(0.0).round(), gx(0.0).round());
            if ay >= 0.0 && ay < GH as f64 {
                for i in 0..GW { Self::bset(&mut buf, i as f64, ay); }
                if w.xscl > 0.0 && (w.xmax - w.xmin) / w.xscl <= 47.0 {
                    let mut k = (w.xmin / w.xscl).ceil();
                    while k * w.xscl <= w.xmax { let px = gx(k * w.xscl); Self::bset(&mut buf, px, ay - 1.0); Self::bset(&mut buf, px, ay + 1.0); k += 1.0; }
                }
            }
            if ax >= 0.0 && ax < GW as f64 {
                for j in 0..GH { Self::bset(&mut buf, ax, j as f64); }
                if w.yscl > 0.0 && (w.ymax - w.ymin) / w.yscl <= 31.0 {
                    let mut k = (w.ymin / w.yscl).ceil();
                    while k * w.yscl <= w.ymax { let py = gy(k * w.yscl); Self::bset(&mut buf, ax - 1.0, py); Self::bset(&mut buf, ax + 1.0, py); k += 1.0; }
                }
            }
        }
        for n in 0..10 {
            if !self.st.y[n].on || self.st.y[n].t.is_empty() { continue; }
            self.plot_fn(&mut buf, &mut |c, x| c.yval(n, x));
        }
        self.draw_plots(&mut buf);
        let items = self.st.draw.clone();
        for d in &items { self.draw_item(&mut buf, d); }
        self.graph.buf = buf;
    }
    fn draw_item(&mut self, buf: &mut [u8], d: &DrawItem) {
        let w = self.st.win.clone();
        let gx = |x: f64| (x - w.xmin) / w.dx();
        let gy = |y: f64| (w.ymax - y) / w.dy();
        match d {
            DrawItem::Line(a, b, c, dd) => Self::bline(buf, gx(*a), gy(*b), gx(*c), gy(*dd)),
            DrawItem::H(v) => Self::bline(buf, 0.0, gy(*v), 94.0, gy(*v)),
            DrawItem::V(v) => Self::bline(buf, gx(*v), 0.0, gx(*v), 62.0),
            DrawItem::Circle(x, y, r) => {
                let mut pa: Option<(f64, f64)> = None;
                for k in 0..=96 {
                    let t = k as f64 / 96.0 * std::f64::consts::TAU;
                    let p = (gx(x + r * t.cos()), gy(y + r * t.sin()));
                    if let Some(a) = pa { Self::bline(buf, a.0, a.1, p.0, p.1); }
                    pa = Some(p);
                }
            }
            DrawItem::Fn(n) => { let n = n.clone(); self.plot_fn(buf, &mut |c, x| c.fx(&n, "X", x)); }
            DrawItem::Inv(n) => {
                let mut p: Option<(f64, f64)> = None;
                for i in 0..=94 {
                    let t = w.xmin + i as f64 * w.dx();
                    let v = self.fx(n, "X", t);
                    if !v.is_finite() { p = None; continue; }
                    let q = (gx(v), gy(t));
                    if let Some(a) = p { Self::bline(buf, a.0, a.1, q.0, q.1); }
                    p = Some(q);
                }
            }
            DrawItem::Tan(n, x0) => {
                let n = n.clone();
                self.plot_fn(buf, &mut |c, x| c.fx(&n, "X", x));
                let y0 = self.fx(&n, "X", *x0);
                let mut f = |x: f64| self.fx(&n, "X", x);
                let s = m::nderiv(&mut f, *x0, 1e-3);
                if y0.is_finite() && s.is_finite() { Self::bline(buf, 0.0, gy(y0 + s * (w.xmin - x0)), 94.0, gy(y0 + s * (w.xmax - x0))); }
            }
            DrawItem::Shade(lo, hi, a, b) => {
                let (a, b) = (a.unwrap_or(w.xmin), b.unwrap_or(w.xmax));
                let i0 = gx(a).ceil().max(0.0) as i32;
                let i1 = gx(b).floor().min(94.0) as i32;
                for i in i0..=i1 {
                    let x = w.xmin + i as f64 * w.dx();
                    let (l, h) = (self.fx(lo, "X", x), self.fx(hi, "X", x));
                    if !l.is_finite() || !h.is_finite() || h < l { continue; }
                    let j0 = gy(h).round().max(0.0) as i32;
                    let j1 = gy(l).round().min(62.0) as i32;
                    for j in j0..=j1 { if (i + j) % 2 == 0 { Self::bset(buf, i as f64, j as f64); } }
                }
            }
            DrawItem::Text(..) => {}
        }
    }
    fn draw_plots(&mut self, buf: &mut [u8]) {
        let w = self.st.win.clone();
        let gx = |x: f64| (x - w.xmin) / w.dx();
        let gy = |y: f64| (w.ymax - y) / w.dy();
        for p in self.st.plots.clone() {
            if !p.on { continue; }
            let xs = self.st.lists[p.x].clone();
            let ys = self.st.lists[p.y].clone();
            if p.typ == 2 {
                if xs.is_empty() || !(w.xscl > 0.0) { continue; }
                let mut bins: std::collections::BTreeMap<i64, f64> = Default::default();
                for v in &xs { *bins.entry(((v - w.xmin) / w.xscl + 1e-9).floor() as i64).or_insert(0.0) += 1.0; }
                for (b, c) in bins {
                    let (x0, x1) = (gx(w.xmin + b as f64 * w.xscl), gx(w.xmin + (b + 1) as f64 * w.xscl));
                    let (y0, y1) = (gy(0.0), gy(c));
                    Self::bline(buf, x0, y0, x0, y1); Self::bline(buf, x0, y1, x1, y1); Self::bline(buf, x1, y1, x1, y0);
                }
                continue;
            }
            let n = xs.len().min(ys.len());
            let mut prev: Option<(f64, f64)> = None;
            for i in 0..n {
                let (px, py) = (gx(xs[i]).round(), gy(ys[i]).round());
                if p.typ == 1 { if let Some(a) = prev { Self::bline(buf, a.0, a.1, px, py); } }
                prev = Some((px, py));
                let pts: &[(i32, i32)] = match p.mark {
                    0 => &[(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)],
                    1 => &[(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)],
                    _ => &[(0, 0)],
                };
                for (a, b) in pts { Self::bset(buf, px + *a as f64, py + *b as f64); }
            }
        }
    }

    /* ---------- trace ---------- */
    fn traceables(&self) -> Vec<Tr> {
        let mut v: Vec<Tr> = (0..10).filter(|&n| self.st.y[n].on && !self.st.y[n].t.is_empty()).map(Tr::Y).collect();
        for (k, p) in self.st.plots.iter().enumerate() { if p.on && !self.st.lists[p.x].is_empty() && p.typ < 2 { v.push(Tr::Plot(k)); } }
        v
    }
    fn start_trace(&mut self, keep_x: bool) {
        let t = self.traceables();
        if t.is_empty() { self.graph.mode = GMode::Free; return; }
        self.graph.mode = GMode::Trace;
        if self.graph.ti >= t.len() { self.graph.ti = 0; }
        if !keep_x { self.graph.tx = self.x_of(47); }
        self.graph.pi = 0;
    }
    fn cur_tr(&self) -> Option<Tr> { self.traceables().get(self.graph.ti).copied() }
    fn trace_point(&mut self) -> Option<(f64, f64, String)> {
        match self.cur_tr()? {
            Tr::Plot(k) => {
                let p = self.st.plots[k].clone();
                let xs = &self.st.lists[p.x];
                let ys = &self.st.lists[p.y];
                if xs.is_empty() { return None; }
                self.graph.pi = self.graph.pi.min(xs.len() - 1);
                let i = self.graph.pi;
                Some((xs[i], *ys.get(i).unwrap_or(&f64::NAN), format!("P{}:L{},L{}", k + 1, p.x + 1, p.y + 1)))
            }
            Tr::Y(n) => {
                let x = self.graph.tx;
                let y = self.yval(n, x);
                Some((x, y, format!("{}={}", yname(n), tstr(&self.st.y[n].t))))
            }
        }
    }
    fn pan(&mut self, dir: f64) {
        let w = &mut self.st.win;
        let sh = (w.xmax - w.xmin) / 4.0 * dir;
        w.xmin += sh; w.xmax += sh;
        self.graph.dirty = true;
    }
    fn zsave(&mut self) { self.st.zprev = Some(self.st.win.clone()); }
    fn recenter(&mut self, x: f64, y: f64) {
        self.zsave();
        let w = &mut self.st.win;
        let (hx, hy) = ((w.xmax - w.xmin) / 2.0, (w.ymax - w.ymin) / 2.0);
        w.xmin = x - hx; w.xmax = x + hx;
        if y.is_finite() { w.ymin = y - hy; w.ymax = y + hy; }
        self.graph.dirty = true;
    }

    /* ---------- render ---------- */
    pub fn graph_render(&mut self) {
        if self.graph.dirty { self.graph_build(); }
        for j in 0..GH { for i in 0..GW { if self.graph.buf[(j * GW + i) as usize] != 0 { self.lcd.pix(i, j, true); } } }
        for d in self.st.draw.clone() { if let DrawItem::Text(r, c, s) = d { self.lcd.small(c as i32, r as i32, &s, false, true); } }
        if let Some((n, a, b)) = self.graph.shade {
            let i0 = self.gx(a.min(b)).ceil().max(0.0) as i32;
            let i1 = self.gx(a.max(b)).floor().min(94.0) as i32;
            for i in i0..=i1 {
                let y = self.yval(n, self.x_of(i));
                if !y.is_finite() { continue; }
                let (j0, j1) = (self.gy(0.0).round() as i32, self.gy(y).round() as i32);
                for j in j0.min(j1).max(0)..=j0.max(j1).min(62) { self.lcd.pix(i, j, true); }
            }
        }
        if self.st.label && self.st.axes {
            let (ay, ax) = (self.gy(0.0).round() as i32, self.gx(0.0).round() as i32);
            if (0..GH).contains(&ay) { self.lcd.small(90, (ay - 7).clamp(0, 55), "x", false, false); }
            if (0..GW).contains(&ax) { self.lcd.small((ax + 2).min(91), 0, "y", false, false); }
        }
        let tracing = self.graph.mode == GMode::Trace || self.graph.calc.is_some();
        if tracing {
            if let Some((x, y, label)) = self.trace_point() {
                let (i, j) = (self.gx(x).round() as i32, self.gy(y).round());
                if j.is_finite() {
                    let j = j as i32;
                    let pts: &[(i32, i32)] = if self.blink { &[(0, 0), (-1, -1), (1, 1), (-1, 1), (1, -1), (-2, -2), (2, 2), (-2, 2), (2, -2)] } else { &[(-2, -2), (2, 2), (-2, 2), (2, -2)] };
                    for (a, b) in pts { self.lcd.xor(i + a, j + b); }
                }
                if self.st.expr && self.graph.calc.is_none() && self.graph.msg.is_none() { self.lcd.small(0, 0, &truncate(&label, 23), false, true); }
                self.graph_bottom(x, y);
            }
        } else if self.graph.mode != GMode::Plain {
            let (i, j) = (self.graph.cx, self.graph.cy);
            for (a, b) in [(-2, 0), (-1, 0), (1, 0), (2, 0), (0, -2), (0, -1), (0, 1), (0, 2)] { self.lcd.xor(i + a, j + b); }
            if let GMode::ZBox(Some((a, b))) = self.graph.mode {
                for x in a.min(i)..=a.max(i) { self.lcd.xor(x, b); self.lcd.xor(x, j); }
                for y in b.min(j) + 1..b.max(j) { self.lcd.xor(a, y); self.lcd.xor(i, y); }
            }
            if self.st.coord || self.graph.mode != GMode::Free { let (x, y) = (self.x_of(i), self.y_of(j)); self.graph_bottom(x, y); }
        }
        if let Some(c) = &self.graph.calc {
            let markers = c.markers.clone();
            let prompt = c.prompt.clone();
            for (mx, dir) in markers { let i = self.gx(mx).round() as i32; for k in 0..3 { self.lcd.xor(i + dir * k, k); } }
            if !prompt.is_empty() { self.lcd.small(0, 50, &prompt, false, true); }
            if let Some((_, _, l)) = self.trace_point() { self.lcd.small(0, 0, &truncate(&l, 23), false, true); }
        }
        if let Some(msg) = self.graph.msg.clone() { self.lcd.small(0, 50, &msg, false, true); }
        if let Some(ed) = &self.graph.xed {
            let s = format!("X={}", tstr(&ed.t));
            self.lcd.fill(0, 56, 96, 8, false);
            let wdt = self.lcd.small(0, 57, &s, false, true);
            if self.blink { self.lcd.fill(wdt + 1, 57, 3, 5, true); }
        }
    }
    fn graph_bottom(&mut self, x: f64, y: f64) {
        if self.graph.xed.is_some() { return; }
        self.lcd.small(0, 57, &format!("X={}", fmt_fit(x, 9)), false, true);
        self.lcd.small(48, 57, &format!("Y={}", if y.is_finite() { fmt_fit(y, 9) } else { String::new() }), false, true);
    }

    /* ---------- keys ---------- */
    pub fn graph_key(&mut self, a: &str) -> R<bool> {
        if let Some(ed) = &mut self.graph.xed {
            match a {
                "#ENTER" => {
                    let t = ed.t.clone();
                    self.graph.xed = None;
                    let x = self.eval_num(&t)?;
                    if x < self.st.win.xmin || x > self.st.win.xmax { return e("INVALID"); }
                    self.graph.tx = x; self.graph.msg = None;
                    if self.graph.calc.is_some() { self.calc_enter()?; }
                    return Ok(true);
                }
                "#CLEAR" => { self.graph.xed = None; return Ok(true); }
                _ => { let mut ins = self.insert; ed.edit(a, &mut ins); return Ok(true); }
            }
        }
        let tracing = self.graph.mode == GMode::Trace || self.graph.calc.is_some();
        if tracing {
            let t = self.cur_tr();
            match a {
                "#LEFT" | "#RIGHT" => {
                    let d = if a == "#LEFT" { -1.0 } else { 1.0 };
                    self.graph.msg = None;
                    if let Some(Tr::Plot(_)) = t { if d < 0.0 { self.graph.pi = self.graph.pi.saturating_sub(1); } else { self.graph.pi += 1; } return Ok(true); }
                    self.graph.tx += d * self.st.win.dx() * self.st.win.xres.max(1.0);
                    let i = self.gx(self.graph.tx);
                    if !(-0.5..=94.5).contains(&i) { self.pan(d); }
                    return Ok(true);
                }
                "#UP" | "#DOWN" => {
                    if self.graph.calc.as_ref().map(|c| c.lock_fn).unwrap_or(false) { return Ok(true); }
                    let n = self.traceables().len();
                    if n > 0 { self.graph.ti = (self.graph.ti + if a == "#UP" { n - 1 } else { 1 }) % n; }
                    self.graph.pi = 0; self.graph.msg = None;
                    return Ok(true);
                }
                "#ENTER" => {
                    if self.graph.calc.is_some() { self.calc_enter()?; return Ok(true); }
                    if let Some((x, y, _)) = self.trace_point() { self.recenter(x, y); }
                    return Ok(true);
                }
                "#CLEAR" => {
                    if self.graph.calc.is_some() { self.graph.calc = None; self.graph.shade = None; self.graph.mode = GMode::Trace; return Ok(true); }
                    self.show(Screen::Home); return Ok(true);
                }
                "#TRACE" => { self.graph.calc = None; self.graph.msg = None; self.start_trace(true); return Ok(true); }
                "#GRAPH" => { self.graph.calc = None; self.graph.msg = None; self.graph.shade = None; self.graph.mode = GMode::Plain; return Ok(true); }
                _ => {}
            }
            let starts_num = a.len() <= 3 && (a.chars().all(|c| c.is_ascii_digit() || c == '.') || a == "⁻");
            if starts_num && matches!(t, Some(Tr::Y(_))) { let mut l = Line::default(); l.ins(a, true); self.graph.xed = Some(l); return Ok(true); }
            return Ok(false);
        }
        if self.graph.mode == GMode::Plain && matches!(a, "#UP" | "#DOWN" | "#LEFT" | "#RIGHT") { self.graph.mode = GMode::Free; }
        let g = &mut self.graph;
        match a {
            "#LEFT" => g.cx = (g.cx - 1).max(0),
            "#RIGHT" => g.cx = (g.cx + 1).min(94),
            "#UP" => g.cy = (g.cy - 1).max(0),
            "#DOWN" => g.cy = (g.cy + 1).min(62),
            "#ENTER" => self.free_enter(),
            "#CLEAR" => { if g.mode != GMode::Free && g.mode != GMode::Plain { g.mode = GMode::Free; } else { self.show(Screen::Home); } }
            "#GRAPH" => g.mode = GMode::Plain,
            _ => return Ok(false),
        }
        Ok(true)
    }
    fn free_enter(&mut self) {
        let (cx, cy) = (self.graph.cx, self.graph.cy);
        let (x, y) = (self.x_of(cx), self.y_of(cy));
        match self.graph.mode.clone() {
            GMode::ZBox(None) => self.graph.mode = GMode::ZBox(Some((cx, cy))),
            GMode::ZBox(Some((a, b))) => {
                if a == cx || b == cy { return; }
                self.zsave();
                let (x1, y1) = (self.x_of(a), self.y_of(b));
                let w = &mut self.st.win;
                w.xmin = x.min(x1); w.xmax = x.max(x1); w.ymin = y.min(y1); w.ymax = y.max(y1);
                self.graph.mode = GMode::Free; self.graph.cx = 47; self.graph.cy = 31; self.graph.dirty = true;
            }
            GMode::ZoomIn | GMode::ZoomOut => {
                let (fx, fy) = self.st.zfact;
                let zin = self.graph.mode == GMode::ZoomIn;
                self.zsave();
                let w = &mut self.st.win;
                let hx = (w.xmax - w.xmin) / 2.0 * if zin { 1.0 / fx } else { fx };
                let hy = (w.ymax - w.ymin) / 2.0 * if zin { 1.0 / fy } else { fy };
                w.xmin = x - hx; w.xmax = x + hx; w.ymin = y - hy; w.ymax = y + hy;
                self.graph.cx = 47; self.graph.cy = 31; self.graph.dirty = true;
            }
            _ => {}
        }
    }

    /* ---------- CALC ---------- */
    pub fn start_calc(&mut self, kind: &'static str) {
        self.graph_open(Some("trace"));
        if !matches!(self.next, Some(Screen::Graph)) { return; }
        if !self.traceables().iter().any(|t| matches!(t, Tr::Y(_))) { self.graph.mode = GMode::Free; return; }
        if matches!(self.cur_tr(), Some(Tr::Plot(_))) { self.graph.ti = 0; }
        self.graph.msg = None; self.graph.shade = None;
        let steps: Vec<&'static str> = match kind {
            "value" => vec![],
            "zero" | "minimum" | "maximum" => vec!["Left Bound?", "Right Bound?", "Guess?"],
            "intersect" => vec!["First curve?", "Second curve?", "Guess?"],
            "dydx" => vec![""],
            _ => vec!["Lower Limit?", "Upper Limit?"],
        };
        let prompt = steps.first().copied().unwrap_or("").to_string();
        self.graph.calc = Some(CalcSt { kind, step: 0, picks: vec![], markers: vec![], steps, prompt, lock_fn: false });
        if kind == "value" { self.graph.xed = Some(Line::default()); }
    }
    fn calc_enter(&mut self) -> R<()> {
        let t = match self.cur_tr() { Some(Tr::Y(n)) => n, _ => return Ok(()) };
        let x = self.graph.tx;
        let kind = match &self.graph.calc { Some(c) => c.kind, None => return Ok(()) };
        if kind == "value" { self.graph.calc = None; self.graph.mode = GMode::Trace; return Ok(()); }
        if kind == "dydx" {
            let mut f = |x: f64| self.yval(t, x);
            let d = m::nderiv(&mut f, x, 1e-3);
            self.graph.calc = None; self.graph.mode = GMode::Trace;
            self.graph.msg = Some(format!("dy/dx={}", fmt_fit(d, 10)));
            return Ok(());
        }
        let (step, nsteps) = {
            let c = self.graph.calc.as_mut().unwrap();
            c.picks.push((x, t));
            if kind != "intersect" && c.step == 0 { c.markers.push((x, 1)); c.lock_fn = true; }
            if kind != "intersect" && c.step == 1 { c.markers.push((x, -1)); }
            c.step += 1;
            if kind == "intersect" && c.step == 2 { c.lock_fn = true; }
            (c.step, c.steps.len())
        };
        if kind == "intersect" && step == 1 {
            let tr = self.traceables();
            for s in 1..=tr.len() { let c = (self.graph.ti + s) % tr.len(); if matches!(tr[c], Tr::Y(_)) && c != self.graph.ti { self.graph.ti = c; break; } }
        }
        if step < nsteps {
            let c = self.graph.calc.as_mut().unwrap();
            c.prompt = c.steps[step].to_string();
            return Ok(());
        }
        let picks = self.graph.calc.as_ref().unwrap().picks.clone();
        if kind == "integral" {
            let (n, a, b) = (picks[0].1, picks[0].0, picks[1].0);
            let mut f = |x: f64| self.yval(n, x);
            let v = m::integrate(&mut f, a, b)?;
            self.graph.shade = Some((n, a, b));
            self.graph.calc = None; self.graph.mode = GMode::Plain;
            self.graph.msg = Some(format!("∫f(x)dx={}", fmt_fit(v, 10)));
            self.st.ans = Val::Num(v);
            return Ok(());
        }
        let (res, label);
        if kind == "intersect" {
            let (f1, f2) = (picks[0].1, picks[1].1);
            let mut g = |x: f64| self.yval(f1, x) - self.yval(f2, x);
            res = m::solve(&mut g, picks[2].0, -1e99, 1e99)?;
            self.graph.ti = self.traceables().iter().position(|q| *q == Tr::Y(f1)).unwrap_or(0);
            label = "Intersection";
        } else {
            let (lo, hi, gs) = (picks[0].0.min(picks[1].0), picks[0].0.max(picks[1].0), picks[2].0);
            if gs < lo || gs > hi { self.graph.calc = None; self.graph.mode = GMode::Trace; return e("BOUND"); }
            let n = picks[0].1;
            let mut f = |x: f64| self.yval(n, x);
            if kind == "zero" {
                res = if f(lo) * f(hi) <= 0.0 { m::brent(&mut f, lo, hi)? } else { m::solve(&mut f, gs, lo, hi)? };
                label = "Zero";
            } else {
                res = m::fmin(&mut f, lo, hi, if kind == "minimum" { 1.0 } else { -1.0 });
                label = if kind == "minimum" { "Minimum" } else { "Maximum" };
            }
        }
        let res = if res.abs() < 1e-12 { 0.0 } else { res };
        self.graph.tx = res;
        self.st.ans = Val::Num(res);
        self.graph.calc = None; self.graph.mode = GMode::Trace; self.graph.msg = Some(label.into());
        Ok(())
    }

    /* ---------- zoom ---------- */
    fn set_win(&mut self, f: impl FnOnce(&mut Win)) { self.zsave(); f(&mut self.st.win); self.graph.dirty = true; }
    pub fn zoom(&mut self, z: &str) -> R<()> {
        let pi = std::f64::consts::PI;
        match z {
            "ZStandard" => self.set_win(|w| *w = Win { xres: w.xres, ..Win::default() }),
            "ZDecimal" => self.set_win(|w| { w.xmin = -4.7; w.xmax = 4.7; w.xscl = 1.0; w.ymin = -3.1; w.ymax = 3.1; w.yscl = 1.0; }),
            "ZTrig" => {
                let deg = self.st.degree;
                self.set_win(|w| {
                    if deg { w.xmin = -352.5; w.xmax = 352.5; w.xscl = 90.0; } else { w.xmin = -47.0 / 24.0 * pi; w.xmax = 47.0 / 24.0 * pi; w.xscl = pi / 2.0; }
                    w.ymin = -4.0; w.ymax = 4.0; w.yscl = 1.0;
                })
            }
            "ZSquare" => self.set_win(|w| {
                let (dx, dy) = (w.dx(), w.dy());
                if dx > dy { let c = (w.ymin + w.ymax) / 2.0; w.ymin = c - dx * 31.0; w.ymax = c + dx * 31.0; }
                else { let c = (w.xmin + w.xmax) / 2.0; w.xmin = c - dy * 47.0; w.xmax = c + dy * 47.0; }
            }),
            "ZInteger" => self.set_win(|w| {
                let (cx, cy) = (((w.xmin + w.xmax) / 2.0).round(), ((w.ymin + w.ymax) / 2.0).round());
                w.xmin = cx - 47.0; w.xmax = cx + 47.0; w.xscl = 10.0; w.ymin = cy - 31.0; w.ymax = cy + 31.0; w.yscl = 10.0;
            }),
            "ZoomStat" => {
                let (mut xs, mut ys, mut hist) = (vec![], vec![], false);
                for p in &self.st.plots {
                    if !p.on { continue; }
                    let lx = &self.st.lists[p.x];
                    xs.extend(lx.iter().copied());
                    if p.typ == 2 { hist = true; } else { ys.extend(self.st.lists[p.y].iter().take(lx.len()).copied()); }
                }
                if xs.is_empty() { return e("INVALID DIM"); }
                let (mut x0, mut x1) = (xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max));
                if hist {
                    let sc = ((x1 - x0 + 1.0) / 47.0).ceil().max(1.0);
                    let mut bins: std::collections::HashMap<i64, f64> = Default::default();
                    for v in &xs { *bins.entry(((v - x0) / sc).floor() as i64).or_insert(0.0) += 1.0; }
                    let mx = bins.values().copied().fold(0.0, f64::max);
                    self.set_win(|w| { w.xmin = x0; w.xmax = x1 + sc; w.xscl = sc; w.ymin = -mx / 4.0; w.ymax = mx * 1.25; w.yscl = 1.0; });
                    return Ok(());
                }
                let (mut y0, mut y1) = (ys.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MIN, f64::max));
                if ys.is_empty() { y0 = -1.0; y1 = 1.0; }
                if x0 == x1 { x0 -= 1.0; x1 += 1.0; }
                if y0 == y1 { y0 -= 1.0; y1 += 1.0; }
                let (px, py) = ((x1 - x0) * 0.1, (y1 - y0) * 0.17);
                self.set_win(|w| { w.xmin = x0 - px; w.xmax = x1 + px; w.ymin = y0 - py; w.ymax = y1 + py; });
            }
            "ZoomFit" => {
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                let w = self.st.win.clone();
                for n in 0..10 {
                    if !self.st.y[n].on || self.st.y[n].t.is_empty() { continue; }
                    for i in 0..=94 { let v = self.yval(n, w.xmin + i as f64 * w.dx()); if v.is_finite() { lo = lo.min(v); hi = hi.max(v); } }
                }
                if !lo.is_finite() { return Ok(()); }
                if lo == hi { lo -= 1.0; hi += 1.0; }
                self.set_win(|w| { w.ymin = lo; w.ymax = hi; });
            }
            "ZPrevious" => { if let Some(p) = self.st.zprev.clone() { self.zsave(); self.st.win = p; self.graph.dirty = true; } }
            "ZoomSto" => self.st.zsto = Some(self.st.win.clone()),
            "ZoomRcl" => { if let Some(p) = self.st.zsto.clone() { self.set_win(|w| *w = p); } }
            _ => {}
        }
        Ok(())
    }

    /* ---------- Y= editor ---------- */
    fn yline(&self, i: usize) -> Line {
        let mut l = Line::new(self.st.y[i].t.clone());
        if self.yedit.sel == i as i32 { l.c = self.yedit.c.min(l.t.len()); }
        l
    }
    pub fn yedit_enter(&mut self) { if self.yedit.sel >= 0 { let n = self.st.y[self.yedit.sel as usize].t.len(); self.yedit.c = self.yedit.c.min(n); } }
    pub fn yedit_focus(&mut self, i: usize, pos: Option<usize>) {
        self.yedit.sel = i as i32; self.yedit.on_eq = false;
        self.yedit.c = pos.unwrap_or(self.st.y[i].t.len()).min(self.st.y[i].t.len());
    }
    fn yprefix(i: usize) -> String { format!("\\{}=", YN[i]) }
    pub fn yedit_render(&mut self) {
        for k in 0..3 {
            let here = self.yedit.sel < 0 && self.yedit.p_idx == k;
            self.lcd.small(k as i32 * 26 + 2, 1, &format!("Plot{}", k + 1), self.st.plots[k].on != (here && !self.blink), true);
        }
        let sel = self.yedit.sel;
        if sel >= 0 {
            let sel = sel as usize;
            if sel < self.yedit.top { self.yedit.top = sel; }
            loop {
                let mut r = 1;
                for i in self.yedit.top..=sel { r += rows_for(&Self::yprefix(i), &self.yline(i), i == sel); }
                if r <= 8 || self.yedit.top == sel { break; }
                self.yedit.top += 1;
            }
        }
        let mut r = 1;
        let mut i = self.yedit.top;
        while i < 10 && r < 8 {
            let active = i as i32 == sel && !self.yedit.on_eq;
            let l = self.yline(i);
            let used = draw_wrapped(&mut self.lcd, r, &Self::yprefix(i), Some(&l), active);
            let eq_here = i as i32 == sel && self.yedit.on_eq;
            let on = self.st.y[i].on && !self.st.y[i].t.is_empty();
            self.lcd.cell(r, 3, '=', on != (eq_here && !self.blink));
            r += used;
            i += 1;
        }
    }
    pub fn yedit_key(&mut self, a: &str) -> R<bool> {
        if self.yedit.sel < 0 {
            match a {
                "#LEFT" => self.yedit.p_idx = self.yedit.p_idx.saturating_sub(1),
                "#RIGHT" => self.yedit.p_idx = (self.yedit.p_idx + 1).min(2),
                "#ENTER" => { let p = &mut self.st.plots[self.yedit.p_idx]; p.on = !p.on; self.graph.dirty = true; }
                "#DOWN" => { self.yedit.sel = 0; self.yedit.top = 0; self.yedit.c = 0; }
                "#UP" => {}
                _ => return Ok(!a.starts_with('#')),
            }
            return Ok(true);
        }
        let sel = self.yedit.sel as usize;
        let len = self.st.y[sel].t.len();
        match a {
            "#UP" => { if sel == 0 { self.yedit.sel = -1; } else { self.yedit_focus(sel - 1, None); } self.yedit.on_eq = false; self.insert = false; }
            "#DOWN" | "#ENTER" => {
                if self.yedit.on_eq && a == "#ENTER" { self.st.y[sel].on = !self.st.y[sel].on; self.graph.dirty = true; return Ok(true); }
                if sel < 9 { self.yedit_focus(sel + 1, None); }
                self.yedit.on_eq = false; self.insert = false;
            }
            "#LEFT" => { if !self.yedit.on_eq { if self.yedit.c == 0 { self.yedit.on_eq = true; } else { self.yedit.c -= 1; } } self.insert = false; }
            "#RIGHT" => { if self.yedit.on_eq { self.yedit.on_eq = false; self.yedit.c = 0; } else if self.yedit.c < len { self.yedit.c += 1; } self.insert = false; }
            "#CLEAR" => { self.st.y[sel].t.clear(); self.yedit.c = 0; self.yedit.on_eq = false; self.graph.dirty = true; }
            "#DEL" => { if !self.yedit.on_eq { let mut l = self.yline(sel); l.del(); self.yedit.c = l.c; self.st.y[sel].t = l.t; self.graph.dirty = true; } }
            "#BOL" => { self.yedit.c = 0; self.yedit.on_eq = false; }
            "#EOL" => { self.yedit.c = len; self.yedit.on_eq = false; }
            _ if !a.starts_with('#') => self.yedit_ins(a),
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub fn yedit_ins(&mut self, tok: &str) {
        if self.yedit.sel < 0 { return; }
        let sel = self.yedit.sel as usize;
        self.yedit.on_eq = false;
        let mut l = self.yline(sel);
        if self.rcl {
            self.rcl = false;
            if let Ok(Some(t)) = self.recall_toks(tok) { for x in t { l.ins(&x, self.insert); } }
        } else { l.ins(tok, self.insert); }
        self.yedit.c = l.c;
        self.st.y[sel].t = l.t;
        self.graph.dirty = true;
    }

    /* ---------- TABLE ---------- */
    pub fn table_enter(&mut self) {
        self.table.start = self.st.tbl_start; self.table.row = 0; self.table.col = self.table.col.min(1); self.table.c_off = 0; self.table.ed = None;
        if !self.st.tbl_ask { self.table.xs.clear(); }
    }
    fn tfuncs(&self) -> Vec<usize> { (0..10).filter(|&n| self.st.y[n].on && !self.st.y[n].t.is_empty()).collect() }
    fn t_x(&self, r: usize) -> Option<f64> {
        if self.st.tbl_ask { self.table.xs.get(r).copied() } else { Some(round_sig(self.table.start + r as f64 * self.st.tbl_step, 13)) }
    }
    pub fn table_render(&mut self) {
        let f = self.tfuncs();
        let mut cols: Vec<Option<usize>> = vec![None];
        cols.extend(f.iter().skip(self.table.c_off).take(2).map(|n| Some(*n)));
        const W: i32 = 32;
        for (k, c) in cols.iter().enumerate() {
            let head = match c { None => "X".to_string(), Some(n) => yname(*n) };
            self.lcd.text_px(k as i32 * W + (W - clen(&head) as i32 * 6) / 2 + 1, 0, &head, false);
        }
        for r in 0..6 {
            let x = self.t_x(r);
            for (k, c) in cols.iter().enumerate() {
                let s = match (c, x) {
                    (_, None) => String::new(),
                    (None, Some(x)) => fmt_fit(x, 5),
                    (Some(n), Some(x)) => { let v = self.yval(*n, x); if v.is_nan() { "ERROR".into() } else { fmt_fit(v, 5) } }
                };
                let ci = match c { None => 0, Some(_) => self.table.c_off + k };
                let inv = self.table.row == r && self.table.col == ci;
                let x0 = k as i32 * W;
                if inv { self.lcd.fill(x0 + 1, (r as i32 + 1) * 8, W - 2, 8, true); }
                self.lcd.text_px(x0 + W - 1 - clen(&s) as i32 * 6, r as i32 + 1, &s, inv);
            }
        }
        for k in 1..3 { for y in 0..56 { self.lcd.pix(k * W - 1, y, true); } }
        for x in 0..96 { self.lcd.pix(x, 7, true); }
        let x = self.t_x(self.table.row);
        if let Some(ed) = &self.table.ed { let ed = ed.clone(); draw_wrapped(&mut self.lcd, 7, "X=", Some(&ed), true); return; }
        let s = if self.table.col == 0 { format!("X={}", x.map(fmt_num).unwrap_or_default()) } else {
            let n = f[self.table.col - 1];
            let v = x.map(|x| self.yval(n, x));
            format!("{}={}", yname(n), match v { None => String::new(), Some(v) if v.is_nan() => "ERROR".into(), Some(v) => fmt_num(v) })
        };
        self.lcd.text(7, 0, &truncate(&s, 16), false);
    }
    pub fn table_key(&mut self, a: &str) -> R<bool> {
        let nf = self.tfuncs().len();
        if let Some(ed) = &mut self.table.ed {
            match a {
                "#ENTER" => {
                    let t = ed.t.clone(); self.table.ed = None;
                    let v = self.eval_num(&t)?;
                    let r = self.table.row;
                    if r < self.table.xs.len() { self.table.xs[r] = v; } else { self.table.xs.push(v); }
                }
                "#CLEAR" => self.table.ed = None,
                _ => { let mut ins = self.insert; ed.edit(a, &mut ins); }
            }
            return Ok(true);
        }
        let t = &mut self.table;
        match a {
            "#UP" => { if t.row > 0 { t.row -= 1; } else if !self.st.tbl_ask { t.start -= self.st.tbl_step; } }
            "#DOWN" => { if t.row < 5 { t.row += 1; } else if !self.st.tbl_ask { t.start += self.st.tbl_step; } }
            "#LEFT" => { if t.col > 0 { t.col -= 1; } if t.col > 0 && t.col - 1 < t.c_off { t.c_off = t.col - 1; } }
            "#RIGHT" => { if t.col < nf { t.col += 1; } if t.col >= 1 && t.col - 1 > t.c_off + 1 { t.c_off = t.col - 2; } }
            "#CLEAR" => self.show(Screen::Home),
            "#DEL" => { if self.st.tbl_ask && t.col == 0 && t.row < t.xs.len() { t.xs.remove(t.row); } }
            _ if self.st.tbl_ask && t.col == 0 && !a.starts_with('#') => { let mut l = Line::default(); l.ins(a, true); t.ed = Some(l); }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

#[derive(Default)]
pub struct YEdit { pub sel: i32, pub on_eq: bool, pub top: usize, pub p_idx: usize, pub c: usize }
#[derive(Default)]
pub struct Table { pub start: f64, pub row: usize, pub col: usize, pub c_off: usize, pub xs: Vec<f64>, pub ed: Option<Line> }

pub fn window_form() -> Form {
    let mut rows = vec![FRow::Title("WINDOW".into(), false)];
    for w in WINVARS { rows.push(FRow::Num(w.into(), FKey::Win(w))); }
    Calc::new_form(rows)
}
pub fn format_form() -> Form {
    Calc::new_form(vec![
        opt_row("", &["RectGC"], FKey::Fixed),
        opt_row("", &["CoordOn", "CoordOff"], FKey::Coord),
        opt_row("", &["GridOff", "GridOn"], FKey::Grid),
        opt_row("", &["AxesOn", "AxesOff"], FKey::Axes),
        opt_row("", &["LabelOff", "LabelOn"], FKey::Label),
        opt_row("", &["ExprOn", "ExprOff"], FKey::Expr),
    ])
}
pub fn tblset_form() -> Form {
    Calc::new_form(vec![
        FRow::Title("TABLE SETUP".into(), false),
        FRow::Num("TblStart".into(), FKey::TblStart),
        FRow::Num("ΔTbl".into(), FKey::TblStep),
        opt_row("Indpnt:", &["Auto", "Ask"], FKey::TblAsk),
        opt_row("Depend:", &["Auto", "Ask"], FKey::Fixed),
    ])
}
