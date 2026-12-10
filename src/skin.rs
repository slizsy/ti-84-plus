//! Calculator body: vector-drawn faceplate (black TI-84 Plus style), key geometry, LCD compositing.
use fontdue::{Font, FontSettings};
use tiny_skia::*;

/// design frame, in units
pub const UW: f32 = 340.0;
pub const UH: f32 = 740.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Style { Black, White, Gray, Blue, Green, FKey, Arrow(u8) }

pub struct KeyG { pub id: &'static str, pub cx: f32, pub cy: f32, pub w: f32, pub h: f32, pub st: Style, pub lab: &'static str, pub l2: &'static str, pub la: &'static str }

const fn k(id: &'static str, cx: f32, cy: f32, w: f32, h: f32, st: Style, lab: &'static str, l2: &'static str, la: &'static str) -> KeyG {
    KeyG { id, cx, cy, w, h, st, lab, l2, la }
}
use Style::*;
const BW: f32 = 38.0;
const BH: f32 = 20.0;
const NW: f32 = 44.0;
const NH: f32 = 31.0;
const OW: f32 = 40.0;
const OH: f32 = 22.0;
pub const KEYS: &[KeyG] = &[
    k("y=", 65.0, 249.0, 42.0, 13.0, FKey, "Y=", "STAT PLOT", "F1"),
    k("window", 116.0, 250.5, 42.0, 13.0, FKey, "WINDOW", "TBLSET", "F2"),
    k("zoom", 167.0, 251.0, 42.0, 13.0, FKey, "ZOOM", "FORMAT", "F3"),
    k("trace", 218.0, 250.5, 42.0, 13.0, FKey, "TRACE", "CALC", "F4"),
    k("graph", 269.0, 249.0, 42.0, 13.0, FKey, "GRAPH", "TABLE", "F5"),
    k("2nd", 64.0, 311.0, BW, BH, Blue, "2ND", "", ""),
    k("mode", 115.0, 316.0, BW, BH, Black, "MODE", "QUIT", ""),
    k("del", 166.0, 318.0, BW, BH, Black, "DEL", "INS", ""),
    k("alpha", 64.0, 349.0, BW, BH, Green, "ALPHA", "A-LOCK", ""),
    k("xt", 115.0, 354.0, BW, BH, Black, "X,T,θ,n", "LINK", ""),
    k("stat", 166.0, 356.0, BW, BH, Black, "STAT", "LIST", ""),
    k("math", 64.0, 386.0, BW, BH, Black, "MATH", "TEST", "A"),
    k("apps", 115.0, 391.0, BW, BH, Black, "APPS", "ANGLE", "B"),
    k("prgm", 166.0, 393.0, BW, BH, Black, "PRGM", "DRAW", "C"),
    k("vars", 217.0, 391.0, BW, BH, Black, "VARS", "DISTR", ""),
    k("clear", 271.0, 384.0, BW, BH, Black, "CLEAR", "", ""),
    k("inv", 64.0, 424.0, BW, BH, Black, "x⁻¹", "MATRIX", "D"),
    k("sin", 115.0, 428.0, BW, BH, Black, "SIN", "SIN⁻¹", "E"),
    k("cos", 166.0, 431.0, BW, BH, Black, "COS", "COS⁻¹", "F"),
    k("tan", 217.0, 428.0, BW, BH, Black, "TAN", "TAN⁻¹", "G"),
    k("pow", 271.0, 422.0, BW, BH, Black, "^", "π", "H"),
    k("sq", 64.0, 462.0, BW, BH, Black, "x²", "√", "I"),
    k("comma", 115.0, 466.0, BW, BH, Black, ",", "EE", "J"),
    k("lp", 166.0, 468.0, BW, BH, Black, "(", "{", "K"),
    k("rp", 217.0, 466.0, BW, BH, Black, ")", "}", "L"),
    k("div", 271.0, 460.0, OW, OH, Gray, "÷", "e", "M"),
    k("log", 64.0, 500.0, BW, BH, Black, "LOG", "10ˣ", "N"),
    k("7", 118.0, 510.0, NW, NH, White, "7", "u", "O"),
    k("8", 169.0, 513.0, NW, NH, White, "8", "v", "P"),
    k("9", 220.0, 510.0, NW, NH, White, "9", "w", "Q"),
    k("mul", 271.0, 498.0, OW, OH, Gray, "×", "[", "R"),
    k("ln", 64.0, 539.0, BW, BH, Black, "LN", "eˣ", "S"),
    k("4", 118.0, 559.0, NW, NH, White, "4", "L4", "T"),
    k("5", 169.0, 562.0, NW, NH, White, "5", "L5", "U"),
    k("6", 220.0, 559.0, NW, NH, White, "6", "L6", "V"),
    k("sub", 271.0, 537.0, OW, OH, Gray, "−", "]", "W"),
    k("sto", 64.0, 578.0, BW, BH, Black, "STO→", "RCL", "X"),
    k("1", 118.0, 608.0, NW, NH, White, "1", "L1", "Y"),
    k("2", 169.0, 611.0, NW, NH, White, "2", "L2", "Z"),
    k("3", 220.0, 608.0, NW, NH, White, "3", "L3", "θ"),
    k("add", 271.0, 576.0, OW, OH, Gray, "+", "MEM", "\""),
    k("on", 66.0, 620.0, BW, BH, Black, "ON", "OFF", ""),
    k("0", 118.0, 658.0, NW, NH, White, "0", "CATALOG", "␣"),
    k("dot", 169.0, 660.0, NW, NH, White, ".", "i", ":"),
    k("neg", 220.0, 658.0, NW, NH, White, "(−)", "ANS", "?"),
    k("enter", 271.0, 624.0, OW, 46.0, Gray, "ENTER", "ENTRY", "SOLVE"),
    k("up", 250.0, 297.0, 30.0, 20.0, Arrow(0), "", "", ""),
    k("down", 250.0, 345.0, 30.0, 20.0, Arrow(1), "", "", ""),
    k("left", 220.0, 321.0, 22.0, 34.0, Arrow(2), "", "", ""),
    k("right", 280.0, 321.0, 22.0, 34.0, Arrow(3), "", "", ""),
];
const DPAD: (f32, f32) = (250.0, 321.0);

/* LCD placement (units) */
const BEZ: (f32, f32, f32, f32) = (42.0, 48.0, 256.0, 172.0);
const SCR: (f32, f32, f32, f32) = (53.0, 59.0, 234.0, 150.0);

pub struct Fonts { pub bold: Font, pub sym: Font, pub title: Font, pub reg: Font }
impl Fonts {
    pub fn load() -> Fonts {
        let f = |b: &'static [u8]| Font::from_bytes(b, FontSettings::default()).expect("font");
        Fonts {
            bold: f(include_bytes!("C:/Windows/Fonts/arialbd.ttf")),
            reg: f(include_bytes!("C:/Windows/Fonts/arial.ttf")),
            sym: f(include_bytes!("C:/Windows/Fonts/seguisym.ttf")),
            title: f(include_bytes!("C:/Windows/Fonts/georgiaz.ttf")),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Align { L, C, R }

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color { Color::from_rgba8(r, g, b, a) }
fn hex(h: u32) -> Color { rgba((h >> 16) as u8, (h >> 8) as u8, h as u8, 255) }

pub struct Skin { pub s: f32, pub w: u32, pub h: u32, pub base: Pixmap, pub frame: Pixmap }

/// rounded rect with separate top / bottom radii
fn rrect(x: f32, y: f32, w: f32, h: f32, rt: f32, rb: f32) -> Path {
    let c = 0.5523;
    let mut p = PathBuilder::new();
    p.move_to(x + rt, y);
    p.line_to(x + w - rt, y);
    p.cubic_to(x + w - rt * (1.0 - c), y, x + w, y + rt * (1.0 - c), x + w, y + rt);
    p.line_to(x + w, y + h - rb);
    p.cubic_to(x + w, y + h - rb * (1.0 - c), x + w - rb * (1.0 - c), y + h, x + w - rb, y + h);
    p.line_to(x + rb, y + h);
    p.cubic_to(x + rb * (1.0 - c), y + h, x, y + h - rb * (1.0 - c), x, y + h - rb);
    p.line_to(x, y + rt);
    p.cubic_to(x, y + rt * (1.0 - c), x + rt * (1.0 - c), y, x + rt, y);
    p.close();
    p.finish().unwrap()
}
fn key_path(kg: &KeyG, dy: f32) -> Path {
    let (x, y) = (kg.cx - kg.w / 2.0, kg.cy - kg.h / 2.0 + dy);
    let r = match kg.st { White => kg.h * 0.48, Gray => 10.0, FKey => kg.h / 2.0, _ => 8.0 };
    rrect(x, y, kg.w, kg.h, r, r)
}
fn solid(c: Color) -> Paint<'static> { let mut p = Paint::default(); p.set_color(c); p.anti_alias = true; p }
fn vgrad(y0: f32, y1: f32, stops: &[(f32, Color)]) -> Paint<'static> {
    let mut p = Paint::default();
    p.anti_alias = true;
    p.shader = LinearGradient::new(Point::from_xy(0.0, y0), Point::from_xy(0.0, y1),
        stops.iter().map(|(o, c)| GradientStop::new(*o, *c)).collect(), SpreadMode::Pad, Transform::identity()).unwrap();
    p
}
fn hgrad(x0: f32, x1: f32, stops: &[(f32, Color)]) -> Paint<'static> {
    let mut p = Paint::default();
    p.anti_alias = true;
    p.shader = LinearGradient::new(Point::from_xy(x0, 0.0), Point::from_xy(x1, 0.0),
        stops.iter().map(|(o, c)| GradientStop::new(*o, *c)).collect(), SpreadMode::Pad, Transform::identity()).unwrap();
    p
}

impl Skin {
    pub fn new(height: u32, f: &Fonts) -> Skin {
        let s = height as f32 / UH;
        let w = (UW * s).round() as u32;
        let mut base = Pixmap::new(w, height).unwrap();
        let mut sk = Skin { s, w, h: height, base: Pixmap::new(1, 1).unwrap(), frame: Pixmap::new(w, height).unwrap() };
        sk.draw_body(&mut base, f);
        sk.base = base;
        sk
    }
    fn tf(&self) -> Transform { Transform::from_scale(self.s, self.s) }

    fn draw_body(&self, pm: &mut Pixmap, f: &Fonts) {
        let t = self.tf();
        // drop shadow-free silhouette: outer black shell
        let shell = rrect(0.5, 0.5, UW - 1.0, UH - 1.0, 34.0, 46.0);
        pm.fill_path(&shell, &hgrad(0.0, UW, &[(0.0, hex(0x2c2d31)), (0.05, hex(0x141518)), (0.5, hex(0x1b1c1f)), (0.95, hex(0x141518)), (1.0, hex(0x2c2d31))]), FillRule::Winding, t, None);
        pm.stroke_path(&shell, &solid(rgba(90, 92, 98, 200)), &Stroke { width: 1.2, ..Default::default() }, t, None);
        // side grips: slight raised rails
        for (x0, x1) in [(6.0, 15.0), (UW - 15.0, UW - 6.0)] {
            let p = rrect(x0, 290.0, x1 - x0, 400.0, 4.5, 4.5);
            pm.fill_path(&p, &hgrad(x0, x1, &[(0.0, hex(0x1a1b1e)), (0.5, hex(0x2a2b2f)), (1.0, hex(0x151618))]), FillRule::Winding, t, None);
        }
        // inner keypad panel (slightly lighter, recessed edge)
        let panel = rrect(17.0, 262.0, UW - 34.0, UH - 285.0, 16.0, 34.0);
        pm.fill_path(&panel, &vgrad(262.0, UH, &[(0.0, hex(0x202125)), (1.0, hex(0x18191c))]), FillRule::Winding, t, None);
        pm.stroke_path(&panel, &solid(rgba(0, 0, 0, 160)), &Stroke { width: 1.0, ..Default::default() }, t, None);

        // silver faceplate
        let fp = rrect(19.0, 7.0, UW - 38.0, 263.0, 22.0, 12.0);
        pm.fill_path(&fp, &vgrad(7.0, 270.0, &[(0.0, hex(0xe6e7e8)), (0.55, hex(0xdadbdc)), (1.0, hex(0xc9cacc))]), FillRule::Winding, t, None);
        pm.stroke_path(&fp, &solid(rgba(255, 255, 255, 150)), &Stroke { width: 0.8, ..Default::default() }, Transform::from_translate(0.0, 0.6).post_scale(self.s, self.s), None);
        pm.stroke_path(&fp, &solid(rgba(70, 72, 76, 200)), &Stroke { width: 0.8, ..Default::default() }, t, None);

        // title
        self.text(pm, f, "GX-84 Plus", 15.5, UW / 2.0, 28.0, hex(0x3a3b3e), Align::C, 2);
        self.text(pm, f, "GRAPHING CALCULATOR", 6.2, UW / 2.0, 41.0, hex(0x55575b), Align::C, 0);

        // LCD bezel + glass
        let (bx, by, bw, bh) = BEZ;
        let bez = rrect(bx, by, bw, bh, 7.0, 7.0);
        pm.fill_path(&bez, &vgrad(by, by + bh, &[(0.0, hex(0x2e3033)), (1.0, hex(0x3e4044))]), FillRule::Winding, t, None);
        let (sx, sy, sw, sh) = SCR;
        let glass = rrect(sx - 3.0, sy - 3.0, sw + 6.0, sh + 6.0, 3.0, 3.0);
        pm.fill_path(&glass, &solid(hex(0x8f998d)), FillRule::Winding, t, None);
        let scr = rrect(sx - 3.0, sy - 3.0, sw + 6.0, sh + 6.0, 3.0, 3.0);
        pm.stroke_path(&scr, &solid(rgba(0, 0, 0, 90)), &Stroke { width: 1.6, ..Default::default() }, t, None);

        // keys + labels
        for kg in KEYS { self.draw_key(pm, f, kg); }
        self.draw_dpad(pm);
    }

    fn draw_label_pair(&self, pm: &mut Pixmap, f: &Fonts, cx: f32, y: f32, l2: &str, la: &str, size: f32) {
        let blue = hex(0x5b9fe6);
        let green = hex(0x5fc58b);
        let gap = 4.0;
        let w2 = self.measure(f, l2, size, 0);
        let wa = self.measure(f, la, size, 0);
        if la.is_empty() { self.text(pm, f, l2, size, cx, y, blue, Align::C, 0); return; }
        if l2.is_empty() { self.text(pm, f, la, size, cx, y, green, Align::C, 0); return; }
        let x0 = cx - (w2 + gap + wa) / 2.0;
        self.text(pm, f, l2, size, x0, y, blue, Align::L, 0);
        self.text(pm, f, la, size, x0 + w2 + gap, y, green, Align::L, 0);
    }

    fn draw_key(&self, pm: &mut Pixmap, f: &Fonts, kg: &KeyG) {
        if let Arrow(_) = kg.st { return; }
        let t = self.tf();
        let y0 = kg.cy - kg.h / 2.0;
        let y1 = kg.cy + kg.h / 2.0;
        // labels above
        let ly = match kg.st { FKey => kg.cy - 9.5, White => y0 - 3.5, _ => y0 - 3.0 };
        if kg.id == "enter" { self.draw_label_pair(pm, f, kg.cx, ly, kg.l2, kg.la, 6.4); }
        else if kg.id == "0" {
            self.text(pm, f, "CATALOG", 6.6, kg.cx - 6.0, ly, hex(0x5b9fe6), Align::C, 0);
            self.text(pm, f, "␣", 7.0, kg.cx + 20.0, ly, hex(0x5fc58b), Align::C, 0);
        } else { self.draw_label_pair(pm, f, kg.cx, ly, kg.l2, kg.la, 6.8); }

        // shadow
        let sh = key_path(kg, 1.6);
        pm.fill_path(&sh, &solid(rgba(0, 0, 0, if kg.st == FKey { 70 } else { 170 })), FillRule::Winding, t, None);
        let p = key_path(kg, 0.0);
        let (top, mid, bot, edge, txt) = match kg.st {
            Black => (hex(0x45464b), hex(0x26272b), hex(0x141517), rgba(110, 112, 118, 160), hex(0xf4f4f4)),
            White => (hex(0xffffff), hex(0xf1f1ef), hex(0xcfd0cd), rgba(120, 120, 118, 200), hex(0x1a1a1c)),
            Gray => (hex(0xe3e4e6), hex(0xc3c4c7), hex(0x9c9da1), rgba(90, 92, 96, 200), hex(0xffffff)),
            Blue => (hex(0x7db4f0), hex(0x3f86d6), hex(0x2a62a8), rgba(20, 50, 100, 200), hex(0xffffff)),
            Green => (hex(0x95e2b5), hex(0x55bf85), hex(0x379761), rgba(20, 80, 45, 200), hex(0xffffff)),
            FKey => (hex(0xe4e5e7), hex(0xc4c5c8), hex(0xa4a5a8), rgba(80, 82, 86, 200), hex(0x303134)),
            Arrow(_) => unreachable!(),
        };
        pm.fill_path(&p, &vgrad(y0, y1, &[(0.0, top), (0.45, mid), (1.0, bot)]), FillRule::Winding, t, None);
        pm.stroke_path(&p, &solid(edge), &Stroke { width: 0.9, ..Default::default() }, t, None);
        // glossy highlight
        let hl = rrect(kg.cx - kg.w / 2.0 + 3.0, y0 + 1.2, kg.w - 6.0, kg.h * 0.32, kg.h * 0.16, kg.h * 0.16);
        pm.fill_path(&hl, &solid(rgba(255, 255, 255, match kg.st { Black => 22, White => 90, _ => 55 })), FillRule::Winding, t, None);

        // main legend
        let (size, font) = match kg.st {
            White => (if kg.lab.len() > 2 { 12.0 } else { 15.5 }, 1),
            Gray => (if kg.lab == "ENTER" { 7.6 } else { 15.0 }, 1),
            FKey => (6.2, 1),
            _ => (if kg.lab.chars().count() > 5 { 7.2 } else { 8.4 }, 1),
        };
        let color = if kg.id == "apps" { hex(0xc49af0) } else { txt };
        let cy = kg.cy + size * 0.36;
        self.text(pm, f, kg.lab, size, kg.cx, cy, color, Align::C, font);
    }

    fn draw_dpad(&self, pm: &mut Pixmap) {
        let t = self.tf();
        let (cx, cy) = DPAD;
        let mut pb = PathBuilder::new();
        pb.push_oval(Rect::from_xywh(cx - 46.0, cy - 41.0, 92.0, 82.0).unwrap());
        let outer = pb.finish().unwrap();
        let mut pb = PathBuilder::new();
        pb.push_oval(Rect::from_xywh(cx - 44.0, cy - 39.0, 88.0, 80.0).unwrap());
        let sh = pb.finish().unwrap();
        pm.fill_path(&sh, &solid(rgba(0, 0, 0, 160)), FillRule::Winding, Transform::from_translate(0.0, 2.0).post_scale(self.s, self.s), None);
        pm.fill_path(&outer, &vgrad(cy - 41.0, cy + 41.0, &[(0.0, hex(0xeeeff0)), (0.5, hex(0xcfd0d2)), (1.0, hex(0xa9aaad))]), FillRule::Winding, t, None);
        pm.stroke_path(&outer, &solid(rgba(70, 72, 76, 220)), &Stroke { width: 1.0, ..Default::default() }, t, None);
        // grooves (X)
        let mut pb = PathBuilder::new();
        for (dx, dy) in [(1.0f32, 1.0f32), (1.0, -1.0)] {
            pb.move_to(cx - 30.0 * dx, cy - 27.0 * dy);
            pb.line_to(cx - 12.0 * dx, cy - 11.0 * dy);
            pb.move_to(cx + 12.0 * dx, cy + 11.0 * dy);
            pb.line_to(cx + 30.0 * dx, cy + 27.0 * dy);
        }
        let gr = pb.finish().unwrap();
        pm.stroke_path(&gr, &solid(rgba(90, 92, 96, 200)), &Stroke { width: 1.4, line_cap: LineCap::Round, ..Default::default() }, t, None);
        // hub
        let mut pb = PathBuilder::new();
        pb.push_oval(Rect::from_xywh(cx - 13.0, cy - 13.0, 26.0, 26.0).unwrap());
        let hub = pb.finish().unwrap();
        pm.fill_path(&hub, &vgrad(cy - 13.0, cy + 13.0, &[(0.0, hex(0x9fa1a5)), (1.0, hex(0xd7d8da))]), FillRule::Winding, t, None);
        pm.stroke_path(&hub, &solid(rgba(80, 82, 86, 200)), &Stroke { width: 0.8, ..Default::default() }, t, None);
        let mut pb = PathBuilder::new();
        pb.push_oval(Rect::from_xywh(cx - 3.5, cy - 7.0, 7.0, 14.0).unwrap());
        let gem = pb.finish().unwrap();
        pm.fill_path(&gem, &vgrad(cy - 7.0, cy + 7.0, &[(0.0, hex(0x6fc79a)), (0.5, hex(0x3b8fd8)), (1.0, hex(0x6fc79a))]), FillRule::Winding, t, None);
        // arrows
        let tri = |pm: &mut Pixmap, pts: [(f32, f32); 3]| {
            let mut pb = PathBuilder::new();
            pb.move_to(pts[0].0, pts[0].1); pb.line_to(pts[1].0, pts[1].1); pb.line_to(pts[2].0, pts[2].1); pb.close();
            pm.fill_path(&pb.finish().unwrap(), &solid(hex(0x55575c)), FillRule::Winding, t, None);
        };
        tri(pm, [(cx, cy - 33.0), (cx - 6.0, cy - 25.0), (cx + 6.0, cy - 25.0)]);
        tri(pm, [(cx, cy + 33.0), (cx - 6.0, cy + 25.0), (cx + 6.0, cy + 25.0)]);
        tri(pm, [(cx - 38.0, cy), (cx - 30.0, cy - 6.0), (cx - 30.0, cy + 6.0)]);
        tri(pm, [(cx + 38.0, cy), (cx + 30.0, cy - 6.0), (cx + 30.0, cy + 6.0)]);
    }

    /* ---------- text ---------- */

    fn pick<'a>(f: &'a Fonts, c: char, which: u8) -> &'a Font {
        let pri = match which { 2 => &f.title, 3 => &f.reg, _ => &f.bold };
        if pri.lookup_glyph_index(c) != 0 { pri } else { &f.sym }
    }
    pub fn measure(&self, f: &Fonts, s: &str, size: f32, which: u8) -> f32 {
        let px = size * self.s;
        s.chars().map(|c| { let (b, k) = sup(c); Self::pick(f, b, which).metrics(b, px * k).advance_width }).sum::<f32>() / self.s
    }
    /// draw text; (x, y) in units, y = baseline
    pub fn text(&self, pm: &mut Pixmap, f: &Fonts, s: &str, size: f32, x: f32, y: f32, color: Color, al: Align, which: u8) {
        if s.is_empty() { return; }
        let px = size * self.s;
        let w = self.measure(f, s, size, which) * self.s;
        let mut pen = x * self.s - match al { Align::L => 0.0, Align::C => w / 2.0, Align::R => w };
        let base0 = y * self.s;
        let c = color.to_color_u8();
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let data = pm.data_mut();
        for ch0 in s.chars() {
            let (ch, k) = sup(ch0);
            let font = Self::pick(f, ch, which);
            let (m, bmp) = font.rasterize(ch, px * k);
            let base = if k < 1.0 { base0 - px * 0.42 } else { base0 };
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (base - m.height as f32 - m.ymin as f32).round() as i32;
            for j in 0..m.height as i32 {
                for i in 0..m.width as i32 {
                    let cov = bmp[(j * m.width as i32 + i) as usize] as u32;
                    if cov == 0 { continue; }
                    let (x, y) = (gx + i, gy + j);
                    if x < 0 || y < 0 || x >= pw || y >= ph { continue; }
                    let o = ((y * pw + x) * 4) as usize;
                    let a = cov * c.alpha() as u32 / 255;
                    let ia = 255 - a;
                    data[o] = ((c.red() as u32 * a + data[o] as u32 * ia) / 255) as u8;
                    data[o + 1] = ((c.green() as u32 * a + data[o + 1] as u32 * ia) / 255) as u8;
                    data[o + 2] = ((c.blue() as u32 * a + data[o + 2] as u32 * ia) / 255) as u8;
                    data[o + 3] = (a + data[o + 3] as u32 * ia / 255) as u8;
                }
            }
            pen += m.advance_width;
        }
    }

    /* ---------- per-frame composite ---------- */
    pub fn compose(&mut self, lcd: &[u8], on: bool, contrast: i32, pressed: Option<&str>, ind: u8) {
        self.frame.data_mut().copy_from_slice(self.base.data());
        let t = self.tf();
        let (sx, sy, sw, _) = SCR;
        let p = sw / 96.0;
        if on {
            let a = (205 + contrast * 12).clamp(80, 255) as u8;
            // ghost grid shadow, then pixels
            let ink = solid(rgba(22, 27, 24, a));
            let ghost = solid(rgba(0, 0, 0, 40));
            let mut pb = PathBuilder::new();
            let mut gb = PathBuilder::new();
            for y in 0..64 {
                for x in 0..96 {
                    if lcd[y * 96 + x] != 0 {
                        let r = Rect::from_xywh(sx + x as f32 * p + 0.08, sy + y as f32 * p + 0.08, p * 0.9, p * 0.9).unwrap();
                        pb.push_rect(r);
                        gb.push_rect(Rect::from_xywh(r.x() + 0.7, r.y() + 0.7, r.width(), r.height()).unwrap());
                    }
                }
            }
            if let Some(g) = gb.finish() { self.frame.fill_path(&g, &ghost, FillRule::Winding, t, None); }
            if let Some(path) = pb.finish() { self.frame.fill_path(&path, &ink, FillRule::Winding, t, None); }
        }
        // 2nd / alpha indicator: tiny lit dot on the corresponding key
        if ind != 0 {
            let id = if ind == 1 { "2nd" } else { "alpha" };
            if let Some(kg) = KEYS.iter().find(|k| k.id == id) {
                let mut pb = PathBuilder::new();
                pb.push_oval(Rect::from_xywh(kg.cx + kg.w / 2.0 - 7.0, kg.cy - kg.h / 2.0 + 3.0, 3.6, 3.6).unwrap());
                self.frame.fill_path(&pb.finish().unwrap(), &solid(rgba(255, 255, 255, 230)), FillRule::Winding, t, None);
            }
        }
        if let Some(id) = pressed {
            if let Some(kg) = KEYS.iter().find(|k| k.id == id) {
                let path = match kg.st {
                    Arrow(d) => {
                        let (cx, cy) = DPAD;
                        let r = match d { 0 => (cx - 18.0, cy - 40.0, 36.0, 26.0), 1 => (cx - 18.0, cy + 14.0, 36.0, 26.0), 2 => (cx - 45.0, cy - 18.0, 30.0, 36.0), _ => (cx + 15.0, cy - 18.0, 30.0, 36.0) };
                        let mut pb = PathBuilder::new();
                        pb.push_oval(Rect::from_xywh(r.0, r.1, r.2, r.3).unwrap());
                        pb.finish().unwrap()
                    }
                    _ => key_path(kg, 0.0),
                };
                self.frame.fill_path(&path, &solid(rgba(0, 0, 0, 80)), FillRule::Winding, t, None);
            }
        }
    }

    /// key under a window-pixel position
    pub fn hit(&self, x: f32, y: f32) -> Option<&'static str> {
        let (ux, uy) = (x / self.s, y / self.s);
        let (cx, cy) = DPAD;
        let (dx, dy) = (ux - cx, uy - cy);
        if (dx / 46.0).powi(2) + (dy / 41.0).powi(2) <= 1.0 {
            if dx.abs() < 13.0 && dy.abs() < 13.0 { return None; }
            return Some(if dy.abs() * 1.12 > dx.abs() { if dy < 0.0 { "up" } else { "down" } } else if dx < 0.0 { "left" } else { "right" });
        }
        KEYS.iter().filter(|k| !matches!(k.st, Arrow(_)))
            .find(|k| (ux - k.cx).abs() <= k.w / 2.0 + 2.0 && (uy - k.cy).abs() <= k.h / 2.0 + 2.5)
            .map(|k| k.id)
    }
    pub fn opaque(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return false; }
        self.base.data()[((y as u32 * self.w + x as u32) * 4 + 3) as usize] > 20
    }
}

/// superscript characters are drawn as small raised base glyphs
fn sup(c: char) -> (char, f32) {
    match c { '⁻' => ('-', 0.62), '¹' => ('1', 0.62), '²' => ('2', 0.62), 'ˣ' => ('x', 0.62), _ => (c, 1.0) }
}