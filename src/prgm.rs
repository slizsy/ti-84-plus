//! Programs: name prompt, editor, and a step-based interpreter.
use crate::calc::*;
use crate::parser::*;
use crate::value::*;

#[derive(Default)]
pub struct PrgmEdit { pub name: String, pub lines: Vec<Line>, pub cur: usize, pub top: usize }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wait { Pause, Input }
enum Blk { If { end: usize }, For { v: String, to: f64, step: f64, body: usize }, While { start: usize }, Repeat { cond: Vec<String>, body: usize } }
struct Frame { name: String, st: Vec<(Vec<String>, usize)>, pc: usize, stack: Vec<Blk> }
pub struct ProgRun {
    frames: Vec<Frame>,
    pub wait: Option<Wait>,
    pub brk: bool,
    pub input: Option<Vec<String>>,
    targets: Vec<Vec<String>>,
    last_val: Option<Val>,
}
enum Flow { Go, Wait, Done }

fn split_args(toks: &[String]) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = vec![vec![]];
    let (mut d, mut q) = (0i32, false);
    for t in toks {
        if t == "\"" { q = !q; }
        if !q {
            if t == "(" || t == "{" || t == "[" || (t.len() > 1 && t.ends_with('(')) { d += 1; }
            else if t == ")" || t == "}" || t == "]" { d -= 1; if d < 0 { d = 0; continue; } }
            else if t == "," && d == 0 { out.push(vec![]); continue; }
        }
        out.last_mut().unwrap().push(t.clone());
    }
    if out.last().map(|v| v.is_empty()).unwrap_or(false) && out.len() > 1 { out.pop(); }
    out
}

impl Calc {
    /* ---------- name prompt ---------- */
    pub fn name_key(&mut self, l: &mut Line, a: &str) -> bool {
        match a {
            "#ENTER" => {
                let name = tstr(&l.t);
                self.alpha = false; self.alpha_lock = false;
                if name.is_empty() { self.show(Screen::Home); return true; }
                self.st.progs.entry(name.clone()).or_insert_with(|| vec![vec![]]);
                self.save();
                self.prgm_edit_open(&name, 0);
                self.show(Screen::PrgmEdit);
            }
            "#DEL" => l.del(),
            "#CLEAR" | "#QUIT" => { self.alpha = false; self.alpha_lock = false; self.show(Screen::Home); }
            _ if !a.starts_with('#') => {
                let ch = a.chars().next().unwrap_or(' ');
                let ok = a.chars().count() == 1 && (ch.is_ascii_uppercase() || ch == 'θ' || (ch.is_ascii_digit() && !l.t.is_empty()));
                if ok && l.t.len() < 8 { l.ins(a, true); }
            }
            _ => {}
        }
        true
    }

    /* ---------- editor ---------- */
    pub fn prgm_edit_open(&mut self, name: &str, line: usize) {
        let src = self.st.progs.get(name).cloned().unwrap_or_else(|| vec![vec![]]);
        let mut lines: Vec<Line> = src.into_iter().map(|t| Line { t, c: 0 }).collect();
        if lines.is_empty() { lines.push(Line::default()); }
        let cur = line.min(lines.len() - 1);
        self.prgm_edit = PrgmEdit { name: name.into(), lines, cur, top: 0 };
    }
    fn prgm_save(&mut self) {
        let pe = &self.prgm_edit;
        self.st.progs.insert(pe.name.clone(), pe.lines.iter().map(|l| l.t.clone()).collect());
    }
    pub fn prgm_edit_render(&mut self) {
        let name = self.prgm_edit.name.clone();
        self.lcd.text(0, 0, &format!("PROGRAM:{name}"), false);
        let pe = &mut self.prgm_edit;
        if pe.cur < pe.top { pe.top = pe.cur; }
        loop {
            let r: i32 = 1 + (pe.top..=pe.cur).map(|i| rows_for(":", &pe.lines[i], i == pe.cur)).sum::<i32>();
            if r <= 8 || pe.top == pe.cur { break; }
            pe.top += 1;
        }
        let lines = pe.lines.clone();
        let (top, cur) = (pe.top, pe.cur);
        let mut r = 1;
        let mut i = top;
        while i < lines.len() && r < 8 { r += draw_wrapped(&mut self.lcd, r, ":", Some(&lines[i]), i == cur); i += 1; }
    }
    pub fn prgm_edit_key(&mut self, a: &str) -> R<bool> {
        let pe = &mut self.prgm_edit;
        let n = pe.lines.len();
        match a {
            "#UP" => { if pe.cur > 0 { let c = pe.lines[pe.cur].c; pe.cur -= 1; pe.lines[pe.cur].c = c.min(pe.lines[pe.cur].t.len()); } self.insert = false; }
            "#DOWN" => { if pe.cur + 1 < n { let c = pe.lines[pe.cur].c; pe.cur += 1; pe.lines[pe.cur].c = c.min(pe.lines[pe.cur].t.len()); } self.insert = false; }
            "#ENTER" => {
                if self.insert || pe.cur + 1 == n { pe.lines.insert(pe.cur + 1, Line::default()); }
                pe.cur += 1; pe.lines[pe.cur].c = 0;
                self.prgm_save();
            }
            "#DEL" => {
                if pe.lines[pe.cur].empty() && n > 1 { pe.lines.remove(pe.cur); if pe.cur >= pe.lines.len() { pe.cur -= 1; } }
                else { pe.lines[pe.cur].del(); }
                self.prgm_save();
            }
            "#CLEAR" => { pe.lines[pe.cur].clear(); self.prgm_save(); }
            "#QUIT" => { self.prgm_save(); self.save(); return Ok(false); }
            _ if !a.starts_with('#') => self.prgm_edit_ins(a),
            _ => {
                let mut ins = self.insert;
                let h = pe.lines[pe.cur].edit(a, &mut ins);
                self.insert = ins;
                return Ok(h);
            }
        }
        Ok(true)
    }
    pub fn prgm_edit_ins(&mut self, t: &str) {
        let cur = self.prgm_edit.cur;
        if self.rcl {
            self.rcl = false;
            if let Ok(Some(ts)) = self.recall_toks(t) { for x in ts { self.prgm_edit.lines[cur].ins(&x, self.insert); } }
        } else { self.prgm_edit.lines[cur].ins(t, self.insert); }
        self.prgm_save();
    }

    /* ---------- interpreter ---------- */
    fn load_frame(&self, name: &str) -> R<Frame> {
        let src = self.st.progs.get(name).ok_or_else(|| mk("UNDEFINED"))?;
        let mut st = vec![];
        for (li, toks) in src.iter().enumerate() { for s in split_stmts(toks) { st.push((s, li)); } }
        Ok(Frame { name: name.into(), st, pc: 0, stack: vec![] })
    }
    pub fn prgm_start(&mut self, name: &str) {
        match self.load_frame(name) {
            Ok(f) => self.prog = Some(ProgRun { frames: vec![f], wait: None, brk: false, input: None, targets: vec![], last_val: None }),
            Err(err) => self.error(err, None, None),
        }
    }
    fn find_end(st: &[(Vec<String>, usize)], from: usize) -> R<(usize, Option<usize>)> {
        let (mut d, mut els) = (0, None);
        let mut i = from;
        while i < st.len() {
            let h = st[i].0.first().map(|s| s.as_str()).unwrap_or("");
            if h == "If " && st.get(i + 1).and_then(|s| s.0.first()).map(|s| s == "Then").unwrap_or(false) { d += 1; i += 2; continue; }
            match h {
                "For(" | "While " | "Repeat " => d += 1,
                "Else" if d == 0 && els.is_none() => els = Some(i),
                "End" => { if d == 0 { return Ok((i, els)); } d -= 1; }
                _ => {}
            }
            i += 1;
        }
        e("SYNTAX")
    }
    fn prompt_input(&mut self, prompt: String) {
        self.show(Screen::Home);
        self.home.prompt = prompt;
        self.home.line.clear();
        if let Some(p) = &mut self.prog { p.wait = Some(Wait::Input); }
    }

    /// run up to `budget` statements; called from the UI timer
    pub fn prgm_tick(&mut self, budget: usize) {
        if self.prog.is_none() { return; }
        let r = self.prgm_run(budget);
        self.commit_pending();
        match r {
            Ok(true) => {
                let p = self.prog.take().unwrap();
                self.home.prompt.clear();
                if matches!(self.scr, Screen::Home) {
                    match p.last_val { Some(v) if !v.is_str() => self.home.print_val(&v, Conv::None), _ => self.home.print_right("Done") }
                }
            }
            Ok(false) => {}
            Err(err) => {
                self.prog = None;
                self.home.prompt.clear();
                if err.kind == "STOP" { return; }
                self.error(err, None, None);
            }
        }
        self.commit_pending();
    }
    fn commit_pending(&mut self) {
        if let Some(n) = self.next.take() { self.scr = n; }
    }
    /// Ok(true) = finished
    fn prgm_run(&mut self, budget: usize) -> R<bool> {
        {
            let p = self.prog.as_mut().unwrap();
            if p.brk { return e("BREAK"); }
            if p.wait.is_some() { return Ok(false); }
        }
        if let Some(toks) = self.prog.as_mut().unwrap().input.take() {
            let (name, li) = { let f = self.prog.as_ref().unwrap().frames.last().unwrap(); (f.name.clone(), f.st[f.pc].1) };
            let tag = |mut e: CalcErr| { if e.prog.is_none() { e.prog = Some((name.clone(), li)); } e };
            let v = self.eval_tokens(&toks).map_err(tag)?;
            let target = self.prog.as_mut().unwrap().targets.remove(0);
            let mut p = Parser::new(&target);
            let t = p.target().map_err(tag)?;
            self.store(&t, &v).map_err(tag)?;
            let next = self.prog.as_ref().unwrap().targets.first().cloned();
            match next {
                Some(nt) => { self.prompt_input(format!("{}=?", tstr(&nt))); return Ok(false); }
                None => { self.prog.as_mut().unwrap().frames.last_mut().unwrap().pc += 1; }
            }
        }
        for _ in 0..budget {
            match self.prgm_step()? {
                Flow::Go => {}
                Flow::Wait => return Ok(false),
                Flow::Done => return Ok(true),
            }
            if self.prog.as_ref().map(|p| p.brk).unwrap_or(false) { return e("BREAK"); }
        }
        Ok(false)
    }
    fn prgm_step(&mut self) -> R<Flow> {
        let p = self.prog.as_mut().unwrap();
        let f = match p.frames.last_mut() { Some(f) => f, None => return Ok(Flow::Done) };
        if f.pc >= f.st.len() { p.frames.pop(); if p.frames.is_empty() { return Ok(Flow::Done); } p.frames.last_mut().unwrap().pc += 1; return Ok(Flow::Go); }
        let (t, li) = f.st[f.pc].clone();
        let name = f.name.clone();
        let r = self.exec_stmt(&t);
        r.map_err(|mut e| { if e.prog.is_none() && e.kind != "STOP" { e.prog = Some((name, li)); e.pos = None; } e })
    }
    fn exec_stmt(&mut self, t: &[String]) -> R<Flow> {
        let h = t.first().map(|s| s.as_str()).unwrap_or("");
        let rest = if t.is_empty() { &t[..] } else { &t[1..] };
        macro_rules! fr { () => { self.prog.as_mut().unwrap().frames.last_mut().unwrap() } }
        match h {
            "" | "Then" | "Lbl " => { fr!().pc += 1; }
            "If " => {
                let c = self.eval_num(rest)? != 0.0;
                let f = fr!();
                let then = f.st.get(f.pc + 1).and_then(|s| s.0.first()).map(|s| s == "Then").unwrap_or(false);
                if then {
                    let (end, els) = Self::find_end(&f.st, f.pc + 2)?;
                    if c { f.stack.push(Blk::If { end }); f.pc += 2; }
                    else if let Some(el) = els { f.stack.push(Blk::If { end }); f.pc = el + 1; }
                    else { f.pc = end + 1; }
                } else { f.pc += if c { 1 } else { 2 }; }
            }
            "Else" => {
                let f = fr!();
                match f.stack.pop() { Some(Blk::If { end }) => f.pc = end + 1, _ => return e("SYNTAX") }
            }
            "End" => {
                let top = match fr!().stack.pop() { Some(b) => b, None => return e("SYNTAX") };
                match top {
                    Blk::If { .. } => fr!().pc += 1,
                    Blk::For { v, to, step, body } => {
                        let nv = self.get_var(&v) + step;
                        self.st.vars.insert(v.clone(), nv);
                        let f = fr!();
                        if if step > 0.0 { nv <= to } else { nv >= to } { f.stack.push(Blk::For { v, to, step, body }); f.pc = body; } else { f.pc += 1; }
                    }
                    Blk::While { start } => fr!().pc = start,
                    Blk::Repeat { cond, body } => {
                        let c = self.eval_num(&cond)? != 0.0;
                        let f = fr!();
                        if c { f.pc += 1; } else { f.stack.push(Blk::Repeat { cond, body }); f.pc = body; }
                    }
                }
            }
            "For(" => {
                let a = split_args(rest);
                if a.len() < 3 || a[0].len() != 1 || !is_var(&a[0][0]) { return e("SYNTAX"); }
                let v = a[0][0].clone();
                let (b, en) = (self.eval_num(&a[1])?, self.eval_num(&a[2])?);
                let s = if a.len() > 3 { self.eval_num(&a[3])? } else { 1.0 };
                if s == 0.0 { return e("INCREMENT"); }
                self.st.vars.insert(v.clone(), b);
                let f = fr!();
                let (end, _) = Self::find_end(&f.st, f.pc + 1)?;
                if if s > 0.0 { b <= en } else { b >= en } { f.stack.push(Blk::For { v, to: en, step: s, body: f.pc + 1 }); f.pc += 1; } else { f.pc = end + 1; }
            }
            "While " => {
                let c = self.eval_num(rest)? != 0.0;
                let f = fr!();
                let (end, _) = Self::find_end(&f.st, f.pc + 1)?;
                if c { f.stack.push(Blk::While { start: f.pc }); f.pc += 1; } else { f.pc = end + 1; }
            }
            "Repeat " => { let f = fr!(); f.stack.push(Blk::Repeat { cond: rest.to_vec(), body: f.pc + 1 }); f.pc += 1; }
            "Goto " => {
                let lab = tstr(rest);
                let f = fr!();
                let i = f.st.iter().position(|s| s.0.first().map(|x| x == "Lbl ").unwrap_or(false) && tstr(&s.0[1..]) == lab).ok_or_else(|| mk("LABEL"))?;
                f.pc = i + 1;
            }
            "Stop" => return e("STOP"),
            "Return" => { let p = self.prog.as_mut().unwrap(); p.frames.pop(); if p.frames.is_empty() { return Ok(Flow::Done); } p.frames.last_mut().unwrap().pc += 1; }
            "Pause " => {
                if !rest.is_empty() { let v = self.eval_tokens(rest)?; if !matches!(self.scr, Screen::Home) { self.show(Screen::Home); } self.home.print_val(&v, Conv::None); }
                fr!().pc += 1;
                self.prog.as_mut().unwrap().wait = Some(Wait::Pause);
                return Ok(Flow::Wait);
            }
            "Input " => {
                if rest.is_empty() { fr!().pc += 1; self.show(Screen::Graph); self.prog.as_mut().unwrap().wait = Some(Wait::Pause); return Ok(Flow::Wait); }
                let parts = split_args(rest);
                let (prompt, vt) = if parts.len() == 2 { let pv = self.eval_tokens(&parts[0])?; (fmt_val(&pv, Conv::None), parts[1].clone()) } else { ("?".to_string(), parts[0].clone()) };
                self.prog.as_mut().unwrap().targets = vec![vt];
                self.prompt_input(prompt);
                return Ok(Flow::Wait);
            }
            "Prompt " => {
                let parts = split_args(rest);
                if parts.is_empty() { return e("SYNTAX"); }
                let first = tstr(&parts[0]);
                self.prog.as_mut().unwrap().targets = parts;
                self.prompt_input(format!("{first}=?"));
                return Ok(Flow::Wait);
            }
            "DispGraph" => { self.graph_validate()?; self.graph.mode = crate::graph::GMode::Plain; self.show(Screen::Graph); fr!().pc += 1; }
            "DispTable" => { self.show(Screen::Table); fr!().pc += 1; }
            _ if h.starts_with("prgm") => {
                let sub = self.load_frame(&h[4..])?;
                let p = self.prog.as_mut().unwrap();
                if p.frames.len() > 30 { return e("MEMORY"); }
                p.frames.push(sub);
            }
            _ => {
                if matches!(h, "Disp " | "Output(" | "ClrHome") && !matches!(self.scr, Screen::Home) { self.show(Screen::Home); }
                if !(h == "Disp " && t.len() == 1) {
                    let o = self.run_stmt(t)?;
                    let lv = match o {
                        Out::Graph => { self.graph.mode = crate::graph::GMode::Plain; self.show(Screen::Graph); None }
                        Out::Table => { self.show(Screen::Table); None }
                        Out::Lines(l) => { self.home.clear(); for s in l { self.home.print_left(&s); } None }
                        Out::Val(v, _) => Some(v),
                        _ => None,
                    };
                    self.prog.as_mut().unwrap().last_val = lv;
                } else if !matches!(self.scr, Screen::Home) { self.show(Screen::Home); }
                fr!().pc += 1;
            }
        }
        Ok(Flow::Go)
    }
}
