//! 96x64 monochrome LCD framebuffer.
use crate::lcdfont;
use crate::value::cells;

pub const W: i32 = 96;
pub const H: i32 = 64;

#[derive(Clone, Copy, PartialEq)]
pub enum CurKind { Block, Ins, Second, Alpha, AlphaLower }

pub struct Lcd { pub px: Vec<u8>, pub blink: bool, pub cur: CurKind }

impl Lcd {
    pub fn new() -> Self { Lcd { px: vec![0; (W * H) as usize], blink: true, cur: CurKind::Block } }
    pub fn clear(&mut self) { self.px.iter_mut().for_each(|p| *p = 0); }
    pub fn get(&self, x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < W && y < H && self.px[(y * W + x) as usize] != 0 }
    pub fn pix(&mut self, x: i32, y: i32, on: bool) {
        if x < 0 || y < 0 || x >= W || y >= H { return; }
        self.px[(y * W + x) as usize] = on as u8;
    }
    pub fn xor(&mut self, x: i32, y: i32) { let v = self.get(x, y); self.pix(x, y, !v); }
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool) {
        for j in y..y + h { for i in x..x + w { self.pix(i, j, on); } }
    }
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, on: bool) {
        let (mut x0, mut y0, x1, y1) = (x0.round() as i32, y0.round() as i32, x1.round() as i32, y1.round() as i32);
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        for _ in 0..2000 {
            self.pix(x0, y0, on);
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }
    fn glyph_at(&mut self, x: i32, y: i32, ch: char, inv: bool) {
        let g = lcdfont::large(ch);
        for (r, bits) in g.iter().enumerate() {
            for c in 0..5 {
                let on = bits & (1 << (4 - c)) != 0;
                self.pix(x + c, y + r as i32, on != inv);
            }
        }
    }
    /// character cell (row 0-7, col 0-15)
    pub fn cell(&mut self, row: i32, col: i32, ch: char, inv: bool) {
        if !(0..8).contains(&row) || !(0..16).contains(&col) { return; }
        let (x, y) = (col * 6, row * 8);
        self.fill(x, y, 6, 8, inv);
        self.glyph_at(x, y, ch, inv);
    }
    pub fn text(&mut self, row: i32, col: i32, s: &str, inv: bool) -> i32 {
        let cs = cells(s);
        for (i, c) in cs.iter().enumerate() { self.cell(row, col + i as i32, *c, inv); }
        cs.len() as i32
    }
    pub fn right(&mut self, row: i32, s: &str, inv: bool) {
        let mut cs = cells(s);
        if cs.len() > 16 { cs.truncate(15); cs.push('…'); }
        let n = cs.len() as i32;
        for (i, c) in cs.iter().enumerate() { self.cell(row, 16 - n + i as i32, *c, inv); }
    }
    /// blinking cursor drawn over `under`
    pub fn cursor(&mut self, row: i32, col: i32, under: char) {
        if !self.blink { self.cell(row, col, under, false); return; }
        if !(0..8).contains(&row) || !(0..16).contains(&col) { return; }
        let (x, y) = (col * 6, row * 8);
        match self.cur {
            CurKind::Ins => { self.cell(row, col, under, false); self.fill(x, y + 6, 5, 1, true); }
            CurKind::Block => { self.fill(x, y, 6, 8, false); self.fill(x, y, 5, 7, true); }
            CurKind::Second => { self.fill(x, y, 6, 8, false); self.fill(x, y, 5, 7, true); self.glyph_at(x, y, '↑', true); }
            CurKind::Alpha | CurKind::AlphaLower => {
                self.fill(x, y, 6, 8, false); self.fill(x, y, 5, 7, true);
                self.glyph_at(x, y, if self.cur == CurKind::Alpha { 'A' } else { 'a' }, true);
            }
        }
    }
    /// small font at pixel coords (4px advance); returns width
    pub fn small(&mut self, x: i32, y: i32, s: &str, inv: bool, bg: bool) -> i32 {
        let cs = cells(s);
        if bg { self.fill(x, y, cs.len() as i32 * 4 + 1, 6, inv); }
        for (i, ch) in cs.iter().enumerate() {
            let g = lcdfont::small(*ch);
            let gx = x + 1 + i as i32 * 4;
            for (r, bits) in g.iter().enumerate() {
                for c in 0..3 {
                    if bits & (1 << (2 - c)) != 0 { self.pix(gx + c, y + r as i32, !inv); }
                }
            }
        }
        cs.len() as i32 * 4
    }
    /// large glyphs at a pixel x position (tables / list editor)
    pub fn text_px(&mut self, px: i32, row: i32, s: &str, inv: bool) {
        for (i, ch) in cells(s).iter().enumerate() { self.glyph_at(px + i as i32 * 6, row * 8, *ch, inv); }
    }
    pub fn busy(&mut self, phase: u32) {
        for i in 0..4 { self.pix(91 + i, 0, ((i as u32 + phase) % 4) < 2); }
    }
}
