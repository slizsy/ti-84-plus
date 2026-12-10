//! Home screen (8x16 char buffer), command dispatcher, MODE form and form getters/setters.
use crate::calc::*;
use crate::parser::*;
use crate::state::DrawItem;
use crate::value::*;

const ANS_OPS: &[&str] = &["+", "-", "*", "/", "^", "²", "⁻¹", "→", "!", "³", "ᵀ", "°", "ʳ", "%", " nPr ", " nCr ", "ˣ√",
    "▶Frac", "▶Dec", "▶DMS", "=", "≠", ">", "≥", "<", "≤", " and ", " or ", " xor "];

pub struct Home { pub grid: Vec<Vec<char>>, pub row: usize, pub line: Line, pub entry_idx: Option<usize>, pub has_ans: bool, pub prompt: String }

impl Home {
    pub fn new() -> Home { Home { grid: vec![vec![' '; 16]; 8], row: 0, line: Line::default(), entry_idx: None, has_ans: false, prompt: String::new() } }
    pub fn clear(&mut self) { self.grid = vec![vec![' '; 16]; 8]; self.row = 0; }
    pub fn put_row(&mut self, cs: &[char], right: bool) {
        if self.row >= 8 { self.grid.remove(0); self.grid.push(vec![' '; 16]); self.row = 7; }
        let start = if right { 16usize.saturating_sub(cs.len()) } else { 0 };
        for (i, c) in cs.iter().enumerate() { if start + i < 16 { self.grid[self.row][start + i] = *c; } }
        self.row += 1;
    }
    pub fn print_left(&mut self, s: &str) {
        let cs = cells(s);
        if cs.is_empty() { self.put_row(&[], false); return; }
        for ch in cs.chunks(16) { self.put_row(ch, false); }
    }
    pub fn print_right(&mut self, s: &str) {
        let mut cs = cells(s);
        if cs.len() > 16 { cs.truncate(15); cs.push('…'); }
        self.put_row(&cs, true);
    }
    pub fn print_val(&mut self, v: &Val, how: Conv) {
        match v {
            Val::Str(s) => self.print_left(s),
            Val::Mat(_) => {
                let lines = fmt_mat_lines(v, how);
                let w = lines.iter().map(|l| clen(l)).max().unwrap_or(0);
                for l in lines {
                    let mut cs = cells(&l);
                    if w > 16 { cs.truncate(15); cs.push('…'); } else { let mut p = vec![' '; w - cs.len()]; p.extend(cs); cs = p; }
                    self.put_row(&cs, true);
                }
            }
            _ => self.print_right(&fmt_val(v, how)),
        }
    }
    pub fn commit_input(&mut self, pre: &str, toks: &[String]) {
        let s = format!("{}{}", pre, tstr(toks));
        self.print_left(&s);
    }
}

impl Calc {
    pub fn home_render(&mut self) {
        let waiting_run = self.prog.as_ref().map(|p| p.wait.is_none()).unwrap_or(false);
        let active = !waiting_run;
        let pre = self.home.prompt.clone();
        let need = if active { rows_for(&pre, &self.home.line, true) as usize } else { 0 };
        let off = (self.home.row + need).saturating_sub(8);
        for r in 0..8 {
            if let Some(g) = self.home.grid.get(r + off) {
                for c in 0..16 { if g[c] != ' ' { self.lcd.cell(r as i32, c as i32, g[c], false); } }
            }
        }
        if active { draw_wrapped(&mut self.lcd, self.home.row as i32 - off as i32, &pre, Some(&self.home.line), true); }
    }
    pub fn home_ins(&mut self, tok: &str) {
        if self.rcl {
            self.rcl = false;
            if let Ok(Some(t)) = self.recall_toks(tok) { for x in t { self.home.line.ins(&x, self.insert); } }
            return;
        }
        let waiting = self.prog.as_ref().map(|p| p.wait.is_some()).unwrap_or(false);
        if self.home.line.empty() && self.home.has_ans && ANS_OPS.contains(&tok) && !waiting { self.home.line.ins("Ans", self.insert); }
        self.home.line.ins(tok, self.insert);
    }
    pub fn home_key(&mut self, a: &str) -> R<bool> {
        match a {
            "#ENTER" => { self.home_run(); return Ok(true); }
            "#CLEAR" => {
                let waiting = self.prog.is_some();
                if !self.home.line.empty() { self.home.line.clear(); } else if !waiting { self.home.clear(); }
                return Ok(true);
            }
            "#ENTRY" => {
                let n = self.st.entries.len();
                if n == 0 { return Ok(true); }
                let i = match self.home.entry_idx { Some(i) if i > 0 => i - 1, _ => n - 1 };
                self.home.entry_idx = Some(i);
                self.home.line.set(self.st.entries[i].clone());
                return Ok(true);
            }
            "#UP" => { let l = &mut self.home.line; if l.c >= 16 { l.c -= 16; } return Ok(true); }
            "#DOWN" => { let l = &mut self.home.line; l.c = (l.c + 16).min(l.t.len()); return Ok(true); }
            "#SOLVE" => { self.solver_open(); self.show(Screen::Solver); return Ok(true); }
            _ => {}
        }
        if !a.starts_with('#') { self.home_ins(a); return Ok(true); }
        let mut ins = self.insert;
        let h = self.home.line.edit(a, &mut ins);
        self.insert = ins;
        Ok(h)
    }

    pub fn home_run(&mut self) {
        self.insert = false;
        self.home.entry_idx = None;
        let mut toks = self.home.line.t.clone();
        if let Some(p) = &mut self.prog {
            if p.wait == Some(crate::prgm::Wait::Input) {
                let pre = std::mem::take(&mut self.home.prompt);
                self.home.commit_input(&pre, &toks);
                self.home.line.clear();
                p.input = Some(toks);
                p.wait = None;
                return;
            }
        }
        if toks.is_empty() {
            match self.st.entries.last() { Some(t) => toks = t.clone(), None => return }
        } else {
            self.st.entries.push(toks.clone());
            if self.st.entries.len() > 30 { self.st.entries.remove(0); }
        }
        let snap = (self.home.grid.clone(), self.home.row);
        self.home.commit_input("", &toks);
        self.home.line.clear();
        if toks.len() == 1 && toks[0].starts_with("prgm") { let n = toks[0][4..].to_string(); self.prgm_start(&n); return; }
        let mut res = None;
        for st in split_stmts(&toks) {
            if st.is_empty() { continue; }
            match self.run_stmt(&st) {
                Ok(o) => res = Some(o),
                Err(err) => {
                    self.home.grid = snap.0; self.home.row = snap.1;
                    let pos = err.pos;
                    self.error(err, Some(ErrGoto::Home(toks.clone(), pos)), None);
                    return;
                }
            }
        }
        self.home.has_ans = true;
        if let Some(o) = res { self.home_show(o); }
    }
    pub fn home_show(&mut self, o: Out) {
        match o {
            Out::Val(v, conv) => self.home.print_val(&v, conv),
            Out::Done => self.home.print_right("Done"),
            Out::Nothing => {}
            Out::Graph => { self.graph.mode = crate::graph::GMode::Plain; self.show(Screen::Graph); }
            Out::Table => self.show(Screen::Table),
            Out::Lines(l) => {
                if l.len() > 8 { self.show(Screen::Output(Box::new(OutputScr { lines: l, top: 0 }))); }
                else { self.home.clear(); for s in l { self.home.print_left(&s); } }
            }
        }
    }

    /* ---------------- command dispatcher ---------------- */
    pub fn run_cmd(&mut self, name: &str, args: &[Node]) -> R<Out> {
        let evn = |c: &mut Calc, i: usize| -> R<f64> { match args.get(i) { Some(n) => c.ev(n)?.num(), None => e("ARGUMENT") } };
        let running = self.prog.is_some();
        let done = || Ok(Out::Done);
        match name {
            "ClrHome" => { self.home.clear(); Ok(Out::Nothing) }
            "Disp " => {
                for a in args { let v = self.ev(a)?; self.home.print_val(&v, Conv::None); }
                if running { Ok(Out::Nothing) } else { done() }
            }
            "Output(" => {
                let (r, c) = (evn(self, 0)?, evn(self, 1)?);
                let v = match args.get(2) { Some(n) => self.ev(n)?, None => return e("ARGUMENT") };
                if r.fract() != 0.0 || c.fract() != 0.0 || !(1.0..=8.0).contains(&r) || !(1.0..=16.0).contains(&c) { return e("DOMAIN"); }
                let s = fmt_val(&v, Conv::None);
                let (mut rr, mut cc) = (r as usize - 1, c as usize - 1);
                for ch in cells(&s) { if rr > 7 { break; } self.home.grid[rr][cc] = ch; cc += 1; if cc > 15 { cc = 0; rr += 1; } }
                Ok(Out::Nothing)
            }
            "Fill(" => {
                let v = evn(self, 0)?;
                match args.get(1) { Some(Node::LVar(l)) => { let l = *l; self.st.lists[l].iter_mut().for_each(|x| *x = v); } _ => return e("SYNTAX") }
                done()
            }
            "FnOn " | "FnOff " => {
                let on = name == "FnOn ";
                let ns: Vec<f64> = if args.is_empty() { (0..10).map(|n| n as f64).collect() } else { args.iter().map(|a| self.ev(a)?.num()).collect::<R<_>>()? };
                for n in ns { if n.fract() != 0.0 || !(0.0..=9.0).contains(&n) { return e("DOMAIN"); } self.st.y[(n as usize + 9) % 10].on = on; }
                self.graph.dirty = true; done()
            }
            "PlotsOn " | "PlotsOff " => {
                let on = name == "PlotsOn ";
                let ns: Vec<f64> = if args.is_empty() { vec![1.0, 2.0, 3.0] } else { args.iter().map(|a| self.ev(a)?.num()).collect::<R<_>>()? };
                for n in ns { if !(1.0..=3.0).contains(&n) { return e("DOMAIN"); } self.st.plots[n as usize - 1].on = on; }
                self.graph.dirty = true; done()
            }
            "Radian" | "Degree" => { self.st.degree = name == "Degree"; done() }
            "Normal" | "Sci" | "Eng" => { self.st.notation = match name { "Sci" => 1, "Eng" => 2, _ => 0 }; self.sync_mode(); done() }
            "Float" => { self.st.float = -1; self.sync_mode(); done() }
            "Fix " => { let n = evn(self, 0)?; if n.fract() != 0.0 || !(0.0..=9.0).contains(&n) { return e("DOMAIN"); } self.st.float = n as i32; self.sync_mode(); done() }
            "Connected" | "Dot" => { self.st.dot = name == "Dot"; self.graph.dirty = true; done() }
            "GridOn" | "GridOff" => { self.st.grid = name == "GridOn"; self.graph.dirty = true; done() }
            "AxesOn" | "AxesOff" => { self.st.axes = name == "AxesOn"; self.graph.dirty = true; done() }
            "CoordOn" | "CoordOff" => { self.st.coord = name == "CoordOn"; done() }
            "LabelOn" | "LabelOff" => { self.st.label = name == "LabelOn"; done() }
            "ExprOn" | "ExprOff" => { self.st.expr = name == "ExprOn"; done() }
            "DelVar " => {
                for a in args {
                    match a {
                        Node::Var(v) => { self.st.vars.remove(v); }
                        Node::LVar(l) => self.st.lists[*l].clear(),
                        Node::MVar(mi) => { self.st.mats.remove(MATS[*mi]); }
                        _ => return e("SYNTAX"),
                    }
                }
                done()
            }
            "ClrAllLists" => { for l in self.st.lists.iter_mut() { l.clear(); } self.graph.dirty = true; done() }
            "ClrDraw" => { self.st.draw.clear(); self.graph.dirty = true; done() }
            "Line(" => { let v: Vec<f64> = (0..4).map(|i| evn(self, i)).collect::<R<_>>()?; self.add_draw(DrawItem::Line(v[0], v[1], v[2], v[3])) }
            "Horizontal " => { let v = evn(self, 0)?; self.add_draw(DrawItem::H(v)) }
            "Vertical " => { let v = evn(self, 0)?; self.add_draw(DrawItem::V(v)) }
            "Circle(" => { let v: Vec<f64> = (0..3).map(|i| evn(self, i)).collect::<R<_>>()?; self.add_draw(DrawItem::Circle(v[0], v[1], v[2])) }
            "DrawF " => { let n = args.first().cloned().ok_or_else(|| mk("ARGUMENT"))?; self.add_draw(DrawItem::Fn(n)) }
            "DrawInv " => { let n = args.first().cloned().ok_or_else(|| mk("ARGUMENT"))?; self.add_draw(DrawItem::Inv(n)) }
            "Tangent(" => { if args.len() < 2 { return e("ARGUMENT"); } let x = evn(self, 1)?; self.add_draw(DrawItem::Tan(args[0].clone(), x)) }
            "Shade(" => {
                if args.len() < 2 { return e("ARGUMENT"); }
                let a = if args.len() > 2 { Some(evn(self, 2)?) } else { None };
                let b = if args.len() > 3 { Some(evn(self, 3)?) } else { None };
                self.add_draw(DrawItem::Shade(args[0].clone(), args[1].clone(), a, b))
            }
            "Text(" => {
                if args.len() < 3 { return e("ARGUMENT"); }
                let (r, c) = (evn(self, 0)?, evn(self, 1)?);
                let v = self.ev(&args[2])?;
                self.add_draw(DrawItem::Text(r, c, fmt_val(&v, Conv::None)))
            }
            "DispGraph" => { self.graph_validate()?; Ok(Out::Graph) }
            "DispTable" => Ok(Out::Table),
            "ZStandard" | "ZDecimal" | "ZTrig" | "ZSquare" | "ZInteger" | "ZoomStat" | "ZoomFit" | "ZPrevious" | "ZoomSto" | "ZoomRcl" => {
                self.zoom(name)?;
                Ok(Out::Graph)
            }
            "1-Var Stats " | "2-Var Stats " | "LinReg(ax+b) " | "LinReg(a+bx) " | "Med-Med " | "QuadReg " | "CubicReg " | "QuartReg " | "LnReg " | "ExpReg " | "PwrReg " => {
                Ok(Out::Lines(self.stat_cmd(name, args)?))
            }
            "SortA(" | "SortD(" => { self.sort_cmd(args, name == "SortA(")?; done() }
            "ClrList " => {
                for a in args { if let Node::LVar(l) = a { self.st.lists[*l].clear(); } else { return e("SYNTAX"); } }
                self.graph.dirty = true; done()
            }
            "SetUpEditor" => done(),
            _ => e("INVALID"),
        }
    }
    fn add_draw(&mut self, d: DrawItem) -> R<Out> { self.st.draw.push(d); self.graph.dirty = true; Ok(Out::Graph) }

    /* ---------------- form values ---------------- */
    pub fn fget(&self, k: FKey) -> f64 {
        let s = &self.st;
        let b = |x: bool| if x { 0.0 } else { 1.0 };
        match k {
            FKey::Win(n) => s.win.get(n).unwrap_or(0.0),
            FKey::TblStart => s.tbl_start, FKey::TblStep => s.tbl_step,
            FKey::TblAsk => s.tbl_ask as i32 as f64,
            FKey::Fixed => 0.0,
            FKey::Notation => s.notation as f64,
            FKey::Float => (s.float + 1) as f64,
            FKey::Angle => s.degree as i32 as f64,
            FKey::Draw => s.dot as i32 as f64,
            FKey::Coord => b(s.coord), FKey::Grid => 1.0 - b(s.grid), FKey::Axes => b(s.axes),
            FKey::Label => 1.0 - b(s.label), FKey::Expr => b(s.expr),
            FKey::XFact => s.zfact.0, FKey::YFact => s.zfact.1,
            FKey::PlotOn(k) => b(s.plots[k].on), FKey::PlotType(k) => s.plots[k].typ as f64,
            FKey::PlotX(k) => s.plots[k].x as f64, FKey::PlotY(k) => s.plots[k].y as f64, FKey::PlotMark(k) => s.plots[k].mark as f64,
        }
    }
    pub fn fset(&mut self, k: FKey, v: f64) -> R<()> {
        let i = v as usize;
        match k {
            FKey::Win(n) => self.set_special(n, v)?,
            FKey::TblStart => self.st.tbl_start = v,
            FKey::TblStep => { if v == 0.0 { return e("DOMAIN"); } self.st.tbl_step = v; }
            FKey::TblAsk => self.st.tbl_ask = i == 1,
            FKey::Fixed => {}
            FKey::Notation => self.st.notation = i as u8,
            FKey::Float => self.st.float = i as i32 - 1,
            FKey::Angle => self.st.degree = i == 1,
            FKey::Draw => self.st.dot = i == 1,
            FKey::Coord => self.st.coord = i == 0,
            FKey::Grid => self.st.grid = i == 1,
            FKey::Axes => self.st.axes = i == 0,
            FKey::Label => self.st.label = i == 1,
            FKey::Expr => self.st.expr = i == 0,
            FKey::XFact => { if v < 1.0 { return e("DOMAIN"); } self.st.zfact.0 = v; }
            FKey::YFact => { if v < 1.0 { return e("DOMAIN"); } self.st.zfact.1 = v; }
            FKey::PlotOn(k) => self.st.plots[k].on = i == 0,
            FKey::PlotType(k) => self.st.plots[k].typ = i,
            FKey::PlotX(k) => self.st.plots[k].x = i,
            FKey::PlotY(k) => self.st.plots[k].y = i,
            FKey::PlotMark(k) => self.st.plots[k].mark = i,
        }
        self.graph.dirty = true;
        self.sync_mode();
        Ok(())
    }
}

fn opt(label: &str, opts: &[&str], tight: bool, k: FKey) -> FRow { FRow::Opt(label.into(), opts.iter().map(|s| s.to_string()).collect(), tight, k) }
pub fn mode_form() -> Form {
    Calc::new_form(vec![
        opt("", &["NORMAL", "SCI", "ENG"], false, FKey::Notation),
        opt("", &["FLOAT", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9"], true, FKey::Float),
        opt("", &["RADIAN", "DEGREE"], false, FKey::Angle),
        opt("", &["FUNC"], false, FKey::Fixed),
        opt("", &["CONNECTED", "DOT"], false, FKey::Draw),
        opt("", &["SEQUENTIAL"], false, FKey::Fixed),
        opt("", &["REAL"], false, FKey::Fixed),
        opt("", &["FULL"], false, FKey::Fixed),
    ])
}
pub fn opt_row(label: &str, opts: &[&str], k: FKey) -> FRow { opt(label, opts, false, k) }
