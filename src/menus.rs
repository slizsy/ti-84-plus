//! Menu definitions, menu actions, equation solver.
use crate::calc::*;
use crate::mathlib as m;
use crate::parser::*;
use crate::value::*;

#[derive(Clone, Copy, Debug)]
pub enum MenuId {
    Math, Test, Angle, List, Distr, Draw, Vars, VWin, VStat, VTbl, YFunc, FnOnOff, Stat, Matrix, Prgm, PrgmDel,
    Apps, Mem, Reset, ResetC, Link, Catalog, Zoom, Calc, StatPlot,
}
#[derive(Clone, Debug)]
pub enum Action {
    Solver, ListEdit, PrgmExec(String), PrgmEdit(String), PrgmNew, PrgmDel(String), Clock, About, ClearEntries,
    ResetNo, ResetYes, LinkSend, LinkRecv, ZBox, ZoomIn, ZoomOut, Zoom(&'static str), ZoomStoMsg, SetFactors,
    CalcFn(&'static str), PlotEdit(usize), MatEdit(usize),
}
#[derive(Clone, Debug)]
pub enum Act { Tok(String), Sub(MenuId), Do(Action) }
#[derive(Clone, Debug)]
pub struct Item { pub l: String, pub act: Act }

fn t(s: &str) -> Item { Item { l: s.trim().to_string(), act: Act::Tok(s.to_string()) } }
fn tl(l: &str, s: &str) -> Item { Item { l: l.into(), act: Act::Tok(s.into()) } }
fn sub(l: &str, id: MenuId) -> Item { Item { l: l.into(), act: Act::Sub(id) } }
fn act(l: &str, a: Action) -> Item { Item { l: l.into(), act: Act::Do(a) } }
fn toks(v: &[&str]) -> Vec<Item> { v.iter().map(|s| t(s)).collect() }
fn tab(n: &str, items: Vec<Item>) -> (String, Vec<Item>) { (n.into(), items) }

impl Calc {
    pub fn menu_tabs(&self, id: MenuId, parent: &Screen) -> Vec<(String, Vec<Item>)> {
        use MenuId::*;
        match id {
            Math => vec![
                tab("MATH", { let mut v = toks(&["▶Frac", "▶Dec", "³", "³√(", "ˣ√", "fMin(", "fMax(", "nDeriv(", "fnInt("]); v.push(act("Solver...", Action::Solver)); v }),
                tab("NUM", toks(&["abs(", "round(", "iPart(", "fPart(", "int(", "min(", "max(", "lcm(", "gcd("])),
                tab("CPX", toks(&["conj(", "real(", "imag(", "angle(", "abs("])),
                tab("PRB", vec![t("rand"), tl("nPr", " nPr "), tl("nCr", " nCr "), t("!"), t("randInt("), t("randNorm("), t("randBin(")]),
            ],
            Test => vec![
                tab("TEST", toks(&["=", "≠", ">", "≥", "<", "≤"])),
                tab("LOGIC", vec![tl("and", " and "), tl("or", " or "), tl("xor", " xor "), t("not(")]),
            ],
            Angle => vec![tab("ANGLE", toks(&["°", "ʳ", "▶DMS", "R▶Pr(", "R▶Pθ(", "P▶Rx(", "P▶Ry("]))],
            List => vec![
                tab("NAMES", toks(&LISTS)),
                tab("OPS", toks(&["SortA(", "SortD(", "dim(", "Fill(", "seq(", "cumSum(", "ΔList(", "augment("])),
                tab("MATH", toks(&["min(", "max(", "mean(", "median(", "sum(", "prod(", "stdDev(", "variance("])),
            ],
            Distr => vec![tab("DISTR", toks(&["normalpdf(", "normalcdf(", "invNorm(", "binompdf(", "binomcdf(", "poissonpdf(", "poissoncdf(", "geometpdf(", "geometcdf("]))],
            Draw => vec![tab("DRAW", toks(&["ClrDraw", "Line(", "Horizontal ", "Vertical ", "Tangent(", "DrawF ", "Shade(", "DrawInv ", "Circle(", "Text("]))],
            Vars => vec![
                tab("VARS", vec![sub("Window...", VWin), sub("Statistics...", VStat), sub("Table...", VTbl)]),
                tab("Y-VARS", vec![sub("Function...", YFunc), sub("On/Off...", FnOnOff)]),
            ],
            VWin => vec![tab("X/Y", toks(&["Xmin", "Xmax", "Xscl", "Ymin", "Ymax", "Yscl", "Xres", "ΔX", "ΔY", "XFact", "YFact"]))],
            VStat => vec![
                tab("XY", toks(&["n", "x̄", "Sx", "σx", "ȳ", "Sy", "σy", "minX", "maxX", "minY", "maxY"])),
                tab("Σ", toks(&["Σx", "Σx²", "Σy", "Σy²", "Σxy"])),
                tab("EQ", toks(&["RegEQ", "a", "b", "c", "d", "r", "r²", "R²"])),
                tab("PTS", toks(&["Q₁", "Med", "Q₃"])),
            ],
            VTbl => vec![tab("TABLE", toks(&["TblStart", "ΔTbl"]))],
            YFunc => vec![tab("FUNCTION", toks(&YN))],
            FnOnOff => vec![tab("ON/OFF", toks(&["FnOn ", "FnOff "]))],
            Stat => vec![
                tab("EDIT", vec![act("Edit...", Action::ListEdit), t("SortA("), t("SortD("), t("ClrList "), t("SetUpEditor")]),
                tab("CALC", toks(&["1-Var Stats ", "2-Var Stats ", "Med-Med ", "LinReg(ax+b) ", "QuadReg ", "CubicReg ", "QuartReg ", "LinReg(a+bx) ", "LnReg ", "ExpReg ", "PwrReg "])),
            ],
            Matrix => {
                let lab = |i: usize| match self.st.mats.get(MATS[i]) { Some(mm) => format!("{} {}×{}", MATS[i], mm.len(), mm[0].len()), None => MATS[i].to_string() };
                vec![
                    tab("NAMES", (0..10).map(|i| tl(&lab(i), MATS[i])).collect()),
                    tab("MATH", toks(&["det(", "ᵀ", "dim(", "identity(", "randM(", "augment(", "rref(", "ref("])),
                    tab("EDIT", (0..10).map(|i| act(&lab(i), Action::MatEdit(i))).collect()),
                ]
            }
            Prgm => {
                let names: Vec<String> = self.st.progs.keys().cloned().collect();
                if matches!(parent, Screen::PrgmEdit) {
                    let mut ctl = toks(&["If ", "Then", "Else", "For(", "While ", "Repeat ", "End", "Pause ", "Lbl ", "Goto ", "Return", "Stop", "DelVar "]);
                    ctl.extend(names.iter().map(|n| tl(&format!("prgm{n}"), &format!("prgm{n}"))));
                    vec![tab("CTL", ctl), tab("I/O", toks(&["Input ", "Prompt ", "Disp ", "DispGraph", "DispTable", "Output(", "getKey", "ClrHome"]))]
                } else {
                    vec![
                        tab("EXEC", names.iter().map(|n| act(n, Action::PrgmExec(n.clone()))).collect()),
                        tab("EDIT", names.iter().map(|n| act(n, Action::PrgmEdit(n.clone()))).collect()),
                        tab("NEW", vec![act("Create New", Action::PrgmNew), sub("Delete...", PrgmDel)]),
                    ]
                }
            }
            PrgmDel => vec![tab("DELETE", self.st.progs.keys().map(|n| act(n, Action::PrgmDel(n.clone()))).collect())],
            Apps => vec![tab("APPLICATIONS", vec![act("Solver...", Action::Solver), act("Clock", Action::Clock), act("About", Action::About)])],
            Mem => vec![tab("MEMORY", vec![act("About", Action::About), act("Clear Entries", Action::ClearEntries), tl("ClrAllLists", "ClrAllLists"), sub("Reset...", Reset)])],
            Reset => vec![tab("RAM", vec![sub("All RAM...", ResetC)])],
            ResetC => vec![tab("RESET RAM", vec![act("No", Action::ResetNo), act("Reset", Action::ResetYes)])],
            Link => vec![tab("SEND", vec![act("Copy to clipbd", Action::LinkSend)]), tab("RECEIVE", vec![act("Paste from clp", Action::LinkRecv)])],
            Catalog => {
                let mut all: Vec<&str> = FN_NAMES.to_vec();
                all.extend_from_slice(CMD_NAMES);
                all.extend_from_slice(&["Ans", "π", "e", "rand", "getKey", " and ", " or ", " xor ", " nPr ", " nCr ", "▶Frac", "▶Dec", "▶DMS"]);
                all.sort_by_key(|s| { let k = s.trim().trim_start_matches(|c: char| !c.is_ascii_alphabetic()).to_uppercase(); if k.is_empty() { format!("~{s}") } else { k } });
                all.dedup();
                vec![tab("CATALOG", all.iter().map(|s| t(s)).collect())]
            }
            Zoom => vec![
                tab("ZOOM", vec![act("ZBox", Action::ZBox), act("Zoom In", Action::ZoomIn), act("Zoom Out", Action::ZoomOut),
                    act("ZDecimal", Action::Zoom("ZDecimal")), act("ZSquare", Action::Zoom("ZSquare")), act("ZStandard", Action::Zoom("ZStandard")),
                    act("ZTrig", Action::Zoom("ZTrig")), act("ZInteger", Action::Zoom("ZInteger")), act("ZoomStat", Action::Zoom("ZoomStat")), act("ZoomFit", Action::Zoom("ZoomFit"))]),
                tab("MEMORY", vec![act("ZPrevious", Action::Zoom("ZPrevious")), act("ZoomSto", Action::ZoomStoMsg), act("ZoomRcl", Action::Zoom("ZoomRcl")), act("SetFactors...", Action::SetFactors)]),
            ],
            Calc => vec![tab("CALCULATE", vec![act("value", Action::CalcFn("value")), act("zero", Action::CalcFn("zero")), act("minimum", Action::CalcFn("minimum")),
                act("maximum", Action::CalcFn("maximum")), act("intersect", Action::CalcFn("intersect")), act("dy/dx", Action::CalcFn("dydx")), act("∫f(x)dx", Action::CalcFn("integral"))])],
            StatPlot => {
                let ty = ["Scat", "xyLn", "Hist"];
                let mut v: Vec<Item> = (0..3).map(|k| {
                    let p = &self.st.plots[k];
                    act(&format!("Plot{}…{}{}{}{}", k + 1, if p.on { "On " } else { "Off" }, &ty[p.typ][..1], LISTS[p.x], LISTS[p.y]), Action::PlotEdit(k))
                }).collect();
                v.push(t("PlotsOff ")); v.push(t("PlotsOn "));
                vec![tab("STAT PLOTS", v)]
            }
        }
    }

    pub fn do_action(&mut self, a: Action, parent: Box<Screen>) -> R<()> {
        match a {
            Action::Solver => { self.solver_open(); self.show(Screen::Solver); }
            Action::ListEdit => { self.list_edit.ed = None; self.list_edit.on_head = false; self.show(Screen::ListEdit); }
            Action::PrgmExec(n) => { self.show(Screen::Home); self.home_ins(&format!("prgm{n}")); }
            Action::PrgmEdit(n) => { self.prgm_edit_open(&n, 0); self.show(Screen::PrgmEdit); }
            Action::PrgmNew => { self.alpha = true; self.alpha_lock = true; self.show(Screen::NamePrompt(Box::new(Line::default()))); }
            Action::PrgmDel(n) => { self.st.progs.remove(&n); self.save(); self.show(Screen::Home); }
            Action::Clock => {
                let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
                let off = crate::local_offset_secs();
                let (y, mo, d, h, mi, s) = civil(secs + off);
                self.show(Screen::Output(Box::new(OutputScr { lines: vec!["CLOCK".into(), "".into(), format!("{y}/{mo:02}/{d:02}"), format!("{h:02}:{mi:02}:{s:02}")], top: 0 })));
            }
            Action::About => self.show(Screen::Output(Box::new(OutputScr { lines: vec!["GX-84 Plus".into(), "Native Ed. 1.0".into(), "".into(), "Graphing calc".into(), "written in Rust".into(), "".into(), "Ctrl+wheel=size".into(), "Right-click=menu".into()], top: 0 }))),
            Action::ClearEntries => { self.st.entries.clear(); self.show(Screen::Home); self.home.print_right("Done"); }
            Action::ResetNo => self.show(Screen::Home),
            Action::ResetYes => {
                let (scale, top, pos) = (self.st.scale, self.st.topmost, self.st.pos);
                self.st = crate::state::State::default();
                self.st.scale = scale; self.st.topmost = top; self.st.pos = pos;
                self.sync_mode(); self.graph.dirty = true; self.save();
                self.home.clear(); self.home.line.clear();
                self.show(Screen::Home); self.home.print_left("RAM cleared");
            }
            Action::LinkSend => { self.save(); self.clip_out = serde_json::to_string(&self.st).ok(); self.show(Screen::Home); self.home.print_left("Sent to clipbd"); }
            Action::LinkRecv => { self.clip_in_req = true; self.show(Screen::Home); }
            Action::ZBox => { self.graph_open(None); self.graph.mode = crate::graph::GMode::ZBox(None); }
            Action::ZoomIn => { self.graph_open(None); self.graph.mode = crate::graph::GMode::ZoomIn; }
            Action::ZoomOut => { self.graph_open(None); self.graph.mode = crate::graph::GMode::ZoomOut; }
            Action::Zoom(z) => { self.zoom(z)?; self.graph_open(None); }
            Action::ZoomStoMsg => { self.zoom("ZoomSto")?; self.show(Screen::Home); self.home.print_left("ZoomSto"); self.home.print_right("Done"); }
            Action::SetFactors => self.show(Screen::Form(Box::new(Calc::new_form(vec![
                FRow::Title("ZOOM FACTORS".into(), false), FRow::Num("XFact".into(), FKey::XFact), FRow::Num("YFact".into(), FKey::YFact)])))),
            Action::CalcFn(k) => self.start_calc(k),
            Action::PlotEdit(k) => self.show(Screen::Form(Box::new(crate::stat::plot_form(k)))),
            Action::MatEdit(i) => { self.mat_edit_open(i); self.show(Screen::MatEdit); }
        }
        let _ = parent;
        Ok(())
    }

    /* ---------------- solver ---------------- */
    pub fn solver_open(&mut self) {
        let s = &mut self.solver;
        s.ed = None; s.lr = None; s.solved = None;
        s.eq.set(self.st.solver_eq.clone());
        s.stage = if s.eq.empty() { 0 } else { 1 };
        if s.stage == 1 { self.solver_scan(); }
    }
    fn solver_scan(&mut self) {
        let mut seen: Vec<String> = vec![];
        for tk in &self.solver.eq.t { if is_var(tk) && !seen.contains(tk) { seen.push(tk.clone()); } }
        self.solver.vars = seen;
        self.solver.sel = 0;
    }
    pub fn solver_render(&mut self) {
        if self.solver.stage == 0 {
            self.lcd.text(0, 0, "EQUATION SOLVER", false);
            let eq = self.solver.eq.clone();
            draw_wrapped(&mut self.lcd, 1, "eqn:0=", Some(&eq), true);
            return;
        }
        let head = format!("0={}", tstr(&self.solver.eq.t));
        let head = if clen(&head) > 16 { format!("{}…", truncate(&head, 15)) } else { head };
        self.lcd.text(0, 0, &head, false);
        let n = self.solver.vars.len() + 1;
        let top = self.solver.sel.saturating_sub(5);
        for k in 0..6 {
            let i = top + k;
            if i >= n { break; }
            let row = k as i32 + 1;
            if i == n - 1 {
                let s = format!("bound={{{},{}}}", fmt_fit(self.st.solver_lo, 6), fmt_fit(self.st.solver_hi, 6));
                self.lcd.text(row, 0, &s, false);
                continue;
            }
            let v = self.solver.vars[i].clone();
            let label = format!("{}{}=", if self.solver.solved.as_deref() == Some(&v) { "▪" } else { "" }, v);
            let active = i == self.solver.sel;
            if active && self.solver.ed.is_some() {
                let ed = self.solver.ed.clone();
                draw_wrapped(&mut self.lcd, row, &label, ed.as_ref(), true);
            } else {
                let val = fmt_float(self.get_var(&v));
                self.lcd.text(row, 0, &format!("{label}{val}"), false);
                if active { self.lcd.cursor(row, clen(&label) as i32, cells(&val)[0]); }
            }
        }
        if let Some(lr) = self.solver.lr { self.lcd.text(7, 0, &format!("▪left-rt={}", fmt_fit(lr, 7)), false); }
    }
    fn solver_commit(&mut self) -> R<()> {
        if let Some(ed) = self.solver.ed.take() {
            if !ed.empty() && self.solver.sel < self.solver.vars.len() {
                let v = self.eval_num(&ed.t)?;
                let name = self.solver.vars[self.solver.sel].clone();
                self.st.vars.insert(name, v);
            }
        }
        Ok(())
    }
    pub fn solver_key(&mut self, a: &str) -> R<bool> {
        if self.solver.stage == 0 {
            match a {
                "#ENTER" => { if !self.solver.eq.empty() { self.st.solver_eq = self.solver.eq.t.clone(); self.solver_scan(); self.solver.stage = 1; } }
                "#CLEAR" => self.solver.eq.clear(),
                "#UP" | "#DOWN" => {}
                _ => { let mut ins = self.insert; let h = self.solver.eq.edit(a, &mut ins); self.insert = ins; return Ok(h); }
            }
            return Ok(true);
        }
        let n = self.solver.vars.len() + 1;
        let on_var = self.solver.sel < self.solver.vars.len();
        let r: R<bool> = (|| {
            match a {
                "#UP" => { self.solver_commit()?; if self.solver.sel == 0 { self.solver.stage = 0; } else { self.solver.sel -= 1; } return Ok(true); }
                "#DOWN" | "#ENTER" => { self.solver_commit()?; self.solver.sel = (self.solver.sel + 1).min(n - 1); return Ok(true); }
                "#SOLVE" => {
                    self.solver_commit()?;
                    if !on_var { return Ok(true); }
                    let v = self.solver.vars[self.solver.sel].clone();
                    let eq = self.solver.eq.t.clone();
                    let ast = parse_expr(&eq)?;
                    let guess = self.get_var(&v);
                    let (lo, hi) = (self.st.solver_lo, self.st.solver_hi);
                    let mut f = |x: f64| { self.st.vars.insert(v.clone(), x); match self.ev(&ast) { Ok(Val::Num(y)) => y, _ => f64::NAN } };
                    let x = m::solve(&mut f, guess, lo, hi)?;
                    let lr = f(x);
                    self.st.vars.insert(v.clone(), x);
                    self.solver.lr = Some(lr);
                    self.solver.solved = Some(v);
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        })();
        match r {
            Ok(true) => return Ok(true),
            Err(err) => { self.solver.ed = None; self.error(err, Some(ErrGoto::Back), Some(Box::new(Screen::Solver))); return Ok(true); }
            _ => {}
        }
        if !on_var { return Ok(!a.starts_with('#')); }
        if a == "#CLEAR" { self.solver.ed = Some(Line::default()); return Ok(true); }
        if let Some(ed) = &mut self.solver.ed { let mut ins = self.insert; let h = ed.edit(a, &mut ins); self.insert = ins; return Ok(h); }
        if !a.starts_with('#') { let mut l = Line::default(); l.ins(a, true); self.solver.ed = Some(l); return Ok(true); }
        Ok(false)
    }
}

#[derive(Default)]
pub struct Solver { pub eq: Line, pub stage: u8, pub vars: Vec<String>, pub sel: usize, pub ed: Option<Line>, pub lr: Option<f64>, pub solved: Option<String> }

/// unix seconds -> (y, m, d, h, mi, s)
fn civil(t: i64) -> (i64, u32, u32, i64, i64, i64) {
    let days = t.div_euclid(86400);
    let rem = t.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if mo <= 2 { 1 } else { 0 };
    (y, mo, d, rem / 3600, rem % 3600 / 60, rem % 60)
}
