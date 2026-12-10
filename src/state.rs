//! Persistent calculator memory.
use crate::mathlib::Matrix;
use crate::parser::Node;
use crate::value::Val;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Win { pub xmin: f64, pub xmax: f64, pub xscl: f64, pub ymin: f64, pub ymax: f64, pub yscl: f64, pub xres: f64 }
impl Default for Win {
    fn default() -> Self { Win { xmin: -10.0, xmax: 10.0, xscl: 1.0, ymin: -10.0, ymax: 10.0, yscl: 1.0, xres: 1.0 } }
}
impl Win {
    pub fn get(&self, n: &str) -> Option<f64> {
        Some(match n { "Xmin" => self.xmin, "Xmax" => self.xmax, "Xscl" => self.xscl, "Ymin" => self.ymin, "Ymax" => self.ymax, "Yscl" => self.yscl, "Xres" => self.xres, _ => return None })
    }
    pub fn set(&mut self, n: &str, v: f64) {
        match n { "Xmin" => self.xmin = v, "Xmax" => self.xmax = v, "Xscl" => self.xscl = v, "Ymin" => self.ymin = v, "Ymax" => self.ymax = v, "Yscl" => self.yscl = v, "Xres" => self.xres = v, _ => {} }
    }
    pub fn dx(&self) -> f64 { (self.xmax - self.xmin) / 94.0 }
    pub fn dy(&self) -> f64 { (self.ymax - self.ymin) / 62.0 }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct YFn { pub t: Vec<String>, pub on: bool }

#[derive(Clone, Serialize, Deserialize)]
pub struct Plot { pub on: bool, pub typ: usize, pub x: usize, pub y: usize, pub mark: usize }

#[derive(Clone, Serialize, Deserialize)]
pub enum DrawItem {
    Line(f64, f64, f64, f64),
    H(f64),
    V(f64),
    Circle(f64, f64, f64),
    Fn(Node),
    Inv(Node),
    Tan(Node, f64),
    Shade(Node, Node, Option<f64>, Option<f64>),
    Text(f64, f64, String),
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub notation: u8,
    pub float: i32,
    pub degree: bool,
    pub dot: bool,
    pub coord: bool,
    pub grid: bool,
    pub axes: bool,
    pub label: bool,
    pub expr: bool,
    pub vars: HashMap<String, f64>,
    pub ans: Val,
    pub lists: Vec<Vec<f64>>,
    pub mats: HashMap<String, Matrix>,
    pub y: Vec<YFn>,
    pub win: Win,
    pub zprev: Option<Win>,
    pub zsto: Option<Win>,
    pub zfact: (f64, f64),
    pub tbl_start: f64,
    pub tbl_step: f64,
    pub tbl_ask: bool,
    pub plots: Vec<Plot>,
    pub stats: HashMap<String, f64>,
    pub reg_eq: Option<Vec<String>>,
    pub progs: BTreeMap<String, Vec<Vec<String>>>,
    pub entries: Vec<Vec<String>>,
    pub draw: Vec<DrawItem>,
    pub contrast: i32,
    pub solver_eq: Vec<String>,
    pub solver_lo: f64,
    pub solver_hi: f64,
    pub scale: f64,
    pub topmost: bool,
    pub pos: Option<(i32, i32)>,
}

impl Default for State {
    fn default() -> Self {
        State {
            notation: 0, float: -1, degree: false, dot: false,
            coord: true, grid: false, axes: true, label: false, expr: true,
            vars: HashMap::new(), ans: Val::Num(0.0),
            lists: vec![vec![]; 6], mats: HashMap::new(),
            y: (0..10).map(|_| YFn { t: vec![], on: true }).collect(),
            win: Win::default(), zprev: None, zsto: None, zfact: (4.0, 4.0),
            tbl_start: 0.0, tbl_step: 1.0, tbl_ask: false,
            plots: (0..3).map(|_| Plot { on: false, typ: 0, x: 0, y: 1, mark: 0 }).collect(),
            stats: HashMap::new(), reg_eq: None, progs: BTreeMap::new(), entries: vec![], draw: vec![],
            contrast: 0, solver_eq: vec![], solver_lo: -1e99, solver_hi: 1e99,
            scale: 0.0, topmost: false, pos: None,
        }
    }
}

pub fn state_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("TI84_STATE") { return p.into(); }
    let base = std::env::var("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    let p = base.join("TI84").join("memory.json");
    // one-time migration from the old GX84 folder
    let old = base.join("GX84").join("memory.json");
    if !p.exists() && old.exists() {
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let _ = std::fs::copy(&old, &p);
    }
    p
}
impl State {
    pub fn load() -> State {
        let mut s: State = std::fs::read_to_string(state_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        s.lists.resize(6, vec![]);
        s.y.resize(10, YFn { t: vec![], on: true });
        s
    }
    pub fn save(&self) {
        let p = state_path();
        if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
        if let Ok(t) = serde_json::to_string(self) { let _ = std::fs::write(p, t); }
    }
}
