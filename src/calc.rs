//! App shell: key dispatch, screens, line editor, generic menu / form / error / output screens.
use crate::graph::{Graph, Table, YEdit};
use crate::home::Home;
use crate::lcd::{CurKind, Lcd};
use crate::menus::{Act, Item, MenuId, Solver};
use crate::parser::*;
use crate::prgm::{PrgmEdit, ProgRun};
use crate::state::State;
use crate::stat::{ListEdit, MatEdit};
use crate::value::*;
use std::rc::Rc;

/* ---------------- key table ---------------- */
pub struct KeyDef { pub id: &'static str, pub m: &'static str, pub s: &'static str, pub a: &'static str, pub code: i32 }
pub const KEYS: &[KeyDef] = &[
    KeyDef { id: "y=", m: "#Y=", s: "#STATPLOT", a: "", code: 11 },
    KeyDef { id: "window", m: "#WINDOW", s: "#TBLSET", a: "", code: 12 },
    KeyDef { id: "zoom", m: "#ZOOM", s: "#FORMAT", a: "", code: 13 },
    KeyDef { id: "trace", m: "#TRACE", s: "#CALC", a: "", code: 14 },
    KeyDef { id: "graph", m: "#GRAPH", s: "#TABLE", a: "", code: 15 },
    KeyDef { id: "2nd", m: "", s: "", a: "", code: 21 },
    KeyDef { id: "mode", m: "#MODE", s: "#QUIT", a: "", code: 22 },
    KeyDef { id: "del", m: "#DEL", s: "#INS", a: "", code: 23 },
    KeyDef { id: "alpha", m: "", s: "", a: "", code: 31 },
    KeyDef { id: "xt", m: "X", s: "#LINK", a: "", code: 32 },
    KeyDef { id: "stat", m: "#STAT", s: "#LIST", a: "", code: 33 },
    KeyDef { id: "math", m: "#MATH", s: "#TEST", a: "A", code: 41 },
    KeyDef { id: "apps", m: "#APPS", s: "#ANGLE", a: "B", code: 42 },
    KeyDef { id: "prgm", m: "#PRGM", s: "#DRAW", a: "C", code: 43 },
    KeyDef { id: "vars", m: "#VARS", s: "#DISTR", a: "", code: 44 },
    KeyDef { id: "clear", m: "#CLEAR", s: "#CLEAR", a: "", code: 45 },
    KeyDef { id: "inv", m: "⁻¹", s: "#MATRIX", a: "D", code: 51 },
    KeyDef { id: "sin", m: "sin(", s: "sin⁻¹(", a: "E", code: 52 },
    KeyDef { id: "cos", m: "cos(", s: "cos⁻¹(", a: "F", code: 53 },
    KeyDef { id: "tan", m: "tan(", s: "tan⁻¹(", a: "G", code: 54 },
    KeyDef { id: "pow", m: "^", s: "π", a: "H", code: 55 },
    KeyDef { id: "sq", m: "²", s: "√(", a: "I", code: 61 },
    KeyDef { id: "comma", m: ",", s: "ᴇ", a: "J", code: 62 },
    KeyDef { id: "lp", m: "(", s: "{", a: "K", code: 63 },
    KeyDef { id: "rp", m: ")", s: "}", a: "L", code: 64 },
    KeyDef { id: "div", m: "/", s: "e", a: "M", code: 65 },
    KeyDef { id: "log", m: "log(", s: "10^(", a: "N", code: 71 },
    KeyDef { id: "7", m: "7", s: "u", a: "O", code: 72 },
    KeyDef { id: "8", m: "8", s: "v", a: "P", code: 73 },
    KeyDef { id: "9", m: "9", s: "w", a: "Q", code: 74 },
    KeyDef { id: "mul", m: "*", s: "[", a: "R", code: 75 },
    KeyDef { id: "ln", m: "ln(", s: "e^(", a: "S", code: 81 },
    KeyDef { id: "4", m: "4", s: "L₄", a: "T", code: 82 },
    KeyDef { id: "5", m: "5", s: "L₅", a: "U", code: 83 },
    KeyDef { id: "6", m: "6", s: "L₆", a: "V", code: 84 },
    KeyDef { id: "sub", m: "-", s: "]", a: "W", code: 85 },
    KeyDef { id: "sto", m: "→", s: "#RCL", a: "X", code: 91 },
    KeyDef { id: "1", m: "1", s: "L₁", a: "Y", code: 92 },
    KeyDef { id: "2", m: "2", s: "L₂", a: "Z", code: 93 },
    KeyDef { id: "3", m: "3", s: "L₃", a: "θ", code: 94 },
    KeyDef { id: "add", m: "+", s: "#MEM", a: "\"", code: 95 },
    KeyDef { id: "on", m: "#ON", s: "#OFF", a: "", code: 0 },
    KeyDef { id: "0", m: "0", s: "#CATALOG", a: " ", code: 102 },
    KeyDef { id: "dot", m: ".", s: "i", a: ":", code: 103 },
    KeyDef { id: "neg", m: "⁻", s: "Ans", a: "?", code: 104 },
    KeyDef { id: "enter", m: "#ENTER", s: "#ENTRY", a: "#SOLVE", code: 105 },
    KeyDef { id: "up", m: "#UP", s: "#CONTRAST+", a: "", code: 25 },
    KeyDef { id: "down", m: "#DOWN", s: "#CONTRAST-", a: "", code: 34 },
    KeyDef { id: "left", m: "#LEFT", s: "#BOL", a: "", code: 24 },
    KeyDef { id: "right", m: "#RIGHT", s: "#EOL", a: "", code: 26 },
];

/* ---------------- line editor ---------------- */
#[derive(Clone, Default, Debug)]
pub struct Line { pub t: Vec<String>, pub c: usize }
impl Line {
    pub fn new(t: Vec<String>) -> Line { let c = t.len(); Line { t, c } }
    pub fn set(&mut self, t: Vec<String>) { self.c = t.len(); self.t = t; }
    pub fn empty(&self) -> bool { self.t.is_empty() }
    pub fn ins(&mut self, tok: &str, insert: bool) {
        if insert || self.c >= self.t.len() { self.t.insert(self.c, tok.to_string()); } else { self.t[self.c] = tok.to_string(); }
        self.c += 1;
    }
    pub fn del(&mut self) {
        if self.c < self.t.len() { self.t.remove(self.c); } else if self.c > 0 { self.t.pop(); self.c -= 1; }
    }
    pub fn clear(&mut self) { self.t.clear(); self.c = 0; }
    pub fn cells(&self) -> (Vec<char>, usize) {
        let mut cs = vec![];
        let mut cur = None;
        for (i, tok) in self.t.iter().enumerate() {
            if i == self.c { cur = Some(cs.len()); }
            cs.extend(cells(tok));
        }
        let n = cs.len();
        (cs, cur.unwrap_or(n))
    }
    /// common editing keys
    pub fn edit(&mut self, a: &str, insert: &mut bool) -> bool {
        match a {
            "#LEFT" => { if self.c > 0 { self.c -= 1; } *insert = false; true }
            "#RIGHT" => { if self.c < self.t.len() { self.c += 1; } *insert = false; true }
            "#BOL" => { self.c = 0; true }
            "#EOL" => { self.c = self.t.len(); true }
            "#DEL" => { self.del(); true }
            _ if !a.starts_with('#') => { self.ins(a, *insert); true }
            _ => false,
        }
    }
}

pub fn draw_wrapped(lcd: &mut Lcd, row: i32, prefix: &str, line: Option<&Line>, active: bool) -> i32 {
    let pre = cells(prefix);
    let (cs, cur) = line.map(|l| l.cells()).unwrap_or((vec![], 0));
    let mut all = pre.clone();
    all.extend(cs);
    let ci = pre.len() + cur;
    let total = (all.len() + if active && ci >= all.len() { 1 } else { 0 }).max(1);
    let rows = ((total + 15) / 16) as i32;
    for (i, c) in all.iter().enumerate() { lcd.cell(row + (i / 16) as i32, (i % 16) as i32, *c, false); }
    if active { lcd.cursor(row + (ci / 16) as i32, (ci % 16) as i32, *all.get(ci).unwrap_or(&' ')); }
    rows
}
pub fn rows_for(prefix: &str, line: &Line, active: bool) -> i32 {
    let n = clen(prefix) + line.cells().0.len() + active as usize;
    ((n.max(1) + 15) / 16) as i32
}

/* ---------------- screens ---------------- */
#[derive(Clone)]
pub enum Screen {
    Home, Solver, YEdit, Graph, Table, ListEdit, MatEdit, PrgmEdit,
    Menu(Box<Menu>), Form(Box<Form>), Err(Box<ErrScr>), Output(Box<OutputScr>), NamePrompt(Box<Line>),
}
impl Screen {
    pub fn accepts_ins(&self) -> bool {
        matches!(self, Screen::Home | Screen::Solver | Screen::YEdit | Screen::ListEdit | Screen::MatEdit | Screen::PrgmEdit | Screen::Form(_))
    }
}

#[derive(Clone)]
pub struct Menu { pub tabs: Vec<(String, Vec<Item>)>, pub ti: usize, pub sel: usize, pub top: usize, pub parent: Box<Screen>, pub id: MenuId }

#[derive(Clone, Copy, Debug)]
pub enum FKey {
    Win(&'static str), TblStart, TblStep, TblAsk, Fixed, Notation, Float, Angle, Draw,
    Coord, Grid, Axes, Label, Expr, XFact, YFact, PlotOn(usize), PlotType(usize), PlotX(usize), PlotY(usize), PlotMark(usize),
}
#[derive(Clone)]
pub enum FRow {
    Title(String, bool),
    Num(String, FKey),
    Opt(String, Vec<String>, bool, FKey),
}
#[derive(Clone)]
pub struct Form { pub rows: Vec<FRow>, pub r: usize, pub o: usize, pub ed: Option<Line>, pub top: usize }

#[derive(Clone)]
pub enum ErrGoto { Home(Vec<String>, Option<usize>), YEdit(usize, Option<usize>), Prgm(String, usize), Back }
#[derive(Clone)]
pub struct ErrScr { pub kind: &'static str, pub sel: usize, pub goto: Option<ErrGoto>, pub back: Option<Box<Screen>> }
#[derive(Clone)]
pub struct OutputScr { pub lines: Vec<String>, pub top: usize }

/* ---------------- the calculator ---------------- */
pub struct Calc {
    pub st: State,
    pub local: Vec<(String, f64)>,
    pub ycache: Vec<Option<(Vec<String>, Option<Rc<Node>>)>>,
    pub ydepth: u32,
    pub last_key: i32,
    pub scr: Screen,
    pub next: Option<Screen>,
    pub on: bool,
    pub second: bool,
    pub alpha: bool,
    pub alpha_lock: bool,
    pub insert: bool,
    pub blink: bool,
    pub rcl: bool,
    pub lcd: Lcd,
    pub home: Home,
    pub graph: Graph,
    pub yedit: YEdit,
    pub table: Table,
    pub list_edit: ListEdit,
    pub mat_edit: MatEdit,
    pub solver: Solver,
    pub prgm_edit: PrgmEdit,
    pub prog: Option<ProgRun>,
    pub busy_phase: u32,
    pub clip_out: Option<String>,
    pub clip_in_req: bool,
}

impl Calc {
    pub fn new() -> Calc {
        let st = State::load();
        set_mode(st.notation, st.float);
        Calc {
            st, local: vec![], ycache: vec![None; 10], ydepth: 0, last_key: 0,
            scr: Screen::Home, next: None, on: true, second: false, alpha: false, alpha_lock: false, insert: false, blink: true, rcl: false,
            lcd: Lcd::new(), home: Home::new(), graph: Graph::new(), yedit: YEdit::default(), table: Table::default(),
            list_edit: ListEdit::default(), mat_edit: MatEdit::default(), solver: Solver::default(), prgm_edit: PrgmEdit::default(),
            prog: None, busy_phase: 0, clip_out: None, clip_in_req: false,
        }
    }
    pub fn save(&self) { self.st.save(); }

    pub fn show(&mut self, s: Screen) { self.next = Some(s); }
    fn commit_next(&mut self) {
        if let Some(n) = self.next.take() {
            self.scr = n;
            match self.scr {
                Screen::Table => self.table_enter(),
                Screen::YEdit => self.yedit_enter(),
                _ => {}
            }
        }
    }
    pub fn sync_mode(&self) { set_mode(self.st.notation, self.st.float); }

    /* ---------- rendering ---------- */
    pub fn render(&mut self) {
        self.sync_mode();
        self.lcd.clear();
        if !self.on { return; }
        self.lcd.blink = self.blink;
        self.lcd.cur = if self.second { CurKind::Second } else if self.alpha { CurKind::Alpha } else if self.insert { CurKind::Ins } else { CurKind::Block };
        let mut scr = std::mem::replace(&mut self.scr, Screen::Home);
        match &mut scr {
            Screen::Home => self.home_render(),
            Screen::Menu(m) => self.menu_render(m),
            Screen::Form(f) => self.form_render(f),
            Screen::Err(e) => self.err_render(e),
            Screen::Output(o) => self.output_render(o),
            Screen::Solver => self.solver_render(),
            Screen::YEdit => self.yedit_render(),
            Screen::Graph => self.graph_render(),
            Screen::Table => self.table_render(),
            Screen::ListEdit => self.list_render(),
            Screen::MatEdit => self.mat_render(),
            Screen::NamePrompt(l) => { self.lcd.text(0, 0, "PROGRAM", false); draw_wrapped(&mut self.lcd, 1, "Name=", Some(l), true); }
            Screen::PrgmEdit => self.prgm_edit_render(),
        }
        self.scr = scr;
        if self.prog.as_ref().map(|p| p.wait.is_none()).unwrap_or(false) { self.busy_phase = (self.busy_phase + 1) % 4; self.lcd.busy(self.busy_phase); }
    }

    /* ---------- key input ---------- */
    pub fn press(&mut self, id: &str) {
        let k = match KEYS.iter().find(|k| k.id == id) { Some(k) => k, None => return };
        if self.prog.is_some() { self.last_key = k.code; }
        if !self.on {
            if id == "on" { self.on = true; self.second = false; self.show(Screen::Home); self.commit_next(); }
            return;
        }
        self.blink = true;
        if id == "2nd" { self.second = !self.second; return; }
        if id == "alpha" {
            if self.second { self.second = false; self.alpha = true; self.alpha_lock = true; }
            else if self.alpha { self.alpha = false; self.alpha_lock = false; }
            else { self.alpha = true; }
            return;
        }
        let a: &str;
        if self.second { a = if k.s.is_empty() { k.m } else { k.s }; self.second = false; }
        else if self.alpha && !k.a.is_empty() && !(self.alpha_lock && k.a.starts_with('#')) { a = k.a; if !self.alpha_lock { self.alpha = false; } }
        else {
            a = k.m;
            if self.alpha && !self.alpha_lock && !matches!(id, "up" | "down" | "left" | "right") { self.alpha = false; }
        }
        let keep = matches!(self.scr, Screen::NamePrompt(_)) || matches!(&self.scr, Screen::Menu(m) if matches!(m.id, MenuId::Catalog));
        if matches!(a, "#ENTER" | "#CLEAR" | "#QUIT") && !keep { self.alpha = false; self.alpha_lock = false; }
        let a = a.to_string();
        self.act(&a);
    }

    pub fn act(&mut self, a: &str) {
        if let Some(p) = &mut self.prog {
            match p.wait {
                None => { if a == "#ON" { p.brk = true; } return; }
                Some(crate::prgm::Wait::Pause) => {
                    if a == "#ENTER" || a == "#ON" { if a == "#ON" { p.brk = true; } p.wait = None; }
                    return;
                }
                Some(crate::prgm::Wait::Input) => { if a == "#ON" { p.brk = true; p.wait = None; return; } }
            }
        }
        let mut scr = std::mem::replace(&mut self.scr, Screen::Home);
        let res = self.screen_key(&mut scr, a);
        self.scr = scr;
        match res {
            Ok(true) => {}
            Ok(false) => { self.commit_next(); if let Err(err) = self.global(a) { self.error(err, None, None); } }
            Err(err) => { self.commit_next(); self.error(err, None, None); }
        }
        self.commit_next();
    }

    fn screen_key(&mut self, s: &mut Screen, a: &str) -> R<bool> {
        match s {
            Screen::Home => self.home_key(a),
            Screen::Menu(m) => self.menu_key(m, a),
            Screen::Form(f) => self.form_key(f, a),
            Screen::Err(e) => Ok(self.err_key(e, a)),
            Screen::Output(o) => Ok(self.output_key(o, a)),
            Screen::Solver => self.solver_key(a),
            Screen::YEdit => self.yedit_key(a),
            Screen::Graph => self.graph_key(a),
            Screen::Table => self.table_key(a),
            Screen::ListEdit => self.list_key(a),
            Screen::MatEdit => self.mat_key(a),
            Screen::NamePrompt(l) => Ok(self.name_key(l, a)),
            Screen::PrgmEdit => self.prgm_edit_key(a),
        }
    }
    /// insert a token into a (possibly detached) screen
    pub fn ins_screen(&mut self, s: &mut Screen, tok: &str) -> R<()> {
        match s {
            Screen::Home => self.home_ins(tok),
            Screen::Form(f) => { self.form_key(f, tok)?; }
            Screen::Solver => { self.solver_key(tok)?; }
            Screen::YEdit => self.yedit_ins(tok),
            Screen::ListEdit => { self.list_key(tok)?; }
            Screen::MatEdit => { self.mat_key(tok)?; }
            Screen::PrgmEdit => self.prgm_edit_ins(tok),
            _ => {}
        }
        Ok(())
    }

    fn global(&mut self, a: &str) -> R<()> {
        match a {
            "#OFF" => { self.save(); self.on = false; self.prog = None; }
            "#ON" | "#ENTRY" | "#ENTER" | "#SOLVE" => {}
            "#QUIT" => self.show(Screen::Home),
            "#INS" => self.insert = !self.insert,
            "#CONTRAST+" => self.st.contrast = (self.st.contrast + 1).min(4),
            "#CONTRAST-" => self.st.contrast = (self.st.contrast - 1).max(-4),
            "#MODE" => self.show(Screen::Form(Box::new(crate::home::mode_form()))),
            "#Y=" => self.show(Screen::YEdit),
            "#WINDOW" => self.show(Screen::Form(Box::new(crate::graph::window_form()))),
            "#TBLSET" => self.show(Screen::Form(Box::new(crate::graph::tblset_form()))),
            "#FORMAT" => self.show(Screen::Form(Box::new(crate::graph::format_form()))),
            "#GRAPH" => self.graph_open(None),
            "#TRACE" => self.graph_open(Some("trace")),
            "#TABLE" => self.show(Screen::Table),
            "#ZOOM" => self.open_menu_with(MenuId::Zoom, Screen::Graph),
            "#CALC" => self.open_menu_with(MenuId::Calc, Screen::Graph),
            "#STATPLOT" => self.open_menu_with(MenuId::StatPlot, Screen::Home),
            "#STAT" => self.open_menu(MenuId::Stat),
            "#LIST" => self.open_menu(MenuId::List),
            "#MATH" => self.open_menu(MenuId::Math),
            "#TEST" => self.open_menu(MenuId::Test),
            "#ANGLE" => self.open_menu(MenuId::Angle),
            "#DRAW" => self.open_menu(MenuId::Draw),
            "#DISTR" => self.open_menu(MenuId::Distr),
            "#VARS" => self.open_menu(MenuId::Vars),
            "#MATRIX" => self.open_menu(MenuId::Matrix),
            "#PRGM" => self.open_menu(MenuId::Prgm),
            "#APPS" => self.open_menu(MenuId::Apps),
            "#MEM" => self.open_menu(MenuId::Mem),
            "#LINK" => self.open_menu(MenuId::Link),
            "#CATALOG" => self.open_menu(MenuId::Catalog),
            "#RCL" => {
                if !self.scr.accepts_ins() { self.show(Screen::Home); }
                self.rcl = true;
            }
            "#CLEAR" => self.show(Screen::Home),
            _ if !a.starts_with('#') => {
                if self.scr.accepts_ins() {
                    let mut s = std::mem::replace(&mut self.scr, Screen::Home);
                    let r = self.ins_screen(&mut s, a);
                    self.scr = s;
                    r?;
                } else {
                    self.scr = Screen::Home;
                    self.home_ins(a);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn open_menu(&mut self, id: MenuId) {
        let cur = std::mem::replace(&mut self.scr, Screen::Home);
        let parent = match cur {
            Screen::Menu(m) => m.parent,
            s if s.accepts_ins() => Box::new(s),
            _ => Box::new(Screen::Home),
        };
        self.scr = (*parent).clone();
        let tabs = self.menu_tabs(id, &parent);
        if matches!(id, MenuId::Catalog) { self.alpha = true; self.alpha_lock = true; }
        self.show(Screen::Menu(Box::new(Menu { tabs, ti: 0, sel: 0, top: 0, parent, id })));
    }
    pub fn open_menu_with(&mut self, id: MenuId, parent: Screen) {
        let parent = Box::new(parent);
        let tabs = self.menu_tabs(id, &parent);
        self.show(Screen::Menu(Box::new(Menu { tabs, ti: 0, sel: 0, top: 0, parent, id })));
    }

    pub fn error(&mut self, err: CalcErr, goto: Option<ErrGoto>, back: Option<Box<Screen>>) {
        self.insert = false;
        let goto = goto.or_else(|| err.prog.clone().map(|(n, l)| ErrGoto::Prgm(n, l)))
            .or_else(|| err.y_index.map(|i| ErrGoto::YEdit(i, err.pos)));
        self.show(Screen::Err(Box::new(ErrScr { kind: err.kind, sel: 0, goto, back })));
    }

    /* ---------- menu screen ---------- */
    fn key_char(i: usize) -> char { if i < 9 { (b'1' + i as u8) as char } else if i == 9 { '0' } else { (b'A' + (i - 10) as u8) as char } }
    fn menu_render(&mut self, m: &mut Menu) {
        let mut col = 0;
        let ntabs = m.tabs.len();
        for (i, (name, _)) in m.tabs.iter().enumerate() {
            if col < 16 { col += self.lcd.text(0, col, name, i == m.ti && (ntabs > 1 || !matches!(m.id, MenuId::Catalog))) + 1; }
        }
        let items = &m.tabs[m.ti].1;
        if m.sel < m.top { m.top = m.sel; }
        if m.sel >= m.top + 7 { m.top = m.sel - 6; }
        let catalog = matches!(m.id, MenuId::Catalog);
        for r in 0..7 {
            let i = m.top + r;
            if i >= items.len() { break; }
            let row = r as i32 + 1;
            let lab = truncate(&items[i].l, if catalog { 15 } else { 14 });
            if catalog {
                if i == m.sel { self.lcd.cell(row, 0, '▶', false); }
                self.lcd.text(row, 1, &lab, false);
                continue;
            }
            let sel = i == m.sel;
            self.lcd.cell(row, 0, Self::key_char(i), sel);
            let sep = if r == 6 && i < items.len() - 1 { '↓' } else if r == 0 && i > 0 { '↑' } else { ':' };
            self.lcd.cell(row, 1, sep, sel);
            self.lcd.text(row, 2, &lab, false);
        }
    }
    fn menu_key(&mut self, m: &mut Menu, a: &str) -> R<bool> {
        let n = m.tabs[m.ti].1.len();
        let nt = m.tabs.len();
        let catalog = matches!(m.id, MenuId::Catalog);
        let exit_cat = |c: &mut Calc| if catalog { c.alpha = false; c.alpha_lock = false; };
        match a {
            "#UP" => { if n > 0 { m.sel = (m.sel + n - 1) % n; } return Ok(true); }
            "#DOWN" => { if n > 0 { m.sel = (m.sel + 1) % n; } return Ok(true); }
            "#LEFT" => { if nt > 1 { m.ti = (m.ti + nt - 1) % nt; m.sel = 0; m.top = 0; } return Ok(true); }
            "#RIGHT" => { if nt > 1 { m.ti = (m.ti + 1) % nt; m.sel = 0; m.top = 0; } return Ok(true); }
            "#ENTER" => { exit_cat(self); if n > 0 { let it = m.tabs[m.ti].1[m.sel].clone(); self.choose(m, it)?; } return Ok(true); }
            "#CLEAR" => { exit_cat(self); let p = (*m.parent).clone(); self.show(if matches!(p, Screen::Graph) { Screen::Home } else { p }); return Ok(true); }
            "#BOL" | "#EOL" => return Ok(true),
            _ => {}
        }
        if a.starts_with('#') { exit_cat(self); return Ok(false); }
        let items = &m.tabs[m.ti].1;
        if catalog {
            let l = a.to_uppercase();
            if let Some(i) = items.iter().position(|it| it.l.trim_start_matches(|c: char| !c.is_alphabetic()).to_uppercase().starts_with(&l)) { m.sel = i; m.top = i; }
            return Ok(true);
        }
        let ch = a.chars().next().unwrap_or(' ');
        if a.chars().count() == 1 {
            if let Some(i) = (0..n).find(|&i| Self::key_char(i) == ch) { let it = items[i].clone(); self.choose(m, it)?; }
        }
        Ok(true)
    }
    fn choose(&mut self, m: &Menu, it: Item) -> R<()> {
        match it.act {
            Act::Sub(id) => {
                let tabs = self.menu_tabs(id, &m.parent);
                self.show(Screen::Menu(Box::new(Menu { tabs, ti: 0, sel: 0, top: 0, parent: m.parent.clone(), id })));
            }
            Act::Do(action) => self.do_action(action, m.parent.clone())?,
            Act::Tok(t) => {
                let mut p = (*m.parent).clone();
                if matches!(p, Screen::Graph | Screen::Table) { p = Screen::Home; }
                self.ins_screen(&mut p, &t)?;
                self.show(p);
            }
        }
        Ok(())
    }

    /* ---------- settings form ---------- */
    pub fn new_form(rows: Vec<FRow>) -> Form {
        let r = rows.iter().position(|r| !matches!(r, FRow::Title(..))).unwrap_or(0);
        Form { rows, r, o: 0, ed: None, top: 0 }
    }
    fn form_layout(label: &str, opts: &[String], tight: bool) -> Vec<i32> {
        let mut col = clen(label) as i32;
        opts.iter().enumerate().map(|(i, o)| { let p = col; col += clen(o) as i32 + if tight && i > 0 { 0 } else { 1 }; p }).collect()
    }
    fn form_render(&mut self, f: &mut Form) {
        if let Some(FRow::Opt(_, _, _, k)) = f.rows.get(f.r) { if f.o == usize::MAX { f.o = self.fget(*k) as usize; } }
        let vis = f.rows.len().min(8);
        if f.r < f.top { f.top = f.r; }
        if f.r >= f.top + vis { f.top = f.r + 1 - vis; }
        for k in 0..vis {
            let i = f.top + k;
            let row = k as i32;
            match f.rows[i].clone() {
                FRow::Title(t, inv) => { self.lcd.text(row, 0, &t, inv); }
                FRow::Num(label, key) => {
                    let active = i == f.r;
                    if active && f.ed.is_some() {
                        draw_wrapped(&mut self.lcd, row, &format!("{label}="), f.ed.as_ref(), true);
                    } else {
                        let val = fmt_float(self.fget(key));
                        self.lcd.text(row, 0, &format!("{label}="), false);
                        let c0 = clen(&label) as i32 + 1;
                        self.lcd.text(row, c0, &val, false);
                        if active { self.lcd.cursor(row, c0, cells(&val)[0]); }
                    }
                }
                FRow::Opt(label, opts, tight, key) => {
                    if !label.is_empty() { self.lcd.text(row, 0, &label, false); }
                    let pos = Self::form_layout(&label, &opts, tight);
                    let cur = self.fget(key) as usize;
                    for (j, o) in opts.iter().enumerate() {
                        let here = i == f.r && j == f.o;
                        self.lcd.text(row, pos[j], o, (j == cur) != (here && !self.blink));
                    }
                }
            }
        }
    }
    fn form_move(&mut self, f: &mut Form, d: i32) {
        let mut r = f.r as i32;
        loop {
            r += d;
            if r < 0 || r >= f.rows.len() as i32 { return; }
            if !matches!(f.rows[r as usize], FRow::Title(..)) { break; }
        }
        f.r = r as usize;
        f.o = if let FRow::Opt(_, o, _, k) = &f.rows[f.r] { (self.fget(*k) as usize).min(o.len() - 1) } else { 0 };
    }
    fn form_commit(&mut self, f: &mut Form) -> R<()> {
        if let Some(ed) = f.ed.take() {
            if !ed.empty() {
                if let FRow::Num(_, k) = f.rows[f.r] { let v = self.eval_num(&ed.t)?; self.fset(k, v)?; }
            }
        }
        Ok(())
    }
    pub fn form_key(&mut self, f: &mut Form, a: &str) -> R<bool> {
        if f.o == usize::MAX { f.o = 0; }
        let row = f.rows[f.r].clone();
        let is_num = matches!(row, FRow::Num(..));
        if a == "#UP" || a == "#DOWN" || (a == "#ENTER" && is_num) {
            let saved = f.ed.clone();
            if let Err(err) = self.form_commit(f) {
                let mut back = f.clone();
                back.ed = saved;
                self.error(err, Some(ErrGoto::Back), Some(Box::new(Screen::Form(Box::new(back)))));
                return Ok(true);
            }
            self.form_move(f, if a == "#UP" { -1 } else { 1 });
            return Ok(true);
        }
        match row {
            FRow::Opt(_, opts, _, k) => {
                match a {
                    "#LEFT" => { f.o = f.o.saturating_sub(1); }
                    "#RIGHT" => { f.o = (f.o + 1).min(opts.len() - 1); }
                    "#ENTER" => { self.fset(k, f.o as f64)?; }
                    _ => return Ok(a == "#DEL" || a == "#BOL" || a == "#EOL" || !a.starts_with('#')),
                }
                Ok(true)
            }
            FRow::Num(_, k) => {
                if a == "#CLEAR" { f.ed = Some(Line::default()); return Ok(true); }
                if let Some(ed) = &mut f.ed {
                    if self.rcl && !a.starts_with('#') { self.rcl = false; if let Some(t) = self.recall_toks(a)? { for x in t { ed.ins(&x, self.insert); } } return Ok(true); }
                    let mut ins = self.insert;
                    let h = ed.edit(a, &mut ins);
                    self.insert = ins;
                    if h { return Ok(true); }
                } else if a == "#DEL" || a == "#LEFT" || a == "#RIGHT" {
                    let mut l = Line::new(num_toks(&fmt_float(self.fget(k))));
                    if a != "#RIGHT" { l.c = 0; }
                    if a == "#DEL" { l.del(); }
                    f.ed = Some(l);
                    return Ok(true);
                } else if !a.starts_with('#') {
                    let mut l = Line::default();
                    if self.rcl { self.rcl = false; if let Some(t) = self.recall_toks(a)? { for x in t { l.ins(&x, true); } } } else { l.ins(a, true); }
                    f.ed = Some(l);
                    return Ok(true);
                }
                let _ = self.form_commit(f);
                Ok(false)
            }
            FRow::Title(..) => Ok(false),
        }
    }

    /* ---------- error screen ---------- */
    fn err_render(&mut self, e: &ErrScr) {
        self.lcd.text(0, 0, &format!("ERR:{}", e.kind), false);
        self.lcd.cell(1, 0, '1', e.sel == 0); self.lcd.cell(1, 1, ':', e.sel == 0); self.lcd.text(1, 2, "Quit", false);
        if e.goto.is_some() { self.lcd.cell(2, 0, '2', e.sel == 1); self.lcd.cell(2, 1, ':', e.sel == 1); self.lcd.text(2, 2, "Goto", false); }
    }
    fn err_key(&mut self, e: &mut ErrScr, a: &str) -> bool {
        let n = if e.goto.is_some() { 2 } else { 1 };
        let pick = match a {
            "#UP" | "#DOWN" => { e.sel = (e.sel + 1) % n; return true; }
            "#ENTER" => e.sel,
            "1" | "#CLEAR" | "#QUIT" => 0,
            "2" if n == 2 => 1,
            _ => return true,
        };
        if pick == 0 {
            match &e.back { Some(b) => self.show((**b).clone()), None => self.show(Screen::Home) }
            return true;
        }
        match e.goto.clone().unwrap() {
            ErrGoto::Home(t, pos) => { self.home.line.set(t); if let Some(p) = pos { self.home.line.c = p.min(self.home.line.t.len()); } self.show(Screen::Home); }
            ErrGoto::YEdit(i, pos) => { self.yedit_focus(i, pos); self.show(Screen::YEdit); }
            ErrGoto::Prgm(n, l) => { self.prgm_edit_open(&n, l); self.show(Screen::PrgmEdit); }
            ErrGoto::Back => match &e.back { Some(b) => self.show((**b).clone()), None => self.show(Screen::Home) },
        }
        true
    }

    /* ---------- scrolling output ---------- */
    fn output_render(&mut self, o: &OutputScr) {
        for r in 0..8 {
            if let Some(s) = o.lines.get(o.top + r) { self.lcd.text(r as i32, 0, &truncate(s, 16), false); }
        }
        if o.top + 8 < o.lines.len() { self.lcd.cell(7, 15, '↓', false); }
        if o.top > 0 { self.lcd.cell(0, 15, '↑', false); }
    }
    fn output_key(&mut self, o: &mut OutputScr, a: &str) -> bool {
        match a {
            "#DOWN" => { if o.top + 8 < o.lines.len() { o.top += 1; } true }
            "#UP" => { if o.top > 0 { o.top -= 1; } true }
            "#ENTER" | "#CLEAR" => { self.show(Screen::Home); true }
            _ => { self.show(Screen::Home); false }
        }
    }

    /// tokens that RCL inserts for a variable-like token
    pub fn recall_toks(&mut self, tok: &str) -> R<Option<Vec<String>>> {
        Ok(Some(if let Some(y) = y_idx(tok) { self.st.y[y].t.clone() }
        else if is_var(tok) { num_toks(&fmt_float(self.get_var(tok))) }
        else if let Some(l) = list_idx(tok) {
            let mut t = vec!["{".to_string()];
            for (i, v) in self.st.lists[l].iter().enumerate() { if i > 0 { t.push(",".into()); } t.extend(num_toks(&fmt_float(*v))); }
            t.push("}".into());
            t
        } else if is_special(tok) { num_toks(&fmt_float(self.get_special(tok)?)) }
        else if let Some(mi) = mat_idx(tok) {
            let mm = self.st.mats.get(MATS[mi]).cloned().ok_or_else(|| mk("UNDEFINED"))?;
            let mut t = vec!["[".to_string()];
            for r in mm { t.push("[".into()); for (j, v) in r.iter().enumerate() { if j > 0 { t.push(",".into()); } t.extend(num_toks(&fmt_float(*v))); } t.push("]".into()); }
            t.push("]".into());
            t
        } else { return Ok(None) }))
    }
}
