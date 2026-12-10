//! Values, errors and TI-style number formatting.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicI32, AtomicU8, Ordering};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Val {
    Num(f64),
    List(Vec<f64>),
    Mat(Vec<Vec<f64>>),
    Str(String),
}
impl Default for Val {
    fn default() -> Self { Val::Num(0.0) }
}

#[derive(Clone, Debug)]
pub struct CalcErr {
    pub kind: &'static str,
    pub pos: Option<usize>,
    pub prog: Option<(String, usize)>,
    pub y_index: Option<usize>,
}
pub type R<T> = Result<T, CalcErr>;

pub fn e<T>(kind: &'static str) -> R<T> { Err(CalcErr { kind, pos: None, prog: None, y_index: None }) }
pub fn e_at<T>(kind: &'static str, pos: usize) -> R<T> { Err(CalcErr { kind, pos: Some(pos), prog: None, y_index: None }) }
pub fn mk(kind: &'static str) -> CalcErr { CalcErr { kind, pos: None, prog: None, y_index: None } }

impl Val {
    pub fn num(&self) -> R<f64> { if let Val::Num(x) = self { Ok(*x) } else { e("DATA TYPE") } }
    pub fn int(&self) -> R<i64> {
        let x = self.num()?;
        if x.fract() != 0.0 { return e("DOMAIN"); }
        Ok(x as i64)
    }
    pub fn list(&self) -> R<&Vec<f64>> { if let Val::List(l) = self { Ok(l) } else { e("DATA TYPE") } }
    pub fn is_str(&self) -> bool { matches!(self, Val::Str(_)) }
}

/* ---------- display mode (global, mirrored from State) ---------- */
pub static NOTATION: AtomicU8 = AtomicU8::new(0); // 0 normal, 1 sci, 2 eng
pub static FLOAT: AtomicI32 = AtomicI32::new(-1); // -1 float, else fix digits
pub fn set_mode(notation: u8, float: i32) {
    NOTATION.store(notation, Ordering::Relaxed);
    FLOAT.store(float, Ordering::Relaxed);
}

/* ---------- character cells ---------- */
pub const XBAR: char = '\u{E001}';
pub const YBAR: char = '\u{E002}';
/// Split a display string into LCD cells (folds x̄ / ȳ into single cells).
pub fn cells(s: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    for c in s.chars() {
        if c == '\u{304}' {
            match out.last() {
                Some('x') => { out.pop(); out.push(XBAR); }
                Some('y') => { out.pop(); out.push(YBAR); }
                _ => {}
            }
            continue;
        }
        out.push(c);
    }
    out
}
pub fn clen(s: &str) -> usize { cells(s).len() }
pub fn cstr(c: &[char]) -> String {
    let mut s = String::new();
    for &ch in c {
        match ch { XBAR => s.push_str("x\u{304}"), YBAR => s.push_str("y\u{304}"), _ => s.push(ch) }
    }
    s
}
pub fn truncate(s: &str, n: usize) -> String { let c = cells(s); cstr(&c[..c.len().min(n)]) }

/* ---------- number formatting ---------- */
pub fn round_sig(x: f64, sig: usize) -> f64 {
    if x == 0.0 || !x.is_finite() { return x; }
    format!("{:.*e}", sig.max(1) - 1, x).parse().unwrap_or(x)
}

pub fn fmt_num(x: f64) -> String { fmt_num_opts(x, 10, false) }
pub fn fmt_float(x: f64) -> String { fmt_num_opts(x, 10, true) }

pub fn fmt_num_opts(x: f64, sig: usize, force_float: bool) -> String {
    if x.is_nan() { return "undef".into(); }
    if x.is_infinite() { return if x > 0.0 { "9.999999999ᴇ99".into() } else { "⁻9.999999999ᴇ99".into() }; }
    let fl = if force_float { -1 } else { FLOAT.load(Ordering::Relaxed) };
    let nt = if force_float { 0 } else { NOTATION.load(Ordering::Relaxed) };
    if x == 0.0 {
        let base = if fl > 0 { format!("0.{}", "0".repeat(fl as usize)) } else { "0".into() };
        return if nt != 0 && fl >= 0 { base + "ᴇ0" } else { base };
    }
    let neg = x < 0.0;
    let ax = round_sig(x.abs(), sig.min(15));
    let mut s;
    if nt == 0 && ax < 10f64.powi(sig as i32) && ax >= 1e-3 {
        if fl < 0 {
            s = format!("{}", round_sig(ax, sig));
        } else {
            s = format!("{:.*}", fl as usize, ax);
            let digits = s.replace('.', "").trim_start_matches('0').len();
            if digits > sig { s = format!("{}", round_sig(ax, sig)); }
        }
        if s.starts_with("0.") { s.remove(0); }
    } else {
        let p = if fl < 0 { sig - 1 } else { (fl as usize).min(sig - 1) };
        let es = format!("{:.*e}", p, ax);
        let (m0, e0) = es.split_once('e').unwrap();
        let mut m = m0.to_string();
        let mut ex: i32 = e0.parse().unwrap_or(0);
        if nt == 2 {
            let k = ex.rem_euclid(3);
            if k > 0 {
                let mv: f64 = m.parse::<f64>().unwrap_or(0.0) * 10f64.powi(k);
                let d = if fl < 0 { (sig as i32 - 1 - k).max(0) as usize } else { fl as usize };
                m = format!("{:.*}", d, mv);
                ex -= k;
            }
        }
        if fl < 0 && m.contains('.') {
            m = m.trim_end_matches('0').trim_end_matches('.').to_string();
        }
        s = format!("{}ᴇ{}", m, if ex < 0 { format!("⁻{}", -ex) } else { ex.to_string() });
    }
    if neg { format!("⁻{}", s) } else { s }
}

/// Format to fit within n cells (tables, editors).
pub fn fmt_fit(x: f64, n: usize) -> String {
    for sig in (1..=10).rev() {
        let s = fmt_num_opts(x, sig, false);
        if clen(&s) <= n { return s; }
    }
    truncate(&fmt_num_opts(x, 1, false), n)
}

pub fn to_frac(x: f64) -> Option<String> {
    if x.fract() == 0.0 { return Some(fmt_num(x)); }
    let ax = x.abs();
    let (mut h1, mut h0, mut k1, mut k0) = (1f64, 0f64, 0f64, 1f64);
    let mut b = ax;
    for _ in 0..40 {
        let a = b.floor();
        let h = a * h1 + h0; h0 = h1; h1 = h;
        let k = a * k1 + k0; k0 = k1; k1 = k;
        if k1 >= 10000.0 { return None; }
        if (ax - h1 / k1).abs() <= 1e-11 * ax.max(1.0) {
            return Some(format!("{}{}/{}", if x < 0.0 { "⁻" } else { "" }, h1, k1));
        }
        let f = b - a;
        if f < 1e-14 { break; }
        b = 1.0 / f;
    }
    None
}

pub fn to_dms(x: f64) -> String {
    let neg = x < 0.0;
    let a = x.abs();
    let mut d = a.floor();
    let mf = (a - d) * 60.0;
    let mut m = mf.floor();
    let mut s = round_sig((mf - m) * 60.0, 8);
    if s >= 60.0 { s -= 60.0; m += 1.0; }
    if m >= 60.0 { m -= 60.0; d += 1.0; }
    format!("{}{}°{}'{}\"", if neg { "⁻" } else { "" }, d, m, fmt_num_opts(s, 8, true))
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Conv { None, Frac, Dec, Dms }

fn num_conv(x: f64, how: Conv) -> String {
    match how {
        Conv::Frac => to_frac(x).unwrap_or_else(|| fmt_num(x)),
        Conv::Dms => to_dms(x),
        _ => fmt_num(x),
    }
}

pub fn fmt_val(v: &Val, how: Conv) -> String {
    match v {
        Val::Str(s) => s.clone(),
        Val::Num(x) => num_conv(*x, how),
        Val::List(l) => format!("{{{}}}", l.iter().map(|x| num_conv(*x, if how == Conv::Dms { Conv::None } else { how })).collect::<Vec<_>>().join(" ")),
        Val::Mat(_) => fmt_mat_lines(v, how).join("\n"),
    }
}

pub fn fmt_mat_lines(v: &Val, how: Conv) -> Vec<String> {
    let m = match v { Val::Mat(m) => m, _ => return vec![] };
    let rows = m.len();
    let ncols = m.first().map(|r| r.len()).unwrap_or(0);
    let mut cols: Vec<Vec<String>> = vec![];
    for j in 0..ncols {
        let col: Vec<String> = m.iter().map(|r| num_conv(r[j], if how == Conv::Dms { Conv::None } else { how })).collect();
        let w = col.iter().map(|s| clen(s)).max().unwrap_or(0);
        cols.push(col.into_iter().map(|s| format!("{}{}", " ".repeat(w - clen(&s)), s)).collect());
    }
    (0..rows).map(|i| {
        let body: Vec<&str> = cols.iter().map(|c| c[i].as_str()).collect();
        format!("{}[{}]{}", if i == 0 { "[" } else { " " }, body.join(" "), if i == rows - 1 { "]" } else { "" })
    }).collect()
}

/// characters of a string as one-char tokens
pub fn num_toks(s: &str) -> Vec<String> { s.chars().map(|c| c.to_string()).collect() }
pub fn tstr(t: &[String]) -> String { t.concat() }
