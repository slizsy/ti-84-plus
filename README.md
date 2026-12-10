<div align="center">

# GX-84 Plus

**A native, frameless TI-84 Plus style graphing calculator for Windows, written in Rust.**

No browser, no webview, no window chrome. The calculator body *is* the window.

<img src="docs/screenshots/home.png" width="300" alt="GX-84 Plus home screen">
&nbsp;&nbsp;
<img src="docs/screenshots/graph.png" width="300" alt="GX-84 Plus graphing two functions">

</div>

---

## Highlights

- **Shaped, borderless window.** Drawn with per-pixel alpha (`UpdateLayeredWindow`), so the rounded body floats on your desktop. Drag the body to move it; the keys stay clickable.
- **Faithful 96×64 LCD.** Real pixel fonts (5×7 large, 3×5 small), visible pixel grid, ghosting, and adjustable contrast (`2ND` + `▲`/`▼`).
- **Every key works.** That includes all `2ND` and `ALPHA` functions, A-LOCK, INS, ENTRY recall, RCL, and the `ON` break key for running programs.
- **TI-style math semantics.** Implicit multiplication, `⁻2²` = `⁻4`, left-associative `^`, automatic `Ans` insertion, and optional closing parentheses. Errors behave like the real thing (`ERR:SYNTAX` → `1:Quit 2:Goto`).
- **Vector-drawn faceplate.** Everything is rendered with [tiny-skia](https://github.com/RazrFalcon/tiny-skia) and [fontdue](https://github.com/mooman219/fontdue) at any size, with no bitmaps, so it stays sharp from small to full-screen height.
- **Persistent memory.** Variables, lists, matrices, programs, Y= functions, window settings and the window position survive restarts.

## Features

| Area | What's there |
| --- | --- |
| **Home screen** | Expressions, `→` store, `:` chaining, ENTRY history, `▶Frac`, `▶Dec`, `▶DMS`, Normal/Sci/Eng, Float/Fix 0–9, Radian/Degree |
| **Math** | Trig and inverse trig, logs, roots, `ˣ√`, `nPr`/`nCr`/`!`, `round`, `iPart`/`fPart`/`int`, `gcd`/`lcm`, `fMin`/`fMax`, `nDeriv`, `fnInt`, `solve`, random numbers |
| **Graphing** | Y₁–Y₀, Connected/Dot, Grid, Axes, Labels, CoordOn/Off, TRACE across functions and stat plots |
| **CALC** | value, zero, minimum, maximum, intersect, dy/dx, ∫f(x)dx (with shading) |
| **ZOOM** | ZBox, Zoom In/Out, ZDecimal, ZSquare, ZStandard, ZTrig, ZInteger, ZoomStat, ZoomFit, ZPrevious, ZoomSto/Rcl, SetFactors |
| **DRAW** | ClrDraw, Line, Horizontal, Vertical, Tangent, DrawF, Shade, DrawInv, Circle, Text |
| **TABLE** | Auto and Ask modes, scrolling, TBLSET |
| **Lists** | L₁–L₆ editor, `seq`, `cumSum`, `ΔList`, `augment`, `SortA`/`SortD`, `dim`, `Fill`, list math |
| **Statistics** | 1-Var and 2-Var Stats, LinReg (ax+b and a+bx), Med-Med, Quad/Cubic/QuartReg, LnReg, ExpReg, PwrReg (with `→Y₁`), stat plots (scatter, xyLine, histogram) |
| **Distributions** | normalpdf/cdf, invNorm, binompdf/cdf, poissonpdf/cdf, geometpdf/cdf |
| **Matrices** | [A]–[J] editor, `det`, `ᵀ`, inverse, `identity`, `rref`/`ref`, `randM`, `augment` |
| **Programming** | PRGM editor, `If/Then/Else`, `For`, `While`, `Repeat`, `Lbl/Goto`, `Input`, `Prompt`, `Disp`, `Output`, `Pause`, `getKey`, `DispGraph`, sub-programs. The interpreter runs step by step, so the UI never freezes. |
| **Apps** | Equation Solver, Clock, catalog with alpha jump |
| **LINK** | Copy your whole calculator memory to the clipboard and paste it into another copy |

<div align="center">
<img src="docs/screenshots/lcd-trace.png" width="260" alt="Trace">
<img src="docs/screenshots/lcd-zero.png" width="260" alt="CALC zero">
<img src="docs/screenshots/lcd-table.png" width="260" alt="Table">
<br>
<img src="docs/screenshots/lcd-yeq.png" width="260" alt="Y= editor">
<img src="docs/screenshots/lcd-stats.png" width="260" alt="1-Var Stats">
<img src="docs/screenshots/lcd-math.png" width="260" alt="MATH menu">
</div>

## Controls

| Input | Action |
| --- | --- |
| Click a key | Press it (arrows and DEL auto-repeat while held) |
| Drag the body | Move the calculator |
| Right-click | Always on top, size presets, copy Ans, paste, minimize, close |
| `Ctrl` + mouse wheel | Resize smoothly |
| Mouse wheel | ▲ / ▼ |

**Keyboard**

| Key | Calculator | Key | Calculator |
| --- | --- | --- | --- |
| `0`–`9` `. + - * / ^ ( ) ,` | same keys | `A`–`Z`, space, `" : ? =` | letters and symbols |
| `Enter` | ENTER | `Esc` | CLEAR |
| `Backspace` / `Delete` | DEL | `Insert` | INS |
| Arrow keys | ▲ ▼ ◀ ▶ | `Home` / `End` | start/end of line |
| `F1`–`F5` | Y= WINDOW ZOOM TRACE GRAPH | `Tab` | 2ND |
| `F6` | ALPHA | `F7` | MODE |
| `F8` | MATH | `F9` | ON |
| `~` | (−) negate | `Ctrl+C` / `Ctrl+V` | copy Ans / paste expression |

## Building

You need Windows 10 or 11, a recent stable [Rust](https://rustup.rs) toolchain (edition 2024), and the MSVC build tools (the *Desktop development with C++* workload).

```powershell
git clone https://github.com/slizsy/ti-84-plus.git
cd ti-84-plus
cargo build --release
.\target\release\gx84.exe
```

The build embeds Arial, Georgia and Segoe UI Symbol straight from `C:\Windows\Fonts`, so none of those fonts are shipped in the repo.

Memory is stored in `%APPDATA%\GX84\memory.json`. Set `GX84_STATE` to use a different file.

## Testing

`scripts/test.ps1` runs every expression in [`tests/cases.tsv`](tests/cases.tsv) through the engine and checks it against the expected TI output:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\test.ps1
```

The binary also has a headless mode that drives the calculator with key presses and saves a PNG. It's handy for checking UI changes:

```powershell
# full calculator render after typing 2+3 ENTER
gx84.exe --shot out.png --keys "2,add,3,enter"
# just the LCD, plus a text dump of the home screen and state
gx84.exe --shot lcd.png --lcd --txt state.txt --keys "y=,xt,sq,graph"
```

Key ids follow the faceplate: `y= window zoom trace graph 2nd mode del alpha xt stat math apps prgm vars clear inv sin cos tan pow sq comma lp rp div log ln sto on add sub mul dot neg enter up down left right` and the digits. `tok:X` sends a raw token (`_` stands for a space).

## Project layout

```
src/
  main.rs      Win32 host: layered window, input, timers, clipboard, context menu
  skin.rs      faceplate renderer, key geometry and hit testing, LCD compositing
  calc.rs      app shell: key table, line editor, screens, menus, forms, errors
  home.rs      home screen, command dispatcher, MODE screen
  menus.rs     every menu tree, menu actions, equation solver
  graph.rs     graphing, trace, CALC, ZOOM, DRAW, Y=, WINDOW/FORMAT, TABLE
  stat.rs      list editor, stats, regressions, stat plots, matrix editor
  prgm.rs      program editor and step-based interpreter
  parser.rs    tokenizer, recursive-descent parser, evaluator, built-in functions
  mathlib.rs   numerics: distributions, integration, root finding, regression, matrices
  value.rs     value types and TI number formatting
  lcd.rs       96×64 framebuffer, lcdfont.rs pixel fonts
  state.rs     persistent calculator memory
web/           the original HTML/JS version (run web/launch.bat)
tests/         expression test cases
```

## Web version

The [`web/`](web) folder holds the first version of the calculator, written in plain HTML, CSS and JavaScript on a canvas. It has the same feature set. `launch.bat` opens it as a small app window in Edge, Brave or Chrome, or you can just open `index.html`.

## Not implemented (yet)

Complex numbers, parametric/polar/sequence graphing modes, STAT TESTS, the Finance app, string variables, and `Menu(`.

## Disclaimer

This is an independent hobby project. It is not affiliated with, endorsed by, or sponsored by Texas Instruments. "TI-84 Plus" is a trademark of Texas Instruments and is used here only to describe the calculator this project is styled after. No TI ROM, OS code, or artwork is included.

## License

[MIT](LICENSE)
