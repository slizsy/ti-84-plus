//! Statistics: list editor, 1/2-var stats, regressions, stat plot setup, matrix editor.
use crate::calc::*;
use crate::home::opt_row;
use crate::mathlib as m;
use crate::parser::*;
use crate::value::*;

#[derive(Default)]
pub struct ListEdit { pub col: usize, pub row: usize, pub top: usize, pub c_off: usize, pub ed: Option<Line>, pub on_head: bool }
#[derive(Default)]
pub struct MatEdit { pub idx: usize, pub stage: u8, pub dim_sel: usize, pub r: usize, pub c: usize, pub top: usize, pub left: usize, pub ed: Option<Line> }

fn lname(i: usize) -> String { format!("L{}", i + 1) }

impl Calc {
    /* ---------- list editor ---------- */
    pub fn list_render(&mut self) {
        const W: i32 = 32;
        let le = &self.list_edit;
        let (col, row, top, c_off, on_head) = (le.col, le.row, le.top, le.c_off, le.on_head);
        for k in 0..3 {
            let li = c_off + k;
            let head = lname(li);
            let inv = on_head && col == li;
            let x0 = k as i32 * W;
            if inv { self.lcd.fill(x0 + 1, 0, W - 2, 7, true); }
            self.lcd.text_px(x0 + (W - head.len() as i32 * 6) / 2 + 1, 0, &head, inv);
            let l = self.st.lists[li].clone();
            for r in 0..6 {
                let i = top + r;
                let sel = !on_head && col == li && row == i;
                let y = (r as i32 + 1) * 8;
                if sel { self.lcd.fill(x0 + 1, y, W - 2, 8, true); }
                if i < l.len() {
                    let s = fmt_fit(l[i], 5);
                    self.lcd.text_px(x0 + W - 1 - clen(&s) as i32 * 6, r as i32 + 1, &s, sel);
                } else if i == l.len() && !sel {
                    let mut x = x0 + 4; while x < x0 + 28 { self.lcd.pix(x, y + 4, true); x += 2; }
                }
            }
        }
        for k in 1..3 { for y in 0..56 { self.lcd.pix(k * W - 1, y, true); } }
        for x in 0..96 { self.lcd.pix(x, 7, true); }
        let name = LISTS[col];
        let l = self.st.lists[col].clone();
        let ed = self.list_edit.ed.clone();
        if on_head {
            if let Some(ed) = ed { draw_wrapped(&mut self.lcd, 7, &format!("{name}="), Some(&ed), true); }
            else { let s = format!("{}={{{}}}", name, l.iter().map(|v| fmt_num(*v)).collect::<Vec<_>>().join(",")); self.lcd.text(7, 0, &truncate(&s, 16), false); }
        } else {
            let pre = format!("{}({})=", name, row + 1);
            if let Some(ed) = ed { draw_wrapped(&mut self.lcd, 7, &pre, Some(&ed), true); }
            else { let s = format!("{}{}", pre, l.get(row).map(|v| fmt_num(*v)).unwrap_or_default()); self.lcd.text(7, 0, &truncate(&s, 16), false); }
        }
    }
    fn list_fix(&mut self) {
        let len = self.st.lists[self.list_edit.col].len();
        let le = &mut self.list_edit;
        if le.row > len { le.row = len; }
        if le.row < le.top { le.top = le.row; }
        if le.row >= le.top + 6 { le.top = le.row - 5; }
        if le.col < le.c_off { le.c_off = le.col; }
        if le.col > le.c_off + 2 { le.c_off = le.col - 2; }
    }
    fn list_commit(&mut self) -> R<()> {
        let ed = match self.list_edit.ed.take() { Some(e) => e, None => return Ok(()) };
        let col = self.list_edit.col;
        if self.list_edit.on_head {
            if ed.empty() { self.st.lists[col].clear(); }
            else { let v = self.eval_tokens(&ed.t)?; self.st.lists[col] = v.list()?.clone(); }
        } else if !ed.empty() {
            let v = self.eval_num(&ed.t)?;
            let row = self.list_edit.row;
            let l = &mut self.st.lists[col];
            if row >= l.len() { l.push(v); } else { l[row] = v; }
        }
        self.graph.dirty = true;
        Ok(())
    }
    pub fn list_key(&mut self, a: &str) -> R<bool> {
        let r: R<Option<bool>> = (|| {
            let len = self.st.lists[self.list_edit.col].len();
            match a {
                "#ENTER" => {
                    let was_head = self.list_edit.on_head && self.list_edit.ed.is_some();
                    let was_new = !self.list_edit.on_head && self.list_edit.ed.is_some() && self.list_edit.row >= len;
                    self.list_commit()?;
                    if was_head { self.list_edit.on_head = false; self.list_edit.row = 0; }
                    else if !self.list_edit.on_head && (was_new || self.list_edit.row < len) { self.list_edit.row += 1; }
                    self.list_fix(); Ok(Some(true))
                }
                "#UP" | "#DOWN" => {
                    self.list_commit()?;
                    let len = self.st.lists[self.list_edit.col].len();
                    let le = &mut self.list_edit;
                    if a == "#UP" { if !le.on_head { if le.row == 0 { le.on_head = true; } else { le.row -= 1; } } }
                    else if le.on_head { le.on_head = false; } else if le.row < len { le.row += 1; }
                    self.list_fix(); Ok(Some(true))
                }
                "#LEFT" | "#RIGHT" if self.list_edit.ed.is_none() => {
                    let le = &mut self.list_edit;
                    le.col = if a == "#LEFT" { le.col.saturating_sub(1) } else { (le.col + 1).min(5) };
                    self.list_fix(); Ok(Some(true))
                }
                _ => Ok(None),
            }
        })();
        match r {
            Ok(Some(b)) => return Ok(b),
            Err(err) => { self.list_edit.ed = None; self.error(err, Some(ErrGoto::Back), Some(Box::new(Screen::ListEdit))); return Ok(true); }
            _ => {}
        }
        if a == "#CLEAR" { self.list_edit.ed = Some(Line::default()); return Ok(true); }
        if a == "#DEL" && self.list_edit.ed.is_none() {
            let (col, row) = (self.list_edit.col, self.list_edit.row);
            if !self.list_edit.on_head && row < self.st.lists[col].len() { self.st.lists[col].remove(row); self.graph.dirty = true; self.list_fix(); }
            return Ok(true);
        }
        if self.rcl && !a.starts_with('#') {
            self.rcl = false;
            let t = self.recall_toks(a)?.unwrap_or_default();
            let ed = self.list_edit.ed.get_or_insert_with(Line::default);
            for x in t { ed.ins(&x, true); }
            return Ok(true);
        }
        if let Some(ed) = &mut self.list_edit.ed { let mut ins = self.insert; let h = ed.edit(a, &mut ins); self.insert = ins; return Ok(h || !a.starts_with('#')); }
        if !a.starts_with('#') { let mut l = Line::default(); l.ins(a, true); self.list_edit.ed = Some(l); return Ok(true); }
        Ok(false)
    }

    /* ---------- stats commands ---------- */
    fn list_arg(&mut self, n: Option<&Node>, dflt: usize) -> R<Vec<f64>> {
        match n { None => Ok(self.st.lists[dflt].clone()), Some(n) => Ok(self.ev(n)?.list()?.clone()) }
    }
    pub fn stat_cmd(&mut self, name: &str, args: &[Node]) -> R<Vec<String>> {
        let fv = |v: f64| if v.is_nan() { String::new() } else { fmt_num(v) };
        match name {
            "1-Var Stats " => {
                let xs = self.list_arg(args.first(), 0)?;
                let data: Vec<f64> = if let Some(fnode) = args.get(1) {
                    let f = self.ev(fnode)?.list()?.clone();
                    if f.len() != xs.len() { return e("DIM MISMATCH"); }
                    let mut d = vec![];
                    for (x, c) in xs.iter().zip(&f) { if *c < 0.0 || c.fract() != 0.0 { return e("DOMAIN"); } for _ in 0..*c as usize { d.push(*x); } }
                    d
                } else { xs };
                if data.is_empty() { return e("INVALID DIM"); }
                let n = data.len() as f64;
                let sx = m::sum(&data);
                let sx2: f64 = data.iter().map(|x| x * x).sum();
                let mean = sx / n;
                let pop = (data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
                let samp = if data.len() > 1 { m::variance(&data)?.sqrt() } else { f64::NAN };
                let (q1, med, q3) = m::quartiles(&data);
                let (mn, mx) = (data.iter().copied().fold(f64::MAX, f64::min), data.iter().copied().fold(f64::MIN, f64::max));
                for (k, v) in [("x̄", mean), ("Σx", sx), ("Σx²", sx2), ("Sx", samp), ("σx", pop), ("n", n), ("minX", mn), ("Q₁", q1), ("Med", med), ("Q₃", q3), ("maxX", mx)] { self.st.stats.insert(k.into(), v); }
                Ok(vec!["1-Var Stats".into(), format!(" x̄={}", fv(mean)), format!(" Σx={}", fv(sx)), format!(" Σx²={}", fv(sx2)), format!(" Sx={}", fv(samp)),
                    format!(" σx={}", fv(pop)), format!(" n={}", fv(n)), format!(" minX={}", fv(mn)), format!(" Q₁={}", fv(q1)), format!(" Med={}", fv(med)),
                    format!(" Q₃={}", fv(q3)), format!(" maxX={}", fv(mx))])
            }
            "2-Var Stats " => {
                let xs = self.list_arg(args.first(), 0)?;
                let ys = self.list_arg(args.get(1), 1)?;
                if xs.is_empty() { return e("INVALID DIM"); }
                if xs.len() != ys.len() { return e("DIM MISMATCH"); }
                let n = xs.len() as f64;
                let (mx, my) = (m::sum(&xs) / n, m::sum(&ys) / n);
                let sd = |a: &[f64], mm: f64, k: f64| (a.iter().map(|x| (x - mm).powi(2)).sum::<f64>() / k).sqrt();
                let vals: Vec<(&str, f64)> = vec![
                    ("x̄", mx), ("Σx", m::sum(&xs)), ("Σx²", xs.iter().map(|x| x * x).sum()), ("Sx", if n > 1.0 { sd(&xs, mx, n - 1.0) } else { f64::NAN }), ("σx", sd(&xs, mx, n)),
                    ("ȳ", my), ("Σy", m::sum(&ys)), ("Σy²", ys.iter().map(|y| y * y).sum()), ("Sy", if n > 1.0 { sd(&ys, my, n - 1.0) } else { f64::NAN }), ("σy", sd(&ys, my, n)),
                    ("Σxy", xs.iter().zip(&ys).map(|(x, y)| x * y).sum()), ("n", n),
                    ("minX", xs.iter().copied().fold(f64::MAX, f64::min)), ("maxX", xs.iter().copied().fold(f64::MIN, f64::max)),
                    ("minY", ys.iter().copied().fold(f64::MAX, f64::min)), ("maxY", ys.iter().copied().fold(f64::MIN, f64::max)),
                ];
                let mut out = vec!["2-Var Stats".to_string()];
                for (k, v) in vals { self.st.stats.insert(k.into(), v); out.push(format!(" {}={}", k, fv(v))); }
                Ok(out)
            }
            _ => self.regression(name, args),
        }
    }
    fn regression(&mut self, name: &str, args: &[Node]) -> R<Vec<String>> {
        let mut a = args.to_vec();
        let mut yvar = None;
        if let Some(Node::YCall(y, None)) = a.last() { yvar = Some(*y); a.pop(); }
        let xs = self.list_arg(a.first(), 0)?;
        let ys = self.list_arg(a.get(1), 1)?;
        if xs.is_empty() { return e("INVALID DIM"); }
        if xs.len() != ys.len() { return e("DIM MISMATCH"); }
        let nt = |v: f64| num_toks(&fmt_float(v));
        let plus = |v: f64, rest: &[&str]| { let mut t = vec![if v < 0.0 { "-".to_string() } else { "+".to_string() }]; t.extend(nt(v.abs())); t.extend(rest.iter().map(|s| s.to_string())); t };
        let lnx: Vec<f64>;
        let (title, form, coef, eq, r): (&str, &str, Vec<(&str, f64)>, Vec<String>, Option<f64>);
        let f: Box<dyn Fn(f64) -> f64>;
        match name {
            "LinReg(ax+b) " | "LinReg(a+bx) " | "Med-Med " => {
                let (sa, sb) = if name == "Med-Med " {
                    let mut pts: Vec<(f64, f64)> = xs.iter().copied().zip(ys.iter().copied()).collect();
                    pts.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap());
                    let n = pts.len();
                    if n < 3 { return e("DIM MISMATCH"); }
                    let k = n / 3;
                    let sz = match n % 3 { 2 => [k + 1, k, k + 1], 1 => [k, k + 1, k], _ => [k, k, k] };
                    let g = [&pts[..sz[0]], &pts[sz[0]..sz[0] + sz[1]], &pts[sz[0] + sz[1]..]];
                    let md = |s: &[(f64, f64)], i: usize| m::median(&s.iter().map(|p| if i == 0 { p.0 } else { p.1 }).collect::<Vec<_>>()).unwrap();
                    let (x1, y1, x2, y2, x3, y3) = (md(g[0], 0), md(g[0], 1), md(g[1], 0), md(g[1], 1), md(g[2], 0), md(g[2], 1));
                    let sl = (y3 - y1) / (x3 - x1);
                    (sl, ((y1 - sl * x1) + (y2 - sl * x2) + (y3 - sl * x3)) / 3.0)
                } else { let c = m::polyfit(&xs, &ys, 1)?; (c[0], c[1]) };
                f = Box::new(move |x| sa * x + sb);
                if name == "LinReg(a+bx) " {
                    title = "LinReg"; form = "y=a+bx"; coef = vec![("a", sb), ("b", sa)];
                    let mut t = nt(sb); t.extend(plus(sa, &["X"])); eq = t;
                } else {
                    title = if name == "Med-Med " { "Med-Med" } else { "LinReg" }; form = "y=ax+b"; coef = vec![("a", sa), ("b", sb)];
                    let mut t = nt(sa); t.push("X".into()); t.extend(plus(sb, &[])); eq = t;
                }
                r = if name == "Med-Med " { None } else { Some(m::corr(&xs, &ys)) };
            }
            "QuadReg " | "CubicReg " | "QuartReg " => {
                let deg = match name { "QuadReg " => 2, "CubicReg " => 3, _ => 4 };
                let c = m::polyfit(&xs, &ys, deg)?;
                let keys = ["a", "b", "c", "d", "e"];
                coef = c.iter().enumerate().map(|(i, v)| (keys[i], *v)).collect();
                let mut t = vec![];
                for (i, v) in c.iter().enumerate() {
                    let p = deg - i;
                    let p_s = p.to_string();
                    let tail: Vec<&str> = match p { 0 => vec![], 1 => vec!["X"], 2 => vec!["X", "²"], _ => vec!["X", "^", &p_s] };
                    if i == 0 { t.extend(nt(*v)); t.extend(tail.iter().map(|s| s.to_string())); } else { t.extend(plus(*v, &tail)); }
                }
                eq = t;
                let cc = c.clone();
                f = Box::new(move |x| cc.iter().fold(0.0, |s, v| s * x + v));
                title = match deg { 2 => "QuadReg", 3 => "CubicReg", _ => "QuartReg" };
                form = match deg { 2 => "y=ax²+bx+c", 3 => "y=ax³+bx²+cx+d", _ => "y=ax⁴+bx³+…+e" };
                r = None;
            }
            "LnReg " => {
                if xs.iter().any(|x| *x <= 0.0) { return e("DOMAIN"); }
                lnx = xs.iter().map(|x| x.ln()).collect();
                let c = m::polyfit(&lnx, &ys, 1)?;
                let (sa, sb) = (c[1], c[0]);
                f = Box::new(move |x| sa + sb * x.ln());
                title = "LnReg"; form = "y=a+blnx"; coef = vec![("a", sa), ("b", sb)];
                let mut t = nt(sa); t.extend(plus(sb, &["ln(", "X", ")"])); eq = t;
                r = Some(m::corr(&lnx, &ys));
            }
            "ExpReg " => {
                if ys.iter().any(|y| *y <= 0.0) { return e("DOMAIN"); }
                let ly: Vec<f64> = ys.iter().map(|y| y.ln()).collect();
                let c = m::polyfit(&xs, &ly, 1)?;
                let (sa, sb) = (c[1].exp(), c[0].exp());
                f = Box::new(move |x| sa * sb.powf(x));
                title = "ExpReg"; form = "y=a*b^x"; coef = vec![("a", sa), ("b", sb)];
                let mut t = nt(sa); t.push("*".into()); t.extend(nt(sb)); t.push("^".into()); t.push("X".into()); eq = t;
                r = Some(m::corr(&xs, &ly));
            }
            _ => {
                if xs.iter().any(|x| *x <= 0.0) || ys.iter().any(|y| *y <= 0.0) { return e("DOMAIN"); }
                let lx: Vec<f64> = xs.iter().map(|x| x.ln()).collect();
                let ly: Vec<f64> = ys.iter().map(|y| y.ln()).collect();
                let c = m::polyfit(&lx, &ly, 1)?;
                let (sa, sb) = (c[1].exp(), c[0]);
                f = Box::new(move |x| sa * x.powf(sb));
                title = "PwrReg"; form = "y=a*x^b"; coef = vec![("a", sa), ("b", sb)];
                let mut t = nt(sa); t.extend(["*", "X", "^"].iter().map(|s| s.to_string()));
                if sb < 0.0 { t.push("⁻".into()); t.extend(nt(-sb)); } else { t.extend(nt(sb)); }
                eq = t;
                r = Some(m::corr(&lx, &ly));
            }
        }
        for k in ["a", "b", "c", "d"] { self.st.stats.remove(k); }
        let mut lines = vec![title.to_string(), form.to_string()];
        for (k, v) in &coef { self.st.stats.insert(k.to_string(), *v); lines.push(format!("{k}={}", fmt_num(*v))); }
        if let Some(r) = r {
            self.st.stats.insert("r".into(), r); self.st.stats.insert("r²".into(), r * r);
            lines.push(format!("r²={}", fmt_num(r * r))); lines.push(format!("r={}", fmt_num(r)));
        } else {
            let r2 = m::r2(&xs, &ys, &*f);
            self.st.stats.insert("R²".into(), r2);
            lines.push(format!("R²={}", fmt_num(r2)));
        }
        self.st.reg_eq = Some(eq.clone());
        if let Some(y) = yvar { self.st.y[y].t = eq; self.st.y[y].on = true; self.graph.dirty = true; }
        Ok(lines)
    }
    pub fn sort_cmd(&mut self, args: &[Node], asc: bool) -> R<()> {
        let ls: Vec<usize> = args.iter().map(|a| if let Node::LVar(l) = a { Ok(*l) } else { e("SYNTAX") }).collect::<R<_>>()?;
        if ls.is_empty() { return e("SYNTAX"); }
        let key = self.st.lists[ls[0]].clone();
        let mut idx: Vec<usize> = (0..key.len()).collect();
        idx.sort_by(|&i, &j| { let o = key[i].partial_cmp(&key[j]).unwrap(); if asc { o } else { o.reverse() } });
        for l in ls {
            let v = self.st.lists[l].clone();
            if v.len() != key.len() { return e("DIM MISMATCH"); }
            self.st.lists[l] = idx.iter().map(|&i| v[i]).collect();
        }
        self.graph.dirty = true;
        Ok(())
    }

    /* ---------- matrix editor ---------- */
    pub fn mat_edit_open(&mut self, i: usize) {
        self.mat_edit = MatEdit { idx: i, ..Default::default() };
        self.st.mats.entry(MATS[i].into()).or_insert_with(|| vec![vec![0.0]]);
    }
    fn mat(&self) -> &Vec<Vec<f64>> { &self.st.mats[MATS[self.mat_edit.idx]] }
    pub fn mat_render(&mut self) {
        let me = &self.mat_edit;
        let (stage, dim_sel, r0, c0, top, left) = (me.stage, me.dim_sel, me.r, me.c, me.top, me.left);
        let ed = me.ed.clone();
        let mm = self.mat().clone();
        let (rows, cols) = (mm.len(), mm[0].len());
        self.lcd.text(0, 0, &format!("MATRIX{}", MATS[self.mat_edit.idx]), false);
        let (rs, cs) = (rows.to_string(), cols.to_string());
        let cc = 11;
        if stage == 0 {
            if let Some(ed) = &ed {
                let s = tstr(&ed.t);
                let pos = if dim_sel == 0 { cc } else { cc + 3 };
                self.lcd.text(0, pos, &s, false);
                self.lcd.cursor(0, pos + clen(&s) as i32, ' ');
                self.lcd.text(0, if dim_sel == 0 { cc + 3 } else { cc }, if dim_sel == 0 { &cs } else { &rs }, false);
                self.lcd.cell(0, cc + 2, '×', false);
            } else {
                self.lcd.text(0, cc, &rs, false); self.lcd.cell(0, cc + 2, '×', false); self.lcd.text(0, cc + 3, &cs, false);
                let (p, ch) = if dim_sel == 0 { (cc, rs.chars().next().unwrap()) } else { (cc + 3, cs.chars().next().unwrap()) };
                self.lcd.cursor(0, p, ch);
            }
        } else {
            self.lcd.text(0, cc, &rs, false); self.lcd.cell(0, cc + 2, '×', false); self.lcd.text(0, cc + 3, &cs, false);
        }
        for k in 0..6 {
            let i = top + k;
            if i >= rows { break; }
            let row = k as i32 + 1;
            self.lcd.cell(row, 0, '[', false);
            for j in 0..3 {
                let jj = left + j;
                if jj >= cols { break; }
                let s = fmt_fit(mm[i][jj], 4);
                let sel = stage == 1 && i == r0 && jj == c0;
                self.lcd.text(row, 1 + j as i32 * 5 + (4 - clen(&s) as i32), &s, sel);
            }
            if left + 3 >= cols { self.lcd.cell(row, (1 + (cols - left).min(3) as i32 * 5 - 1).min(15), ']', false); }
        }
        if stage == 1 {
            let pre = format!("{},{}=", r0 + 1, c0 + 1);
            if let Some(ed) = &ed { draw_wrapped(&mut self.lcd, 7, &pre, Some(ed), true); }
            else { self.lcd.text(7, 0, &truncate(&format!("{}{}", pre, fmt_num(mm[r0][c0])), 16), false); }
        }
    }
    fn mat_resize(&mut self, r: f64, c: f64) -> R<()> {
        if r.fract() != 0.0 || c.fract() != 0.0 || !(1.0..=99.0).contains(&r) || !(1.0..=99.0).contains(&c) { return e("INVALID DIM"); }
        let old = self.mat().clone();
        let nm: Vec<Vec<f64>> = (0..r as usize).map(|i| (0..c as usize).map(|j| old.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)).collect()).collect();
        self.st.mats.insert(MATS[self.mat_edit.idx].into(), nm);
        Ok(())
    }
    fn mat_commit(&mut self) -> R<()> {
        if let Some(ed) = self.mat_edit.ed.take() {
            if !ed.empty() {
                let v = self.eval_num(&ed.t)?;
                let (rows, cols) = (self.mat().len() as f64, self.mat()[0].len() as f64);
                if self.mat_edit.stage == 0 {
                    if self.mat_edit.dim_sel == 0 { self.mat_resize(v, cols)?; } else { self.mat_resize(rows, v)?; }
                } else {
                    let (r, c, i) = (self.mat_edit.r, self.mat_edit.c, self.mat_edit.idx);
                    self.st.mats.get_mut(MATS[i]).unwrap()[r][c] = v;
                }
            }
        }
        Ok(())
    }
    fn mat_fix(&mut self) {
        let (rows, cols) = (self.mat().len(), self.mat()[0].len());
        let me = &mut self.mat_edit;
        me.r = me.r.min(rows - 1); me.c = me.c.min(cols - 1);
        if me.r < me.top { me.top = me.r; }
        if me.r >= me.top + 6 { me.top = me.r - 5; }
        if me.c < me.left { me.left = me.c; }
        if me.c >= me.left + 3 { me.left = me.c - 2; }
    }
    pub fn mat_key(&mut self, a: &str) -> R<bool> {
        if matches!(a, "#UP" | "#DOWN" | "#LEFT" | "#RIGHT" | "#ENTER") {
            if let Err(err) = self.mat_commit() { self.mat_edit.ed = None; self.error(err, Some(ErrGoto::Back), Some(Box::new(Screen::MatEdit))); return Ok(true); }
            let (rows, cols) = (self.mat().len(), self.mat()[0].len());
            let me = &mut self.mat_edit;
            if me.stage == 0 {
                match a {
                    "#ENTER" | "#RIGHT" => { if me.dim_sel == 0 { me.dim_sel = 1; } else { me.stage = 1; me.r = 0; me.c = 0; } }
                    "#LEFT" => me.dim_sel = 0,
                    "#DOWN" => me.stage = 1,
                    _ => {}
                }
                return Ok(true);
            }
            match a {
                "#ENTER" => { if me.c < cols - 1 { me.c += 1; } else if me.r < rows - 1 { me.r += 1; me.c = 0; } }
                "#UP" => { if me.r == 0 { me.stage = 0; me.dim_sel = 0; } else { me.r -= 1; } }
                "#DOWN" => me.r += 1,
                "#LEFT" => me.c = me.c.saturating_sub(1),
                _ => me.c += 1,
            }
            self.mat_fix();
            return Ok(true);
        }
        if a == "#CLEAR" { self.mat_edit.ed = Some(Line::default()); return Ok(true); }
        if let Some(ed) = &mut self.mat_edit.ed { let mut ins = self.insert; let h = ed.edit(a, &mut ins); return Ok(h || !a.starts_with('#')); }
        if !a.starts_with('#') { let mut l = Line::default(); l.ins(a, true); self.mat_edit.ed = Some(l); return Ok(true); }
        Ok(a == "#DEL")
    }
}

pub fn plot_form(k: usize) -> Form {
    let lists: Vec<&str> = LISTS.to_vec();
    Calc::new_form(vec![
        FRow::Title(format!("Plot{}", k + 1), true),
        opt_row("", &["On", "Off"], FKey::PlotOn(k)),
        opt_row("Type:", &["Scat", "xyLn", "Hist"], FKey::PlotType(k)),
        opt_row("X:", &lists, FKey::PlotX(k)),
        opt_row("Y:", &lists, FKey::PlotY(k)),
        opt_row("Mark:", &["□", "+", "·"], FKey::PlotMark(k)),
    ])
}
