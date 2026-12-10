//! Token parser -> AST -> evaluator, function table, storing.
use crate::calc::Calc;
use crate::mathlib as m;
use crate::value::*;
use serde::{Deserialize, Serialize};
use std::rc::Rc;

pub const LISTS: [&str; 6] = ["L₁", "L₂", "L₃", "L₄", "L₅", "L₆"];
pub const YN: [&str; 10] = ["Y₁", "Y₂", "Y₃", "Y₄", "Y₅", "Y₆", "Y₇", "Y₈", "Y₉", "Y₀"];
pub const MATS: [&str; 10] = ["[A]", "[B]", "[C]", "[D]", "[E]", "[F]", "[G]", "[H]", "[I]", "[J]"];
pub const WINVARS: [&str; 7] = ["Xmin", "Xmax", "Xscl", "Ymin", "Ymax", "Yscl", "Xres"];
pub const STATVARS: [&str; 27] = ["n", "x̄", "Sx", "σx", "ȳ", "Sy", "σy", "Σx", "Σx²", "Σy", "Σy²", "Σxy", "minX", "maxX", "minY", "maxY", "Q₁", "Med", "Q₃", "a", "b", "c", "d", "r", "r²", "R²", "RegEQ"];
pub const OTHER_SPECIAL: [&str; 6] = ["ΔX", "ΔY", "XFact", "YFact", "TblStart", "ΔTbl"];

pub const FN_NAMES: &[&str] = &[
    "sin(", "cos(", "tan(", "sin⁻¹(", "cos⁻¹(", "tan⁻¹(", "sinh(", "cosh(", "tanh(", "sinh⁻¹(", "cosh⁻¹(", "tanh⁻¹(",
    "log(", "ln(", "10^(", "e^(", "√(", "³√(", "abs(", "round(", "iPart(", "fPart(", "int(", "min(", "max(", "lcm(", "gcd(",
    "not(", "randInt(", "randNorm(", "randBin(", "randM(", "dim(", "sum(", "prod(", "mean(", "median(", "stdDev(",
    "variance(", "cumSum(", "ΔList(", "augment(", "det(", "identity(", "rref(", "ref(", "real(", "imag(", "conj(", "angle(",
    "R▶Pr(", "R▶Pθ(", "P▶Rx(", "P▶Ry(", "normalpdf(", "normalcdf(", "invNorm(", "binompdf(", "binomcdf(", "poissonpdf(",
    "poissoncdf(", "geometpdf(", "geometcdf(", "seq(", "nDeriv(", "fnInt(", "fMin(", "fMax(", "solve(",
];
pub const CMD_NAMES: &[&str] = &[
    "ClrHome", "Disp ", "Output(", "Fill(", "FnOn ", "FnOff ", "PlotsOn ", "PlotsOff ", "Radian", "Degree", "Normal", "Sci", "Eng",
    "Float", "Fix ", "Connected", "Dot", "GridOn", "GridOff", "AxesOn", "AxesOff", "CoordOn", "CoordOff", "LabelOn", "LabelOff",
    "ExprOn", "ExprOff", "DelVar ", "ClrAllLists", "ClrDraw", "Line(", "Horizontal ", "Vertical ", "Circle(", "DrawF ", "DrawInv ",
    "Tangent(", "Shade(", "Text(", "DispGraph", "DispTable", "ZStandard", "ZDecimal", "ZTrig", "ZSquare", "ZInteger", "ZoomStat",
    "ZoomFit", "ZPrevious", "ZoomSto", "ZoomRcl", "1-Var Stats ", "2-Var Stats ", "LinReg(ax+b) ", "LinReg(a+bx) ", "Med-Med ",
    "QuadReg ", "CubicReg ", "QuartReg ", "LnReg ", "ExpReg ", "PwrReg ", "SortA(", "SortD(", "ClrList ", "SetUpEditor",
    "If ", "Then", "Else", "End", "For(", "While ", "Repeat ", "Lbl ", "Goto ", "Stop", "Return", "Pause ", "Input ", "Prompt ",
];

pub fn is_var(t: &str) -> bool {
    let mut c = t.chars();
    match (c.next(), c.next()) {
        (Some(ch), None) => ch.is_ascii_uppercase() || ch == 'θ' || ch == 'u' || ch == 'v' || ch == 'w',
        _ => false,
    }
}
pub fn is_special(t: &str) -> bool { WINVARS.contains(&t) || STATVARS.contains(&t) || OTHER_SPECIAL.contains(&t) }
pub fn is_fn(t: &str) -> bool { FN_NAMES.contains(&t) }
pub fn is_cmd(t: &str) -> bool { CMD_NAMES.contains(&t) }
pub fn list_idx(t: &str) -> Option<usize> { LISTS.iter().position(|x| *x == t) }
pub fn y_idx(t: &str) -> Option<usize> { YN.iter().position(|x| *x == t) }
pub fn mat_idx(t: &str) -> Option<usize> { MATS.iter().position(|x| *x == t) }
fn is_digit_tok(t: Option<&String>) -> bool {
    match t { Some(s) => s == "." || (s.len() == 1 && s.as_bytes()[0].is_ascii_digit()), None => false }
}
const REL: [&str; 6] = ["=", "≠", ">", "≥", "<", "≤"];
const POSTFIX: [&str; 8] = ["²", "³", "⁻¹", "!", "°", "ʳ", "ᵀ", "%"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Node {
    Num(f64),
    Str(String),
    Var(String),
    SVar(String),
    Ans,
    GetKey,
    List(Vec<Node>),
    Mat(Vec<Vec<Node>>),
    LVar(usize),
    LIdx(usize, Box<Node>),
    MVar(usize),
    MIdx(usize, Box<Node>, Box<Node>),
    YCall(usize, Option<Box<Node>>),
    Neg(Box<Node>),
    Bin(String, Box<Node>, Box<Node>),
    Post(String, Box<Node>),
    Logic(String, Box<Node>, Box<Node>),
    Call(String, Vec<Node>, usize),
}

#[derive(Clone, Debug)]
pub enum Target { Var(String), SVar(String), LVar(usize), LIdx(usize, Node), Dim(usize), MVar(usize), MIdx(usize, Node, Node), YVar(usize) }

pub enum Stmt { Cmd(String, Vec<Node>), Expr(Node, Conv, Option<Target>) }

pub struct Parser<'a> { t: &'a [String], pub i: usize }

impl<'a> Parser<'a> {
    pub fn new(t: &'a [String]) -> Self { Parser { t, i: 0 } }
    fn p(&self) -> Option<&String> { self.t.get(self.i) }
    fn ps(&self) -> &str { self.t.get(self.i).map(|s| s.as_str()).unwrap_or("") }
    fn eat(&mut self, x: &str) -> bool { if self.p().map(|s| s == x).unwrap_or(false) { self.i += 1; true } else { false } }
    pub fn end(&self) -> bool { self.i >= self.t.len() }
    pub fn fail<T>(&self) -> R<T> { e_at("SYNTAX", self.i.min(self.t.len())) }
    fn endish(&self) -> bool { self.end() || matches!(self.ps(), "→" | ":" | "▶Frac" | "▶Dec" | "▶DMS") }
    fn close(&mut self, ch: &str) -> R<()> { if self.eat(ch) || self.endish() { Ok(()) } else { self.fail() } }

    pub fn stmt(&mut self) -> R<Stmt> {
        if let Some(tk) = self.p().cloned() {
            if is_cmd(&tk) {
                self.i += 1;
                let mut args = vec![];
                if tk.ends_with('(') {
                    if self.ps() != ")" && !self.end() { loop { args.push(self.expr()?); if !self.eat(",") { break; } } }
                    self.close(")")?;
                } else if tk.ends_with(' ') && !self.end() {
                    loop { args.push(self.expr()?); if !self.eat(",") { break; } }
                }
                if !self.end() { return self.fail(); }
                return Ok(Stmt::Cmd(tk, args));
            }
        }
        let ex = self.expr()?;
        let mut conv = Conv::None;
        let mut target = None;
        while !self.end() {
            if self.eat("▶Frac") { conv = Conv::Frac; }
            else if self.eat("▶Dec") { conv = Conv::Dec; }
            else if self.eat("▶DMS") { conv = Conv::Dms; }
            else if self.eat("→") { if target.is_some() { return self.fail(); } target = Some(self.target()?); }
            else { return self.fail(); }
        }
        Ok(Stmt::Expr(ex, conv, target))
    }
    pub fn target(&mut self) -> R<Target> {
        let at = self.i;
        let tk = match self.p() { Some(t) => t.clone(), None => return self.fail() };
        self.i += 1;
        if is_var(&tk) { return Ok(Target::Var(tk)); }
        if is_special(&tk) && !STATVARS.contains(&tk.as_str()) { return Ok(Target::SVar(tk)); }
        if let Some(l) = list_idx(&tk) {
            if self.eat("(") { let idx = self.expr()?; self.close(")")?; return Ok(Target::LIdx(l, idx)); }
            return Ok(Target::LVar(l));
        }
        if let Some(mi) = mat_idx(&tk) {
            if self.eat("(") {
                let r = self.expr()?; if !self.eat(",") { return self.fail(); }
                let c = self.expr()?; self.close(")")?;
                return Ok(Target::MIdx(mi, r, c));
            }
            return Ok(Target::MVar(mi));
        }
        if let Some(y) = y_idx(&tk) { return Ok(Target::YVar(y)); }
        if tk == "dim(" {
            let l = self.p().and_then(|s| list_idx(s));
            self.i += 1;
            self.close(")")?;
            if let Some(l) = l { return Ok(Target::Dim(l)); }
            return self.fail();
        }
        e_at("SYNTAX", at)
    }

    pub fn expr(&mut self) -> R<Node> { self.orx() }
    fn orx(&mut self) -> R<Node> {
        let mut a = self.andx()?;
        loop {
            if self.eat(" or ") { a = Node::Logic("or".into(), Box::new(a), Box::new(self.andx()?)); }
            else if self.eat(" xor ") { a = Node::Logic("xor".into(), Box::new(a), Box::new(self.andx()?)); }
            else { return Ok(a); }
        }
    }
    fn andx(&mut self) -> R<Node> {
        let mut a = self.rel()?;
        while self.eat(" and ") { a = Node::Logic("and".into(), Box::new(a), Box::new(self.rel()?)); }
        Ok(a)
    }
    fn rel(&mut self) -> R<Node> {
        let mut a = self.sum()?;
        while REL.contains(&self.ps()) { let op = self.ps().to_string(); self.i += 1; a = Node::Bin(op, Box::new(a), Box::new(self.sum()?)); }
        Ok(a)
    }
    fn sum(&mut self) -> R<Node> {
        let mut a = self.prod()?;
        loop {
            let op = self.ps().to_string();
            if op == "+" || op == "-" { self.i += 1; a = Node::Bin(op, Box::new(a), Box::new(self.prod()?)); } else { return Ok(a); }
        }
    }
    fn prod(&mut self) -> R<Node> {
        let mut a = self.negx()?;
        loop {
            let op = self.ps().to_string();
            if op == "*" || op == "/" { self.i += 1; a = Node::Bin(op, Box::new(a), Box::new(self.negx()?)); }
            else if self.starts_prim() { a = Node::Bin("*".into(), Box::new(a), Box::new(self.negx()?)); }
            else { return Ok(a); }
        }
    }
    fn negx(&mut self) -> R<Node> { if self.eat("⁻") { return Ok(Node::Neg(Box::new(self.negx()?))); } self.combo() }
    fn combo(&mut self) -> R<Node> {
        let mut a = self.pow()?;
        loop {
            let op = self.ps().to_string();
            if op == " nPr " || op == " nCr " || op == "ˣ√" { self.i += 1; a = Node::Bin(op, Box::new(a), Box::new(self.pow()?)); } else { return Ok(a); }
        }
    }
    fn pow(&mut self) -> R<Node> {
        let mut a = self.post()?;
        while self.eat("^") { a = Node::Bin("^".into(), Box::new(a), Box::new(self.pow_arg()?)); }
        Ok(a)
    }
    fn pow_arg(&mut self) -> R<Node> { if self.eat("⁻") { return Ok(Node::Neg(Box::new(self.pow_arg()?))); } self.post() }
    fn post(&mut self) -> R<Node> {
        let mut a = self.prim()?;
        while POSTFIX.contains(&self.ps()) { let op = self.ps().to_string(); self.i += 1; a = Node::Post(op, Box::new(a)); }
        Ok(a)
    }
    fn starts_prim(&self) -> bool {
        let t = match self.p() { Some(t) => t.as_str(), None => return false };
        is_digit_tok(self.p()) || matches!(t, "ᴇ" | "(" | "{" | "[" | "⁻" | "\"" | "π" | "e" | "Ans" | "rand" | "getKey" | "i")
            || is_fn(t) || list_idx(t).is_some() || mat_idx(t).is_some() || y_idx(t).is_some() || is_var(t) || is_special(t)
    }
    fn number(&mut self) -> R<Node> {
        let start = self.i;
        let mut s = String::new();
        let mut dot = false;
        while is_digit_tok(self.p()) {
            if self.ps() == "." { if dot { return self.fail(); } dot = true; }
            s.push_str(self.ps());
            self.i += 1;
        }
        if s == "." { return e_at("SYNTAX", start); }
        if self.ps() == "ᴇ" {
            self.i += 1;
            let neg = self.eat("⁻");
            let mut d = String::new();
            while let Some(t) = self.p() { if t.len() == 1 && t.as_bytes()[0].is_ascii_digit() { d.push_str(t); self.i += 1; } else { break; } }
            if d.is_empty() { return self.fail(); }
            if s.is_empty() { s = "1".into(); }
            s = format!("{}e{}{}", s, if neg { "-" } else { "" }, d);
        }
        Ok(Node::Num(m::chk(s.parse::<f64>().map_err(|_| mk("SYNTAX"))?)?))
    }
    fn args_until_close(&mut self) -> R<Vec<Node>> {
        let mut args = vec![];
        if self.ps() != ")" && !self.endish() { loop { args.push(self.expr()?); if !self.eat(",") { break; } } }
        self.close(")")?;
        Ok(args)
    }
    fn prim(&mut self) -> R<Node> {
        let start = self.i;
        let tk = match self.p() { Some(t) => t.clone(), None => return self.fail() };
        if is_digit_tok(self.p()) || tk == "ᴇ" { return self.number(); }
        match tk.as_str() {
            "(" => { self.i += 1; let ex = self.expr()?; self.close(")")?; return Ok(ex); }
            "{" => {
                self.i += 1;
                let mut items = vec![];
                if !self.eat("}") { loop { items.push(self.expr()?); if !self.eat(",") { break; } } self.close("}")?; }
                return Ok(Node::List(items));
            }
            "[" => {
                self.i += 1;
                let mut rows = vec![];
                while self.eat("[") {
                    let mut row = vec![];
                    loop { row.push(self.expr()?); if !self.eat(",") { break; } }
                    self.close("]")?;
                    rows.push(row);
                }
                self.close("]")?;
                if rows.is_empty() || rows.iter().any(|r: &Vec<Node>| r.len() != rows[0].len()) { return e_at("INVALID DIM", start); }
                return Ok(Node::Mat(rows));
            }
            "\"" => {
                self.i += 1;
                let mut s = String::new();
                while !self.end() && self.ps() != "\"" { s.push_str(self.ps()); self.i += 1; }
                self.eat("\"");
                return Ok(Node::Str(s));
            }
            "rand" => {
                self.i += 1;
                if self.eat("(") { let n = self.expr()?; self.close(")")?; return Ok(Node::Call("rand".into(), vec![n], start)); }
                return Ok(Node::Call("rand".into(), vec![], start));
            }
            "π" => { self.i += 1; return Ok(Node::Num(std::f64::consts::PI)); }
            "e" => { self.i += 1; return Ok(Node::Num(std::f64::consts::E)); }
            "Ans" => { self.i += 1; return Ok(Node::Ans); }
            "getKey" => { self.i += 1; return Ok(Node::GetKey); }
            "i" => return e_at("NONREAL ANS", start),
            _ => {}
        }
        if is_fn(&tk) { self.i += 1; let args = self.args_until_close()?; return Ok(Node::Call(tk, args, start)); }
        if let Some(l) = list_idx(&tk) {
            self.i += 1;
            if self.eat("(") { let idx = self.expr()?; self.close(")")?; return Ok(Node::LIdx(l, Box::new(idx))); }
            return Ok(Node::LVar(l));
        }
        if let Some(mi) = mat_idx(&tk) {
            self.i += 1;
            if self.eat("(") {
                let r = self.expr()?; if !self.eat(",") { return self.fail(); }
                let c = self.expr()?; self.close(")")?;
                return Ok(Node::MIdx(mi, Box::new(r), Box::new(c)));
            }
            return Ok(Node::MVar(mi));
        }
        if let Some(y) = y_idx(&tk) {
            self.i += 1;
            if self.eat("(") { let x = self.expr()?; self.close(")")?; return Ok(Node::YCall(y, Some(Box::new(x)))); }
            return Ok(Node::YCall(y, None));
        }
        if is_var(&tk) { self.i += 1; return Ok(Node::Var(tk)); }
        if is_special(&tk) { self.i += 1; return Ok(Node::SVar(tk)); }
        self.fail()
    }
}

pub fn parse_expr(t: &[String]) -> R<Node> {
    let mut p = Parser::new(t);
    let n = p.expr()?;
    if !p.end() { return p.fail(); }
    Ok(n)
}

/// split token array on ':' (outside strings)
pub fn split_stmts(t: &[String]) -> Vec<Vec<String>> {
    let mut out = vec![vec![]];
    let mut q = false;
    for tok in t {
        if tok == "\"" { q = !q; }
        if tok == ":" && !q { out.push(vec![]); } else { out.last_mut().unwrap().push(tok.clone()); }
    }
    out
}

/// typed text -> tokens (greedy longest match)
pub fn tokenize_text(s: &str) -> Vec<String> {
    let mut list: Vec<&str> = vec![];
    list.extend_from_slice(FN_NAMES);
    list.extend_from_slice(CMD_NAMES);
    list.extend_from_slice(&LISTS); list.extend_from_slice(&YN); list.extend_from_slice(&MATS);
    list.extend_from_slice(&WINVARS); list.extend_from_slice(&STATVARS); list.extend_from_slice(&OTHER_SPECIAL);
    list.extend_from_slice(&["Ans", "π", "ˣ√", " and ", " or ", " xor ", " nPr ", " nCr ", "⁻¹", "▶Frac", "▶Dec", "▶DMS", "getKey", "rand"]);
    list.sort_by(|a, b| b.len().cmp(&a.len()));
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        if let Some(mt) = list.iter().find(|t| s[i..].starts_with(**t)) { out.push(mt.to_string()); i += mt.len(); continue; }
        let mut it = s[i..].chars();
        let c = it.next().unwrap();
        let mut tok = c.to_string();
        if let Some('\u{304}') = it.next() { tok.push('\u{304}'); }
        i += tok.len();
        out.push(tok);
    }
    out
}

/* ====================== evaluation ====================== */
pub enum Out { Val(Val, Conv), Done, Nothing, Graph, Table, Lines(Vec<String>) }

impl Calc {
    pub fn get_var(&self, n: &str) -> f64 {
        for (k, v) in self.local.iter().rev() { if k == n { return *v; } }
        *self.st.vars.get(n).unwrap_or(&0.0)
    }
    pub fn get_special(&mut self, n: &str) -> R<f64> {
        if let Some(v) = self.st.win.get(n) { return Ok(v); }
        let w = &self.st.win;
        match n {
            "ΔX" => return Ok((w.xmax - w.xmin) / 94.0),
            "ΔY" => return Ok((w.ymax - w.ymin) / 62.0),
            "XFact" => return Ok(self.st.zfact.0),
            "YFact" => return Ok(self.st.zfact.1),
            "TblStart" => return Ok(self.st.tbl_start),
            "ΔTbl" => return Ok(self.st.tbl_step),
            "RegEQ" => {
                let t = match &self.st.reg_eq { Some(t) => t.clone(), None => return e("UNDEFINED") };
                return self.eval_tokens(&t)?.num();
            }
            _ => {}
        }
        self.st.stats.get(n).copied().ok_or_else(|| mk("UNDEFINED"))
    }
    pub fn set_special(&mut self, n: &str, v: f64) -> R<()> {
        if self.st.win.get(n).is_some() {
            if n == "Xres" && (v.fract() != 0.0 || !(1.0..=8.0).contains(&v)) { return e("DOMAIN"); }
            self.st.win.set(n, v);
        } else {
            match n {
                "ΔX" => self.st.win.xmax = self.st.win.xmin + 94.0 * v,
                "ΔY" => self.st.win.ymax = self.st.win.ymin + 62.0 * v,
                "XFact" => self.st.zfact.0 = v,
                "YFact" => self.st.zfact.1 = v,
                "TblStart" => self.st.tbl_start = v,
                "ΔTbl" => self.st.tbl_step = v,
                _ => return e("SYNTAX"),
            }
        }
        self.graph.dirty = true;
        Ok(())
    }

    pub fn yast(&mut self, i: usize) -> R<Option<Rc<Node>>> {
        let toks = &self.st.y[i].t;
        if let Some((k, ast)) = &self.ycache[i] { if k == toks { return Ok(ast.clone()); } }
        let ast = if toks.is_empty() { None } else { Some(Rc::new(parse_expr(toks)?)) };
        self.ycache[i] = Some((toks.clone(), ast.clone()));
        Ok(ast)
    }
    pub fn eval_y(&mut self, i: usize, x: f64) -> R<Val> {
        let ast = match self.yast(i)? { Some(a) => a, None => return e("INVALID") };
        self.ydepth += 1;
        if self.ydepth > 30 { self.ydepth = 0; return e("MEMORY"); }
        self.local.push(("X".into(), x));
        let r = self.ev(&ast);
        self.local.pop();
        self.ydepth = self.ydepth.saturating_sub(1);
        r
    }
    /// graphing evaluation: NaN on any error
    pub fn yval(&mut self, i: usize, x: f64) -> f64 {
        match self.eval_y(i, x) { Ok(Val::Num(v)) => v, _ => { self.ydepth = 0; f64::NAN } }
    }
    pub fn eval_at(&mut self, n: &Node, var: &str, x: f64) -> R<Val> {
        self.local.push((var.to_string(), x));
        let r = self.ev(n);
        self.local.pop();
        r
    }
    pub fn fx(&mut self, n: &Node, var: &str, x: f64) -> f64 {
        match self.eval_at(n, var, x) { Ok(Val::Num(v)) => v, _ => f64::NAN }
    }

    pub fn ev(&mut self, n: &Node) -> R<Val> {
        Ok(match n {
            Node::Num(v) => Val::Num(*v),
            Node::Str(s) => Val::Str(s.clone()),
            Node::Var(v) => Val::Num(self.get_var(v)),
            Node::SVar(v) => Val::Num(self.get_special(v)?),
            Node::Ans => self.st.ans.clone(),
            Node::GetKey => { let k = self.last_key; self.last_key = 0; Val::Num(k as f64) }
            Node::List(items) => Val::List(items.iter().map(|x| self.ev(x)?.num()).collect::<R<_>>()?),
            Node::Mat(rows) => Val::Mat(rows.iter().map(|r| r.iter().map(|x| self.ev(x)?.num()).collect()).collect::<R<_>>()?),
            Node::LVar(l) => {
                let v = &self.st.lists[*l];
                if v.is_empty() { return e("INVALID DIM"); }
                Val::List(v.clone())
            }
            Node::LIdx(l, idx) => {
                let i = self.ev(idx)?.num()?;
                let v = &self.st.lists[*l];
                if i.fract() != 0.0 || i < 1.0 || i as usize > v.len() { return e("INVALID DIM"); }
                Val::Num(v[i as usize - 1])
            }
            Node::MVar(mi) => Val::Mat(self.st.mats.get(MATS[*mi]).cloned().ok_or_else(|| mk("UNDEFINED"))?),
            Node::MIdx(mi, r, c) => {
                let (r, c) = (self.ev(r)?.num()?, self.ev(c)?.num()?);
                let mm = self.st.mats.get(MATS[*mi]).ok_or_else(|| mk("UNDEFINED"))?;
                if r < 1.0 || c < 1.0 || r as usize > mm.len() || c as usize > mm[0].len() || r.fract() != 0.0 || c.fract() != 0.0 { return e("INVALID DIM"); }
                Val::Num(mm[r as usize - 1][c as usize - 1])
            }
            Node::YCall(y, x) => {
                let xv = match x { Some(x) => self.ev(x)?, None => Val::Num(self.get_var("X")) };
                match xv {
                    Val::List(l) => Val::List(l.iter().map(|v| self.eval_y(*y, *v)?.num()).collect::<R<_>>()?),
                    Val::Num(v) => self.eval_y(*y, v)?,
                    _ => return e("DATA TYPE"),
                }
            }
            Node::Neg(a) => m::neg(&self.ev(a)?)?,
            Node::Bin(op, a, b) => { let (a, b) = (self.ev(a)?, self.ev(b)?); self.binop(op, &a, &b)? }
            Node::Post(op, a) => { let a = self.ev(a)?; self.postop(op, &a)? }
            Node::Logic(op, a, b) => {
                let (a, b) = (self.ev(a)?, self.ev(b)?);
                match op.as_str() {
                    "and" => m::bin(&a, &b, &|x, y| Ok((x != 0.0 && y != 0.0) as i32 as f64))?,
                    "or" => m::bin(&a, &b, &|x, y| Ok((x != 0.0 || y != 0.0) as i32 as f64))?,
                    _ => m::bin(&a, &b, &|x, y| Ok(((x != 0.0) != (y != 0.0)) as i32 as f64))?,
                }
            }
            Node::Call(f, args, pos) => self.call(f, args, *pos)?,
        })
    }

    fn binop(&mut self, op: &str, a: &Val, b: &Val) -> R<Val> {
        let cmp = |f: fn(f64, f64) -> bool| m::bin(a, b, &move |x, y| Ok(f(x, y) as i32 as f64));
        match op {
            "+" => m::add(a, b), "-" => m::sub(a, b), "*" => m::mul(a, b), "/" => m::div(a, b), "^" => m::pow(a, b),
            "=" | "≠" => {
                let ne = op == "≠";
                match (a, b) {
                    (Val::Str(x), Val::Str(y)) => Ok(Val::Num(((x == y) != ne) as i32 as f64)),
                    (Val::Mat(x), Val::Mat(y)) => Ok(Val::Num(((x == y) != ne) as i32 as f64)),
                    _ => m::bin(a, b, &|x, y| Ok((((x - y).abs() <= 1e-12 * x.abs().max(y.abs())) != ne) as i32 as f64)),
                }
            }
            ">" => cmp(|x, y| x > y), "≥" => cmp(|x, y| x >= y), "<" => cmp(|x, y| x < y), "≤" => cmp(|x, y| x <= y),
            " nPr " => m::bin(a, b, &m::npr), " nCr " => m::bin(a, b, &m::ncr),
            "ˣ√" => m::bin(a, b, &|n, x| if n == 0.0 { e("DOMAIN") } else { m::pow_num(x, 1.0 / n) }),
            _ => e("SYNTAX"),
        }
    }
    fn postop(&mut self, op: &str, a: &Val) -> R<Val> {
        let deg = self.st.degree;
        match op {
            "²" => if let Val::Mat(_) = a { m::pow(a, &Val::Num(2.0)) } else { m::un(a, &|x| Ok(x * x)) },
            "³" => if let Val::Mat(_) = a { m::pow(a, &Val::Num(3.0)) } else { m::un(a, &|x| Ok(x * x * x)) },
            "⁻¹" => m::inv(a),
            "!" => m::un(a, &m::fact),
            "°" => m::un(a, &|x| Ok(if deg { x } else { x * std::f64::consts::PI / 180.0 })),
            "ʳ" => m::un(a, &|x| Ok(if deg { x * 180.0 / std::f64::consts::PI } else { x })),
            "ᵀ" => if let Val::Mat(mm) = a { Ok(Val::Mat(m::transpose(mm))) } else { e("DATA TYPE") },
            "%" => m::un(a, &|x| Ok(x / 100.0)),
            _ => e("SYNTAX"),
        }
    }

    fn lazy_parts<'n>(&self, args: &'n [Node]) -> R<(&'n Node, String)> {
        match args.get(1) { Some(Node::Var(v)) => Ok((&args[0], v.clone())), _ => e("SYNTAX") }
    }

    fn call(&mut self, f: &str, args: &[Node], pos: usize) -> R<Val> {
        let arity: (usize, usize) = match f {
            "rand" => (0, 1), "round(" | "min(" | "max(" | "mean(" => (1, 2),
            "lcm(" | "gcd(" | "augment(" | "R▶Pr(" | "R▶Pθ(" | "P▶Rx(" | "P▶Ry(" | "randM(" | "poissonpdf(" | "poissoncdf(" | "geometpdf(" | "geometcdf(" => (2, 2),
            "randInt(" | "randNorm(" | "randBin(" | "binompdf(" | "binomcdf(" => (2, 3),
            "normalpdf(" | "invNorm(" => (1, 3), "normalcdf(" => (2, 4),
            "seq(" => (4, 5), "nDeriv(" => (3, 4), "fnInt(" | "fMin(" | "fMax(" => (4, 5), "solve(" => (3, 4),
            _ => (1, 1),
        };
        if args.len() < arity.0 || args.len() > arity.1 { return e_at("ARGUMENT", pos); }
        let deg = self.st.degree;
        // lazy functions
        match f {
            "seq(" => {
                let (ex, v) = self.lazy_parts(args)?;
                let lo = self.ev(&args[2])?.num()?; let hi = self.ev(&args[3])?.num()?;
                let st = if let Some(a) = args.get(4) { self.ev(a)?.num()? } else { 1.0 };
                if st == 0.0 || (hi - lo) / st > 999.0 { return e("INVALID DIM"); }
                let mut out = vec![];
                let mut x = lo;
                while if st > 0.0 { x <= hi + 1e-12 } else { x >= hi - 1e-12 } { out.push(self.eval_at(ex, &v, x)?.num()?); x += st; }
                return Ok(Val::List(out));
            }
            "nDeriv(" | "fnInt(" | "fMin(" | "fMax(" | "solve(" => {
                let (ex, v) = self.lazy_parts(args)?;
                let ex = ex.clone();
                let a2 = self.ev(&args[2])?.num()?;
                let a3 = match (f, args.get(3)) { (_, Some(a)) => Some(self.ev(a)?), _ => None };
                let mut g = |x: f64| self.fx(&ex, &v, x);
                return Ok(Val::Num(match f {
                    "nDeriv(" => m::chk(m::nderiv(&mut g, a2, a3.map(|v| v.num()).transpose()?.unwrap_or(1e-3)))?,
                    "fnInt(" => m::chk(m::integrate(&mut g, a2, a3.unwrap().num()?)?)?,
                    "fMin(" => m::fmin(&mut g, a2, a3.unwrap().num()?, 1.0),
                    "fMax(" => m::fmin(&mut g, a2, a3.unwrap().num()?, -1.0),
                    _ => {
                        let (lo, hi) = match a3 { Some(Val::List(b)) if b.len() == 2 => (b[0], b[1]), Some(_) => return e("DATA TYPE"), None => (-1e99, 1e99) };
                        m::solve(&mut g, a2, lo, hi)?
                    }
                }));
            }
            _ => {}
        }
        let a: Vec<Val> = args.iter().map(|x| self.ev(x)).collect::<R<_>>()?;
        let num = |i: usize| -> R<f64> { a[i].num() };
        let opt = |i: usize, d: f64| -> R<f64> { a.get(i).map(|v| v.num()).unwrap_or(Ok(d)) };
        let u = |f: &dyn Fn(f64) -> R<f64>| m::un(&a[0], f);
        let count = |i: usize| -> R<Option<usize>> { match a.get(i) { Some(v) => { let n = v.int()?; if n < 1 { e("DOMAIN") } else { Ok(Some(n as usize)) } } None => Ok(None) } };
        Ok(match f {
            "sin(" => u(&|x| m::sin(x, deg))?, "cos(" => u(&|x| m::cos(x, deg))?, "tan(" => u(&|x| m::tan(x, deg))?,
            "sin⁻¹(" => u(&|x| if !(-1.0..=1.0).contains(&x) { e("DOMAIN") } else { Ok(m::from_rad(x.asin(), deg)) })?,
            "cos⁻¹(" => u(&|x| if !(-1.0..=1.0).contains(&x) { e("DOMAIN") } else { Ok(m::from_rad(x.acos(), deg)) })?,
            "tan⁻¹(" => u(&|x| Ok(m::from_rad(x.atan(), deg)))?,
            "sinh(" => u(&|x| Ok(x.sinh()))?, "cosh(" => u(&|x| Ok(x.cosh()))?, "tanh(" => u(&|x| Ok(x.tanh()))?,
            "sinh⁻¹(" => u(&|x| Ok(x.asinh()))?,
            "cosh⁻¹(" => u(&|x| if x < 1.0 { e("NONREAL ANS") } else { Ok(x.acosh()) })?,
            "tanh⁻¹(" => u(&|x| if x <= -1.0 || x >= 1.0 { e("DOMAIN") } else { Ok(x.atanh()) })?,
            "log(" => u(&m::log10)?, "ln(" => u(&m::ln)?,
            "10^(" => u(&|x| Ok(10f64.powf(x)))?, "e^(" => u(&|x| Ok(x.exp()))?,
            "√(" => u(&m::sqrt)?, "³√(" => u(&|x| Ok(x.cbrt()))?,
            "abs(" => if let Val::Mat(mm) = &a[0] { Val::Mat(m::mat_map(mm, &|v| Ok(v.abs()))?) } else { u(&|x| Ok(x.abs()))? },
            "round(" => { let d = a.get(1).cloned().unwrap_or(Val::Num(9.0)); if let Val::Mat(mm) = &a[0] { let d = d.num()?; Val::Mat(m::mat_map(mm, &|v| m::round_d(v, d))?) } else { m::bin(&a[0], &d, &m::round_d)? } }
            "iPart(" => u(&|x| Ok(x.trunc()))?, "fPart(" => u(&|x| Ok(round_sig(x.fract(), 12)))?, "int(" => u(&|x| Ok(x.floor()))?,
            "min(" | "max(" => {
                let mx = f == "max(";
                if a.len() == 1 {
                    let l = a[0].list()?; if l.is_empty() { return e("INVALID DIM"); }
                    Val::Num(l.iter().copied().fold(if mx { f64::MIN } else { f64::MAX }, |p, q| if mx { p.max(q) } else { p.min(q) }))
                } else { m::bin(&a[0], &a[1], &move |x, y| Ok(if mx { x.max(y) } else { x.min(y) }))? }
            }
            "lcm(" => m::bin(&a[0], &a[1], &m::lcm)?, "gcd(" => m::bin(&a[0], &a[1], &m::gcd)?,
            "not(" => u(&|x| Ok((x == 0.0) as i32 as f64))?,
            "rand" => match count(0)? { Some(n) => Val::List((0..n).map(|_| m::rand()).collect()), None => Val::Num(m::rand()) },
            "randInt(" => { let (lo, hi) = (num(0)?, num(1)?); match count(2)? { Some(n) => Val::List((0..n).map(|_| m::rand_int(lo, hi)).collect()), None => Val::Num(m::rand_int(lo, hi)) } }
            "randNorm(" => { let (mu, sd) = (num(0)?, num(1)?); match count(2)? { Some(n) => Val::List((0..n).map(|_| m::rand_norm(mu, sd)).collect()), None => Val::Num(m::rand_norm(mu, sd)) } }
            "randBin(" => { let (n0, p) = (num(0)?, num(1)?); match count(2)? { Some(n) => Val::List((0..n).map(|_| m::rand_bin(n0, p)).collect()), None => Val::Num(m::rand_bin(n0, p)) } }
            "randM(" => { let (r, c) = (a[0].int()?, a[1].int()?); if r < 1 || c < 1 || r > 99 || c > 99 { return e("INVALID DIM"); } Val::Mat((0..r).map(|_| (0..c).map(|_| m::rand_int(-9.0, 9.0)).collect()).collect()) }
            "dim(" => match &a[0] { Val::List(l) => Val::Num(l.len() as f64), Val::Mat(mm) => Val::List(vec![mm.len() as f64, mm[0].len() as f64]), _ => return e("DATA TYPE") },
            "sum(" => Val::Num(m::sum(a[0].list()?)),
            "prod(" => Val::Num(a[0].list()?.iter().product()),
            "mean(" => {
                let l = a[0].list()?;
                if let Some(fr) = a.get(1) { let fr = fr.list()?; if fr.len() != l.len() { return e("DIM MISMATCH"); } Val::Num(l.iter().zip(fr).map(|(x, w)| x * w).sum::<f64>() / m::sum(fr)) }
                else { Val::Num(m::mean(l)?) }
            }
            "median(" => Val::Num(m::median(a[0].list()?)?),
            "stdDev(" => Val::Num(m::variance(a[0].list()?)?.sqrt()),
            "variance(" => Val::Num(m::variance(a[0].list()?)?),
            "cumSum(" => { let mut s = 0.0; Val::List(a[0].list()?.iter().map(|x| { s += x; s }).collect()) }
            "ΔList(" => { let l = a[0].list()?; if l.len() < 2 { return e("INVALID DIM"); } Val::List(l.windows(2).map(|w| w[1] - w[0]).collect()) }
            "augment(" => match (&a[0], &a[1]) {
                (Val::List(x), Val::List(y)) => { let mut z = x.clone(); z.extend(y); Val::List(z) }
                (Val::Mat(x), Val::Mat(y)) => { if x.len() != y.len() { return e("DIM MISMATCH"); } Val::Mat(x.iter().zip(y).map(|(p, q)| { let mut r = p.clone(); r.extend(q); r }).collect()) }
                _ => return e("DATA TYPE"),
            },
            "det(" => if let Val::Mat(mm) = &a[0] { Val::Num(m::det(mm)?) } else { return e("DATA TYPE") },
            "identity(" => Val::Mat(m::identity(a[0].int()?.max(0) as usize)?),
            "rref(" | "ref(" => if let Val::Mat(mm) = &a[0] { Val::Mat(m::rref(mm, f == "rref(")) } else { return e("DATA TYPE") },
            "real(" | "conj(" => u(&|x| Ok(x))?, "imag(" => u(&|_| Ok(0.0))?,
            "angle(" => u(&|x| Ok(if x < 0.0 { m::from_rad(std::f64::consts::PI, deg) } else { 0.0 }))?,
            "R▶Pr(" => m::bin(&a[0], &a[1], &|x, y| Ok(x.hypot(y)))?,
            "R▶Pθ(" => m::bin(&a[0], &a[1], &|x, y| Ok(m::from_rad(y.atan2(x), deg)))?,
            "P▶Rx(" => m::bin(&a[0], &a[1], &|r, t| Ok(m::clean(r * m::to_rad(t, deg).cos())))?,
            "P▶Ry(" => m::bin(&a[0], &a[1], &|r, t| Ok(m::clean(r * m::to_rad(t, deg).sin())))?,
            "normalpdf(" => { let (mu, sd) = (opt(1, 0.0)?, opt(2, 1.0)?); u(&|x| m::normalpdf(x, mu, sd))? }
            "normalcdf(" => Val::Num(m::normalcdf(num(0)?, num(1)?, opt(2, 0.0)?, opt(3, 1.0)?)?),
            "invNorm(" => Val::Num(m::inv_norm(num(0)?, opt(1, 0.0)?, opt(2, 1.0)?)?),
            "binompdf(" | "binomcdf(" => {
                let (n, p) = (num(0)?, num(1)?);
                if n.fract() != 0.0 || n < 0.0 || !(0.0..=1.0).contains(&p) { return e("DOMAIN"); }
                let pdf: Vec<f64> = (0..=n as usize).map(|k| m::binompdf_one(n, p, k as f64)).collect::<R<_>>()?;
                let cdf: Vec<f64> = { let mut s = 0.0; pdf.iter().map(|x| { s += x; s.min(1.0) }).collect() };
                let cum = f == "binomcdf(";
                match a.get(2) {
                    None => Val::List(if cum { cdf } else { pdf }),
                    Some(x) => m::un(x, &|k| Ok(if cum { if k < 0.0 { 0.0 } else if k >= n { 1.0 } else { cdf[k.floor() as usize] } } else { m::binompdf_one(n, p, k)? }))?,
                }
            }
            "poissonpdf(" => { let mu = num(0)?; if mu <= 0.0 { return e("DOMAIN"); } m::un(&a[1], &|k| Ok(if k < 0.0 || k.fract() != 0.0 { 0.0 } else { (-mu + k * mu.ln() - m::ln_fact(k)).exp() }))? }
            "poissoncdf(" => { let mu = num(0)?; if mu <= 0.0 { return e("DOMAIN"); } m::un(&a[1], &|k| Ok((0..=k.floor().max(-1.0) as i64).map(|i| (-mu + i as f64 * mu.ln() - m::ln_fact(i as f64)).exp()).sum::<f64>().min(1.0)))? }
            "geometpdf(" => { let p = num(0)?; if p <= 0.0 || p > 1.0 { return e("DOMAIN"); } m::un(&a[1], &|k| Ok(if k < 1.0 { 0.0 } else { p * (1.0 - p).powf(k - 1.0) }))? }
            "geometcdf(" => { let p = num(0)?; if p <= 0.0 || p > 1.0 { return e("DOMAIN"); } m::un(&a[1], &|k| Ok(if k < 1.0 { 0.0 } else { 1.0 - (1.0 - p).powf(k.floor()) }))? }
            _ => return e("SYNTAX"),
        })
    }

    pub fn store(&mut self, t: &Target, v: &Val) -> R<()> {
        match t {
            Target::Var(n) => { let x = v.num()?; self.st.vars.insert(n.clone(), x); }
            Target::SVar(n) => self.set_special(n, v.num()?)?,
            Target::LVar(l) => { self.st.lists[*l] = v.list()?.clone(); self.graph.dirty = true; }
            Target::LIdx(l, idx) => {
                let i = self.ev(idx)?.num()?;
                let x = v.num()?;
                let lst = &mut self.st.lists[*l];
                if i.fract() != 0.0 || i < 1.0 || i as usize > lst.len() + 1 { return e("INVALID DIM"); }
                if i as usize == lst.len() + 1 { lst.push(x); } else { lst[i as usize - 1] = x; }
                self.graph.dirty = true;
            }
            Target::Dim(l) => {
                let n = v.int()?;
                if !(0..=999).contains(&n) { return e("INVALID DIM"); }
                self.st.lists[*l].resize(n as usize, 0.0);
            }
            Target::MVar(mi) => { if let Val::Mat(mm) = v { self.st.mats.insert(MATS[*mi].into(), mm.clone()); } else { return e("DATA TYPE"); } }
            Target::MIdx(mi, r, c) => {
                let (r, c) = (self.ev(r)?.num()?, self.ev(c)?.num()?);
                let x = v.num()?;
                let mm = self.st.mats.get_mut(MATS[*mi]).ok_or_else(|| mk("UNDEFINED"))?;
                if r < 1.0 || c < 1.0 || r as usize > mm.len() || c as usize > mm[0].len() { return e("INVALID DIM"); }
                mm[r as usize - 1][c as usize - 1] = x;
            }
            Target::YVar(y) => {
                if let Val::Str(s) = v { self.st.y[*y].t = tokenize_text(s); self.graph.dirty = true; } else { return e("DATA TYPE"); }
            }
        }
        Ok(())
    }

    pub fn run_stmt(&mut self, toks: &[String]) -> R<Out> {
        let mut p = Parser::new(toks);
        match p.stmt()? {
            Stmt::Cmd(name, args) => self.run_cmd(&name, &args),
            Stmt::Expr(ex, conv, target) => {
                let v = self.ev(&ex)?;
                if let Some(t) = target { self.store(&t, &v)?; }
                if !v.is_str() { self.st.ans = v.clone(); }
                Ok(Out::Val(v, conv))
            }
        }
    }
    pub fn eval_tokens(&mut self, toks: &[String]) -> R<Val> { let n = parse_expr(toks)?; self.ev(&n) }
    pub fn eval_num(&mut self, toks: &[String]) -> R<f64> { self.eval_tokens(toks)?.num() }
}
