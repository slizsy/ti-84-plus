#![windows_subsystem = "windows"]
//! TI-84 Plus: native frameless graphing calculator (Win32 layered window).
mod calc;
mod graph;
mod home;
mod lcd;
mod lcdfont;
mod mathlib;
mod menus;
mod parser;
mod prgm;
mod skin;
mod stat;
mod state;
mod value;

use calc::{Calc, Screen};
use skin::{Fonts, Skin};
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const T_BLINK: usize = 1;
const T_PROG: usize = 2;
const T_REPEAT: usize = 3;
const T_SAVE: usize = 4;
const CF_TEXT_W: u32 = 13;

struct Dib { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, bits: *mut u8, w: u32, h: u32 }
impl Drop for Dib {
    fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); DeleteObject(self.bmp); DeleteDC(self.dc); } }
}

struct App { hwnd: HWND, calc: Calc, fonts: Fonts, skin: Skin, dib: Option<Dib>, pressed: Option<&'static str>, repeat_n: u32 }

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

/// local time zone offset in seconds (used by the Clock app)
pub fn local_offset_secs() -> i64 {
    unsafe {
        let mut l = std::mem::zeroed();
        let mut u = std::mem::zeroed();
        GetLocalTime(&mut l);
        GetSystemTime(&mut u);
        let secs = |t: &windows_sys::Win32::Foundation::SYSTEMTIME| t.wHour as i64 * 3600 + t.wMinute as i64 * 60;
        let mut d = secs(&l) - secs(&u);
        if l.wDay != u.wDay { if (l.wYear, l.wMonth, l.wDay) > (u.wYear, u.wMonth, u.wDay) { d += 86400 } else { d -= 86400 } }
        d
    }
}

fn work_area() -> RECT {
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0) };
    r
}
fn default_height() -> u32 { let r = work_area(); (((r.bottom - r.top) as f32) * 0.88) as u32 }

impl App {
    fn present(&mut self) {
        let ind = if self.calc.second { 1 } else if self.calc.alpha { 2 } else { 0 };
        self.calc.render();
        self.skin.compose(&self.calc.lcd.px, self.calc.on, self.calc.st.contrast, self.pressed, ind);
        let (wd, ht) = (self.skin.w, self.skin.h);
        unsafe {
            let screen = GetDC(null_mut());
            if self.dib.as_ref().map(|d| d.w != wd || d.h != ht).unwrap_or(true) {
                self.dib = None;
                let dc = CreateCompatibleDC(screen);
                let mut bi: BITMAPINFO = std::mem::zeroed();
                bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                bi.bmiHeader.biWidth = wd as i32;
                bi.bmiHeader.biHeight = -(ht as i32);
                bi.bmiHeader.biPlanes = 1;
                bi.bmiHeader.biBitCount = 32;
                bi.bmiHeader.biCompression = BI_RGB;
                let mut bits: *mut core::ffi::c_void = null_mut();
                let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                let old = SelectObject(dc, bmp);
                self.dib = Some(Dib { dc, bmp, old, bits: bits as *mut u8, w: wd, h: ht });
            }
            let d = self.dib.as_ref().unwrap();
            let src = self.skin.frame.data();
            let dst = std::slice::from_raw_parts_mut(d.bits, src.len());
            for (s, o) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) { o[0] = s[2]; o[1] = s[1]; o[2] = s[0]; o[3] = s[3]; }
            let mut wr: RECT = std::mem::zeroed();
            GetWindowRect(self.hwnd, &mut wr);
            let pos = POINT { x: wr.left, y: wr.top };
            let size = SIZE { cx: wd as i32, cy: ht as i32 };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(self.hwnd, screen, &pos, &size, d.dc, &src_pt, 0, &blend, ULW_ALPHA);
            ReleaseDC(null_mut(), screen);
        }
    }
    fn resize(&mut self, h: u32) {
        let h = h.clamp(360, 2600);
        self.skin = Skin::new(h, &self.fonts);
        self.calc.st.scale = h as f64;
        unsafe { SetWindowPos(self.hwnd, null_mut(), 0, 0, self.skin.w as i32, h as i32, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE); }
        self.present();
    }
    /// side effects requested by the calculator (clipboard, programs)
    fn after_input(&mut self) {
        if let Some(s) = self.calc.clip_out.take() { set_clipboard(self.hwnd, &s); }
        if self.calc.clip_in_req {
            self.calc.clip_in_req = false;
            let msg = match get_clipboard(self.hwnd).and_then(|t| serde_json::from_str::<state::State>(&t).ok()) {
                Some(mut st) => {
                    st.scale = self.calc.st.scale; st.topmost = self.calc.st.topmost; st.pos = self.calc.st.pos;
                    self.calc.st = st; self.calc.graph.dirty = true; self.calc.sync_mode(); self.calc.save();
                    "Received"
                }
                None => "No calc data",
            };
            self.calc.home.print_left(msg);
        }
        self.sync_prog_timer();
    }
    fn sync_prog_timer(&self) {
        unsafe {
            if self.calc.prog.is_some() { SetTimer(self.hwnd, T_PROG, 10, None); } else { KillTimer(self.hwnd, T_PROG); }
        }
    }
    fn key(&mut self, id: &'static str) { self.calc.press(id); self.after_input(); self.present(); }
    fn act(&mut self, a: &str) { self.calc.act(a); self.after_input(); self.present(); }
}

fn with_app<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn set_clipboard(hwnd: HWND, s: &str) {
    unsafe {
        if OpenClipboard(hwnd) == 0 { return; }
        EmptyClipboard();
        let wide = w(s);
        let h = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        if !h.is_null() {
            let p = GlobalLock(h) as *mut u16;
            std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
            GlobalUnlock(h);
            SetClipboardData(CF_TEXT_W, h as HANDLE);
        }
        CloseClipboard();
    }
}
fn get_clipboard(hwnd: HWND) -> Option<String> {
    unsafe {
        if OpenClipboard(hwnd) == 0 { return None; }
        let h = GetClipboardData(CF_TEXT_W);
        let mut out = None;
        if !h.is_null() {
            let p = GlobalLock(h as HGLOBAL) as *const u16;
            if !p.is_null() {
                let mut n = 0; while *p.add(n) != 0 { n += 1; }
                out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
                GlobalUnlock(h as HGLOBAL);
            }
        }
        CloseClipboard();
        out
    }
}

/// taskbar icon: the calculator body itself, rendered small and centered in a square
fn make_icon(size: u32, fonts: &Fonts) -> HICON {
    let sk = Skin::new(size, fonts);
    let mut dst = vec![0u8; (size * size * 4) as usize];
    let off = (size - sk.w) / 2;
    let src = sk.base.data();
    for y in 0..size {
        for x in 0..sk.w {
            let s = ((y * sk.w + x) * 4) as usize;
            let d = ((y * size + x + off) * 4) as usize;
            dst[d] = src[s + 2]; dst[d + 1] = src[s + 1]; dst[d + 2] = src[s]; dst[d + 3] = src[s + 3];
        }
    }
    unsafe {
        let color = CreateBitmap(size as i32, size as i32, 1, 32, dst.as_ptr() as _);
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, null());
        let ii = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let h = CreateIconIndirect(&ii);
        DeleteObject(color); DeleteObject(mask);
        h
    }
}

fn lparam_xy(l: LPARAM) -> (i32, i32) { ((l & 0xffff) as i16 as i32, ((l >> 16) & 0xffff) as i16 as i32) }

const REPEATABLE: &[&str] = &["up", "down", "left", "right", "del"];

fn context_menu(hwnd: HWND) {
    let (top, h) = with_app(|a| (a.calc.st.topmost, a.skin.h)).unwrap_or((false, 0));
    let wa = work_area();
    let wh = (wa.bottom - wa.top) as u32;
    let cmd = unsafe {
        let m = CreatePopupMenu();
        AppendMenuW(m, MF_STRING | if top { MF_CHECKED } else { 0 }, 1, w("Always on top").as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        for (i, (name, f)) in [("Small", 0.6), ("Medium", 0.75), ("Large", 0.88)].iter().enumerate() {
            let target = (wh as f32 * f) as u32;
            let chk = if (h as i32 - target as i32).abs() < 4 { MF_CHECKED } else { 0 };
            AppendMenuW(m, MF_STRING | chk, 2 + i, w(&format!("Size: {name}")).as_ptr());
        }
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        AppendMenuW(m, MF_STRING, 5, w("Copy Ans\tCtrl+C").as_ptr());
        AppendMenuW(m, MF_STRING, 6, w("Paste\tCtrl+V").as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        AppendMenuW(m, MF_STRING, 7, w("Minimize").as_ptr());
        AppendMenuW(m, MF_STRING, 8, w("Close").as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let c = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null());
        DestroyMenu(m);
        c
    };
    match cmd {
        1 => {
            let on = with_app(|a| { a.calc.st.topmost = !a.calc.st.topmost; a.calc.st.topmost }).unwrap_or(false);
            unsafe { SetWindowPos(hwnd, if on { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE); }
        }
        2..=4 => { let f = [0.6, 0.75, 0.88][(cmd - 2) as usize]; with_app(|a| a.resize((wh as f32 * f) as u32)); }
        5 => { with_app(|a| set_clipboard(hwnd, &value::fmt_val(&a.calc.st.ans, value::Conv::None))); }
        6 => paste(hwnd),
        7 => unsafe { ShowWindow(hwnd, SW_MINIMIZE); },
        8 => unsafe { DestroyWindow(hwnd); },
        _ => {}
    }
}
fn paste(hwnd: HWND) {
    let Some(text) = get_clipboard(hwnd) else { return };
    let text = text.replace(['\r', '\n'], "");
    with_app(|a| {
        for t in parser::tokenize_text(&text) { if a.calc.prog.is_none() { a.calc.act(&t); } }
        a.after_input();
        a.present();
    });
}

fn char_key(c: char) -> Option<&'static str> {
    Some(match c {
        '0' => "0", '1' => "1", '2' => "2", '3' => "3", '4' => "4", '5' => "5", '6' => "6", '7' => "7", '8' => "8", '9' => "9",
        '.' => "dot", '+' => "add", '-' => "sub", '*' => "mul", '/' => "div", '^' => "pow", '(' => "lp", ')' => "rp", ',' => "comma", '~' => "neg",
        _ => return None,
    })
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let (x, y) = lparam_xy(lp);
            let hit = with_app(|a| a.skin.hit(x as f32, y as f32)).flatten();
            match hit {
                Some(id) => {
                    SetCapture(hwnd);
                    with_app(|a| {
                        a.pressed = Some(id);
                        a.repeat_n = 0;
                        if REPEATABLE.contains(&id) { SetTimer(hwnd, T_REPEAT, 420, None); }
                        a.key(id);
                    });
                }
                None => {
                    // drag the calculator by its body
                    ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                    with_app(|a| {
                        let mut r: RECT = std::mem::zeroed();
                        GetWindowRect(hwnd, &mut r);
                        a.calc.st.pos = Some((r.left, r.top));
                    });
                }
            }
            0
        }
        WM_LBUTTONUP => {
            KillTimer(hwnd, T_REPEAT);
            ReleaseCapture();
            with_app(|a| { if a.pressed.take().is_some() { a.present(); } });
            0
        }
        WM_RBUTTONUP => { context_menu(hwnd); 0 }
        WM_SETCURSOR => {
            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            let mut r: RECT = std::mem::zeroed();
            GetWindowRect(hwnd, &mut r);
            let over = with_app(|a| a.skin.hit((pt.x - r.left) as f32, (pt.y - r.top) as f32).is_some()).unwrap_or(false);
            SetCursor(LoadCursorW(null_mut(), if over { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) & 0xffff) as i16;
            let ctrl = (wp & 0xffff) as u32 & 0x0008 != 0;
            with_app(|a| {
                if ctrl {
                    let h = a.skin.h as f32 * if delta > 0 { 1.06 } else { 1.0 / 1.06 };
                    a.resize(h as u32);
                } else {
                    a.act(if delta > 0 { "#UP" } else { "#DOWN" });
                }
            });
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = wp as u16;
            let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
            if ctrl && vk == b'V' as u16 { paste(hwnd); return 0; }
            if ctrl && vk == b'C' as u16 { with_app(|a| set_clipboard(hwnd, &value::fmt_val(&a.calc.st.ans, value::Conv::None))); return 0; }
            if msg == WM_SYSKEYDOWN && vk == VK_F4 { DestroyWindow(hwnd); return 0; }
            let id: Option<&'static str> = match vk {
                VK_RETURN => Some("enter"), VK_BACK | VK_DELETE => Some("del"), VK_ESCAPE => Some("clear"),
                VK_UP => Some("up"), VK_DOWN => Some("down"), VK_LEFT => Some("left"), VK_RIGHT => Some("right"),
                VK_F1 => Some("y="), VK_F2 => Some("window"), VK_F3 => Some("zoom"), VK_F4 => Some("trace"), VK_F5 => Some("graph"),
                VK_TAB => Some("2nd"), VK_F6 => Some("alpha"), VK_F7 => Some("mode"), VK_F8 => Some("math"), VK_F9 => Some("on"),
                _ => None,
            };
            if let Some(id) = id { with_app(|a| a.key(id)); return 0; }
            match vk {
                VK_HOME => { with_app(|a| a.act("#BOL")); }
                VK_END => { with_app(|a| a.act("#EOL")); }
                VK_INSERT => { with_app(|a| a.act("#INS")); }
                VK_PRIOR => { with_app(|a| a.act("#UP")); }
                VK_NEXT => { with_app(|a| a.act("#DOWN")); }
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            0
        }
        WM_CHAR => {
            let Some(c) = char::from_u32(wp as u32) else { return 0 };
            if (c as u32) < 0x20 { return 0; }
            if let Some(id) = char_key(c) { with_app(|a| a.key(id)); return 0; }
            let tok = match c {
                'a'..='z' | 'A'..='Z' => c.to_ascii_uppercase().to_string(),
                ' ' | '"' | ':' | '?' | '=' | '<' | '>' | '!' | '{' | '}' | '[' | ']' => c.to_string(),
                _ => return 0,
            };
            with_app(|a| { a.calc.second = false; a.act(&tok); });
            0
        }
        WM_TIMER => {
            match wp {
                T_BLINK => { with_app(|a| { a.calc.blink = !a.calc.blink; a.present(); }); }
                T_PROG => {
                    with_app(|a| {
                        let t0 = std::time::Instant::now();
                        while a.calc.prog.as_ref().map(|p| p.wait.is_none()).unwrap_or(false) && t0.elapsed().as_millis() < 12 {
                            a.calc.prgm_tick(64);
                        }
                        a.after_input();
                        a.present();
                    });
                }
                T_REPEAT => {
                    with_app(|a| {
                        if let Some(id) = a.pressed {
                            if a.repeat_n == 0 { SetTimer(hwnd, T_REPEAT, 60, None); }
                            a.repeat_n += 1;
                            a.key(id);
                        }
                    });
                }
                T_SAVE => { with_app(|a| a.calc.save()); }
                _ => {}
            }
            0
        }
        WM_MOVE => {
            with_app(|a| { let mut r: RECT = std::mem::zeroed(); GetWindowRect(hwnd, &mut r); a.calc.st.pos = Some((r.left, r.top)); });
            0
        }
        WM_DPICHANGED => 0,
        WM_DESTROY => {
            with_app(|a| { a.calc.save(); a.dib = None; });
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// headless test mode: ti84 --shot out.png [--h 900] [--keys "2,add,3,enter"] [--fresh]
fn shot(args: &[String]) {
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = get("--shot").unwrap();
    let h: u32 = get("--h").and_then(|s| s.parse().ok()).unwrap_or(900);
    let mut calc = Calc::new();
    if args.iter().any(|a| a == "--fresh") { calc.st = state::State::default(); }
    let fonts = Fonts::load();
    let mut skin = Skin::new(h, &fonts);
    let mut pressed = None;
    for k in get("--keys").unwrap_or_default().split(',').filter(|s| !s.is_empty()) {
        if let Some(t) = k.strip_prefix('#').map(|_| k).or_else(|| k.strip_prefix("tok:")) { calc.act(&t.replace('_', " ")); }
        else if let Some(id) = calc::KEYS.iter().find(|d| d.id == k).map(|d| d.id) { calc.press(id); pressed = None; }
        else if k == "wait" { for _ in 0..2000 { if calc.prog.as_ref().map(|p| p.wait.is_none()).unwrap_or(false) { calc.prgm_tick(100); } } }
        else if let Some(id) = k.strip_prefix("hold:") { pressed = skin::KEYS.iter().find(|d| d.id == id).map(|d| d.id); }
    }
    while calc.prog.as_ref().map(|p| p.wait.is_none()).unwrap_or(false) { calc.prgm_tick(1000); }
    if let Some(txt) = get("--txt") {
        let mut s: String = calc.home.grid.iter().map(|r| r.iter().collect::<String>().trim_end().to_string() + "\n").collect();
        s += &format!("line: {}\n", value::tstr(&calc.home.line.t));
        s += &format!("screen: {}\n", match &calc.scr { Screen::Home => "Home".into(), Screen::Err(e) => format!("Err {}", e.kind), Screen::Graph => "Graph".into(),
            Screen::Table => "Table".into(), Screen::Menu(_) => "Menu".into(), Screen::ListEdit => "ListEdit".into(), Screen::YEdit => "YEdit".into(), _ => "Other".into() });
        s += &format!("Y1: {}  L1: {:?}  vars: {:?}\n", value::tstr(&calc.st.y[0].t), calc.st.lists[0], calc.st.vars);
        s += &format!("graph: tx={} msg={:?} win={:?}\n", calc.graph.tx, calc.graph.msg, (calc.st.win.xmin, calc.st.win.xmax, calc.st.win.ymin, calc.st.win.ymax));
        std::fs::write(txt, s).unwrap();
    }
    if let Some(inp) = get("--eval") {
        let mut out = String::new();
        for line in std::fs::read_to_string(&inp).unwrap().lines() {
            let mut r = String::new();
            for st in parser::split_stmts(&parser::tokenize_text(line)) {
                r = match calc.run_stmt(&st) {
                    Ok(parser::Out::Val(v, conv)) => if matches!(v, value::Val::Mat(_)) { value::fmt_mat_lines(&v, conv).join("/") } else { value::fmt_val(&v, conv) },
                    Ok(parser::Out::Lines(l)) => l.join("|"),
                    Ok(_) => "Done".into(),
                    Err(e) => format!("ERR:{}", e.kind),
                };
            }
            out += &format!("{line}\t{r}\n");
        }
        std::fs::write(get("--evalout").unwrap(), out).unwrap();
        return;
    }
    calc.blink = true;
    calc.render();
    skin.compose(&calc.lcd.px, calc.on, calc.st.contrast, pressed, 0);
    if args.iter().any(|a| a == "--lcd") {
        let mut pm = tiny_skia::Pixmap::new(96 * 3 + 6, 64 * 3 + 6).unwrap();
        pm.fill(tiny_skia::Color::from_rgba8(150, 160, 148, 255));
        let mut p = tiny_skia::Paint::default();
        p.set_color_rgba8(20, 25, 22, 255);
        for y in 0..64 { for x in 0..96 { if calc.lcd.px[y * 96 + x] != 0 {
            pm.fill_rect(tiny_skia::Rect::from_xywh(3.0 + x as f32 * 3.0, 3.0 + y as f32 * 3.0, 3.0, 3.0).unwrap(), &p, tiny_skia::Transform::identity(), None);
        } } }
        pm.save_png(&out).unwrap();
        return;
    }
    skin.frame.save_png(&out).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--shot") { shot(&args); return; }
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hinst = GetModuleHandleW(null());
        let cls = w("TI84Native");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0, cbWndExtra: 0,
            hInstance: hinst,
            hIcon: LoadIconW(hinst, 1 as _),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);

        let calc = Calc::new();
        let fonts = Fonts::load();
        let h = if calc.st.scale >= 360.0 { calc.st.scale as u32 } else { default_height() };
        let skin = Skin::new(h, &fonts);
        let wa = work_area();
        let (mut x, mut y) = calc.st.pos.unwrap_or((wa.right - skin.w as i32 - 40, wa.top + (wa.bottom - wa.top - h as i32) / 2));
        // keep on-screen
        let (vx, vy) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (vw, vh) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        if x < vx - skin.w as i32 / 2 || x > vx + vw - 60 || y < vy - 20 || y > vy + vh - 60 { x = wa.right - skin.w as i32 - 40; y = wa.top + 20; }
        let topmost = calc.st.topmost;
        let ex = WS_EX_LAYERED | WS_EX_APPWINDOW | if topmost { WS_EX_TOPMOST } else { 0 };
        let hwnd = CreateWindowExW(ex, cls.as_ptr(), w("TI-84 Plus").as_ptr(), WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU,
            x, y, skin.w as i32, h as i32, null_mut(), null_mut(), hinst, null());
        if hwnd.is_null() { return; }
        for (size, which) in [(64u32, ICON_BIG), (32, ICON_SMALL)] {
            let hi = make_icon(size, &fonts);
            if !hi.is_null() { SendMessageW(hwnd, WM_SETICON, which as usize, hi as isize); }
        }
        APP.with(|a| *a.borrow_mut() = Some(App { hwnd, calc, fonts, skin, dib: None, pressed: None, repeat_n: 0 }));
        with_app(|a| a.present());
        ShowWindow(hwnd, SW_SHOW);
        SetTimer(hwnd, T_BLINK, 480, None);
        SetTimer(hwnd, T_SAVE, 20000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = Screen::Home;
    }
}
