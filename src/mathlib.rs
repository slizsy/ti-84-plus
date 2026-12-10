//! Numeric library: checked arithmetic over numbers/lists/matrices, special functions, solvers.
use crate::value::*;
use std::f64::consts::PI;

pub type Matrix = Vec<Vec<f64>>;

pub fn chk(x: f64) -> R<f64> {
    if x.is_nan() { return e("DOMAIN"); }
    if !x.is_finite() || x.abs() >= 1e100 { return e("OVERFLOW"); }
    if x.abs() < 1e-99 { return Ok(0.0); }
    Ok(x)
}

/// elementwise binary op (lists broadcast; matrices rejected)
pub fn bin(a: &Val, b: &Val, f: &dyn Fn(f64, f64) -> R<f64>) -> R<Val> {
    match (a, b) {
        (Val::Num(x), Val::Num(y)) => Ok(Val::Num(chk(f(*x, *y)?)?)),
        (Val::List(l), Val::Num(y)) => Ok(Val::List(l.iter().map(|x| chk(f(*x, *y)?)).collect::<R<_>>()?)),
        (Val::Num(x), Val::List(l)) => Ok(Val::List(l.iter().map(|y| chk(f(*x, *y)?)).collect::<R<_>>()?)),
        (Val::List(l), Val::List(m)) => {
            if l.len() != m.len() { return e("DIM MISMATCH"); }
            Ok(Val::List(l.iter().zip(m).map(|(x, y)| chk(f(*x, *y)?)).collect::<R<_>>()?))
        }
        _ => e("DATA TYPE"),
    }
}
pub fn un(a: &Val, f: &dyn Fn(f64) -> R<f64>) -> R<Val> {
    match a {
        Val::Num(x) => Ok(Val::Num(chk(f(*x)?)?)),
        Val::List(l) => Ok(Val::List(l.iter().map(|x| chk(f(*x)?)).collect::<R<_>>()?)),
        _ => e("DATA TYPE"),
    }
}
pub fn mat_map(m: &Matrix, f: &dyn Fn(f64) -> R<f64>) -> R<Matrix> {
    m.iter().map(|r| r.iter().map(|v| chk(f(*v)?)).collect()).collect()
}

pub fn clean(r: f64) -> f64 { if r.abs() < 1e-13 { 0.0 } else { r } }
pub fn to_rad(x: f64, deg: bool) -> f64 { if deg { x * PI / 180.0 } else { x } }
pub fn from_rad(x: f64, deg: bool) -> f64 { if deg { x * 180.0 / PI } else { x } }

pub fn add(a: &Val, b: &Val) -> R<Val> {
    match (a, b) {
        (Val::Str(x), Val::Str(y)) => Ok(Val::Str(format!("{x}{y}"))),
        (Val::Mat(x), Val::Mat(y)) => {
            if x.len() != y.len() || x[0].len() != y[0].len() { return e("DIM MISMATCH"); }
            Ok(Val::Mat(x.iter().zip(y).map(|(r, s)| r.iter().zip(s).map(|(p, q)| chk(p + q)).collect()).collect::<R<_>>()?))
        }
        _ => bin(a, b, &|x, y| Ok(x + y)),
    }
}
pub fn sub(a: &Val, b: &Val) -> R<Val> {
    match (a, b) {
        (Val::Mat(x), Val::Mat(y)) => {
            if x.len() != y.len() || x[0].len() != y[0].len() { return e("DIM MISMATCH"); }
            Ok(Val::Mat(x.iter().zip(y).map(|(r, s)| r.iter().zip(s).map(|(p, q)| chk(p - q)).collect()).collect::<R<_>>()?))
        }
        _ => bin(a, b, &|x, y| Ok(x - y)),
    }
}
pub fn mul(a: &Val, b: &Val) -> R<Val> {
    match (a, b) {
        (Val::Mat(x), Val::Mat(y)) => Ok(Val::Mat(matmul(x, y)?)),
        (Val::Mat(x), Val::Num(k)) | (Val::Num(k), Val::Mat(x)) => Ok(Val::Mat(mat_map(x, &|v| Ok(v * k))?)),
        _ => bin(a, b, &|x, y| Ok(x * y)),
    }
}
pub fn div(a: &Val, b: &Val) -> R<Val> {
    match (a, b) {
        (Val::Mat(x), Val::Num(k)) => { if *k == 0.0 { return e("DIVIDE BY 0"); } Ok(Val::Mat(mat_map(x, &|v| Ok(v / k))?)) }
        _ => bin(a, b, &|x, y| if y == 0.0 { e("DIVIDE BY 0") } else { Ok(x / y) }),
    }
}
pub fn pow_num(x: f64, y: f64) -> R<f64> {
    if x == 0.0 {
        if y == 0.0 { return e("DOMAIN"); }
        if y < 0.0 { return e("DIVIDE BY 0"); }
        return Ok(0.0);
    }
    if x < 0.0 && y.fract() != 0.0 {
        let inv = 1.0 / y;
        let ri = inv.round();
        if (inv - ri).abs() < 1e-10 && (ri.abs() as i64) % 2 == 1 { return Ok(-(-x).powf(y)); }
        let mut q = 3.0;
        while q < 100.0 {
            let p = y * q;
            if (p - p.round()).abs() < 1e-9 {
                return Ok(if (p.round() as i64) % 2 != 0 { -1.0 } else { 1.0 } * (-x).powf(y));
            }
            q += 2.0;
        }
        return e("NONREAL ANS");
    }
    Ok(x.powf(y))
}
pub fn pow(a: &Val, b: &Val) -> R<Val> {
    if let Val::Mat(m) = a {
        let n = b.num()?;
        if n.fract() != 0.0 || n < 0.0 { return e("DOMAIN"); }
        if m.len() != m[0].len() { return e("INVALID DIM"); }
        let mut r = identity(m.len())?;
        for _ in 0..n as usize { r = matmul(&r, m)?; }
        return Ok(Val::Mat(r));
    }
    bin(a, b, &pow_num)
}
pub fn neg(a: &Val) -> R<Val> {
    match a { Val::Mat(m) => Ok(Val::Mat(mat_map(m, &|v| Ok(-v))?)), _ => un(a, &|x| Ok(-x)) }
}
pub fn inv(a: &Val) -> R<Val> {
    match a { Val::Mat(m) => Ok(Val::Mat(matinv(m)?)), _ => un(a, &|x| if x == 0.0 { e("DIVIDE BY 0") } else { Ok(1.0 / x) }) }
}

pub fn fact(x: f64) -> R<f64> {
    if x < 0.0 || x.fract() != 0.0 { return e("DOMAIN"); }
    if x > 69.0 { return e("OVERFLOW"); }
    Ok((2..=x as u64).fold(1.0, |a, i| a * i as f64))
}
pub fn npr(n: f64, r: f64) -> R<f64> {
    if n.fract() != 0.0 || r.fract() != 0.0 || n < 0.0 || r < 0.0 { return e("DOMAIN"); }
    if r > n { return Ok(0.0); }
    Ok((0..r as u64).fold(1.0, |p, i| p * (n - i as f64)))
}
pub fn ncr(n: f64, r: f64) -> R<f64> {
    if n.fract() != 0.0 || r.fract() != 0.0 || n < 0.0 || r < 0.0 { return e("DOMAIN"); }
    if r > n { return Ok(0.0); }
    let r = r.min(n - r);
    let mut p = 1.0;
    for i in 1..=r as u64 { p = p * (n - r + i as f64) / i as f64; }
    Ok(p.round())
}
pub fn gcd(a: f64, b: f64) -> R<f64> {
    if a.fract() != 0.0 || b.fract() != 0.0 { return e("DOMAIN"); }
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0.0 { let t = a % b; a = b; b = t; }
    Ok(a)
}
pub fn lcm(a: f64, b: f64) -> R<f64> { let g = gcd(a, b)?; Ok(if g == 0.0 { 0.0 } else { (a * b).abs() / g }) }
pub fn round_d(x: f64, d: f64) -> R<f64> {
    if !(0.0..=9.0).contains(&d) || d.fract() != 0.0 { return e("DOMAIN"); }
    let k = 10f64.powi(d as i32);
    Ok(round_sig(x.signum() * (x.abs() * k).round() / k, 14))
}

pub fn sin(x: f64, deg: bool) -> R<f64> { Ok(clean(to_rad(x, deg).sin())) }
pub fn cos(x: f64, deg: bool) -> R<f64> { Ok(clean(to_rad(x, deg).cos())) }
pub fn tan(x: f64, deg: bool) -> R<f64> {
    let r = to_rad(x, deg);
    if clean(r.cos()) == 0.0 { return e("DOMAIN"); }
    Ok(clean(r.sin() / r.cos()))
}
pub fn ln(x: f64) -> R<f64> { if x < 0.0 { e("NONREAL ANS") } else if x == 0.0 { e("DOMAIN") } else { Ok(x.ln()) } }
pub fn log10(x: f64) -> R<f64> { if x < 0.0 { e("NONREAL ANS") } else if x == 0.0 { e("DOMAIN") } else { Ok(x.log10()) } }
pub fn sqrt(x: f64) -> R<f64> { if x < 0.0 { e("NONREAL ANS") } else { Ok(x.sqrt()) } }

/* ---------- lists ---------- */
pub fn sum(l: &[f64]) -> f64 { l.iter().sum() }
pub fn mean(l: &[f64]) -> R<f64> { if l.is_empty() { e("INVALID DIM") } else { Ok(sum(l) / l.len() as f64) } }
pub fn sorted(l: &[f64]) -> Vec<f64> { let mut s = l.to_vec(); s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)); s }
fn med_sorted(s: &[f64]) -> f64 { let n = s.len(); if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 } }
pub fn median(l: &[f64]) -> R<f64> { if l.is_empty() { return e("INVALID DIM"); } Ok(med_sorted(&sorted(l))) }
pub fn variance(l: &[f64]) -> R<f64> {
    if l.len() < 2 { return e("INVALID DIM"); }
    let m = mean(l)?;
    Ok(l.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (l.len() - 1) as f64)
}
pub fn quartiles(l: &[f64]) -> (f64, f64, f64) {
    let s = sorted(l);
    let n = s.len();
    let lo = &s[..n / 2];
    let hi = &s[(n + 1) / 2..];
    (if lo.is_empty() { s[0] } else { med_sorted(lo) }, med_sorted(&s), if hi.is_empty() { s[n - 1] } else { med_sorted(hi) })
}

/* ---------- matrices ---------- */
pub fn identity(n: usize) -> R<Matrix> {
    if n < 1 || n > 99 { return e("INVALID DIM"); }
    Ok((0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect())
}
pub fn matmul(a: &Matrix, b: &Matrix) -> R<Matrix> {
    if a[0].len() != b.len() { return e("DIM MISMATCH"); }
    a.iter().map(|row| (0..b[0].len()).map(|j| chk(row.iter().enumerate().map(|(k, v)| v * b[k][j]).sum())).collect()).collect()
}
pub fn transpose(a: &Matrix) -> Matrix { (0..a[0].len()).map(|j| a.iter().map(|r| r[j]).collect()).collect() }
pub fn det(a: &Matrix) -> R<f64> {
    let n = a.len();
    if n != a[0].len() { return e("INVALID DIM"); }
    let mut m = a.clone();
    let mut d = 1.0;
    for c in 0..n {
        let mut p = c;
        for r in c + 1..n { if m[r][c].abs() > m[p][c].abs() { p = r; } }
        if m[p][c].abs() < 1e-14 { return Ok(0.0); }
        if p != c { m.swap(p, c); d = -d; }
        d *= m[c][c];
        for r in c + 1..n {
            let f = m[r][c] / m[c][c];
            for k in c..n { m[r][k] -= f * m[c][k]; }
        }
    }
    Ok(round_sig(d, 13))
}
pub fn rref(a: &Matrix, reduced: bool) -> Matrix {
    let mut m = a.clone();
    let (rows, cols) = (m.len(), m[0].len());
    let mut lead = 0;
    let mut r = 0;
    while r < rows && lead < cols {
        let mut p = r;
        for i in r..rows { if m[i][lead].abs() > m[p][lead].abs() { p = i; } }
        if m[p][lead].abs() < 1e-13 { lead += 1; continue; }
        m.swap(p, r);
        let lv = m[r][lead];
        for k in 0..cols { m[r][k] /= lv; }
        let start = if reduced { 0 } else { r + 1 };
        for i in start..rows {
            if i == r { continue; }
            let f = m[i][lead];
            for k in 0..cols { m[i][k] -= f * m[r][k]; }
        }
        r += 1;
        lead += 1;
    }
    m.into_iter().map(|row| row.into_iter().map(|v| if v.abs() < 1e-12 { 0.0 } else { round_sig(v, 13) }).collect()).collect()
}
pub fn matinv(a: &Matrix) -> R<Matrix> {
    let n = a.len();
    if n != a[0].len() { return e("INVALID DIM"); }
    if det(a)?.abs() < 1e-14 { return e("SINGULAR MAT"); }
    let aug: Matrix = a.iter().enumerate().map(|(i, r)| { let mut r = r.clone(); r.extend((0..n).map(|j| if i == j { 1.0 } else { 0.0 })); r }).collect();
    Ok(rref(&aug, true).into_iter().map(|r| r[n..].to_vec()).collect())
}

/* ---------- random (xorshift) ---------- */
use std::cell::Cell;
thread_local!(static SEED: Cell<u64> = Cell::new(0x9E3779B97F4A7C15 ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)));
pub fn rand() -> f64 {
    SEED.with(|s| {
        let mut x = s.get();
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        s.set(x);
        (x >> 11) as f64 / (1u64 << 53) as f64
    })
}
pub fn rand_int(lo: f64, hi: f64) -> f64 { let (lo, hi) = if lo > hi { (hi, lo) } else { (lo, hi) }; lo + (rand() * (hi - lo + 1.0)).floor() }
pub fn rand_norm(mu: f64, sd: f64) -> f64 {
    let mut u = 0.0; while u == 0.0 { u = rand(); }
    mu + sd * (-2.0 * u.ln()).sqrt() * (2.0 * PI * rand()).cos()
}
pub fn rand_bin(n: f64, p: f64) -> f64 { (0..n as u64).filter(|_| rand() < p).count() as f64 }

/* ---------- distributions ---------- */
fn erf_series(x: f64) -> f64 {
    let x2 = x * x;
    let (mut term, mut s) = (x, x);
    for n in 1..200 {
        term *= 2.0 * x2 / (2 * n + 1) as f64;
        s += term;
        if term < s * 1e-17 { break; }
    }
    2.0 / PI.sqrt() * (-x2).exp() * s
}
pub fn erfc(x: f64) -> f64 {
    if x < 0.0 { return 2.0 - erfc(-x); }
    if x < 3.0 { return 1.0 - erf_series(x); }
    let mut f = x;
    for k in (1..=80).rev() { f = x + (k as f64 / 2.0) / f; }
    (-x * x).exp() / PI.sqrt() / f
}
pub fn phi(z: f64) -> f64 { 0.5 * erfc(-z / std::f64::consts::SQRT_2) }
pub fn normalpdf(x: f64, mu: f64, sd: f64) -> R<f64> {
    if sd <= 0.0 { return e("DOMAIN"); }
    Ok((-(x - mu).powi(2) / (2.0 * sd * sd)).exp() / (sd * (2.0 * PI).sqrt()))
}
pub fn normalcdf(lo: f64, hi: f64, mu: f64, sd: f64) -> R<f64> {
    if sd <= 0.0 { return e("DOMAIN"); }
    let (a, b) = ((lo - mu) / sd, (hi - mu) / sd);
    let s2 = std::f64::consts::SQRT_2;
    if a > 0.0 { return Ok(0.5 * (erfc(a / s2) - erfc(b / s2))); }
    Ok(phi(b) - phi(a))
}
pub fn inv_norm(p: f64, mu: f64, sd: f64) -> R<f64> {
    if p <= 0.0 || p >= 1.0 || sd <= 0.0 { return e("DOMAIN"); }
    let a = [-3.969683028665376e+01, 2.209460984245205e+02, -2.759285104469687e+02, 1.383577518672690e+02, -3.066479806614716e+01, 2.506628277459239e+00];
    let b = [-5.447609879822406e+01, 1.615858368580409e+02, -1.556989798598866e+02, 6.680131188771972e+01, -1.328068155288572e+01];
    let c = [-7.784894002430293e-03, -3.223964580411365e-01, -2.400758277161838e+00, -2.549732539343734e+00, 4.374664141464968e+00, 2.938163982698783e+00];
    let d = [7.784695709041462e-03, 3.224671290700398e-01, 2.445134137142996e+00, 3.754408661907416e+00];
    let pl = 0.02425;
    let mut x = if p < pl {
        let q = (-2.0 * p.ln()).sqrt();
        (((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1.0)
    } else if p <= 1.0 - pl {
        let q = p - 0.5; let r = q * q;
        (((((a[0] * r + a[1]) * r + a[2]) * r + a[3]) * r + a[4]) * r + a[5]) * q / (((((b[0] * r + b[1]) * r + b[2]) * r + b[3]) * r + b[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1.0)
    };
    for _ in 0..2 {
        let err = phi(x) - p;
        let u = err * (2.0 * PI).sqrt() * (x * x / 2.0).exp();
        x -= u / (1.0 + x * u / 2.0);
    }
    Ok(mu + sd * x)
}
pub fn ln_fact(n: f64) -> f64 { (2..=n as u64).map(|i| (i as f64).ln()).sum() }
pub fn binompdf_one(n: f64, p: f64, k: f64) -> R<f64> {
    if k < 0.0 || k > n || k.fract() != 0.0 { return Ok(0.0); }
    Ok(ncr(n, k)? * p.powf(k) * (1.0 - p).powf(n - k))
}

/* ---------- calculus / solvers: f returns NaN on error ---------- */
pub fn nderiv(f: &mut dyn FnMut(f64) -> f64, x: f64, h: f64) -> f64 { (f(x + h) - f(x - h)) / (2.0 * h) }

pub fn integrate(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64) -> R<f64> {
    if a == b { return Ok(0.0); }
    const XGK: [f64; 8] = [0.991455371120813, 0.949107912342759, 0.864864423359769, 0.741531185599394, 0.586087235467691, 0.405845151377397, 0.207784955007898, 0.0];
    const WGK: [f64; 8] = [0.022935322010529, 0.063092092629979, 0.104790010322250, 0.140653259715525, 0.169004726639267, 0.190350578064785, 0.204432940075298, 0.209482141084728];
    const WG: [f64; 4] = [0.129484966168870, 0.279705391489277, 0.381830050505119, 0.417959183673469];
    let mut seg = |lo: f64, hi: f64| {
        let c = (lo + hi) / 2.0; let h = (hi - lo) / 2.0;
        let fc = f(c);
        let mut k = fc * WGK[7]; let mut g = fc * WG[3];
        for i in 0..7 {
            let dx = h * XGK[i]; let s = f(c - dx) + f(c + dx);
            k += WGK[i] * s;
            if i % 2 == 1 { g += WG[(i - 1) / 2] * s; }
        }
        (k * h, ((k - g) * h).abs())
    };
    let mut total = 0.0;
    let mut budget = 400;
    let mut stack = vec![(a, b, 0)];
    while let Some((lo, hi, depth)) = stack.pop() {
        let (v, er) = seg(lo, hi);
        if !v.is_finite() { return e("DOMAIN"); }
        budget -= 1;
        if er <= 1e-11 * v.abs().max(1.0) || depth > 30 || budget < 0 { total += v; }
        else { let m = (lo + hi) / 2.0; stack.push((lo, m, depth + 1)); stack.push((m, hi, depth + 1)); }
    }
    Ok(total)
}

pub fn fmin(f: &mut dyn FnMut(f64) -> f64, lo: f64, hi: f64, sign: f64) -> f64 {
    let (lo, hi) = if lo > hi { (hi, lo) } else { (lo, hi) };
    let mut g = |x: f64| { let v = sign * f(x); if v.is_nan() { f64::INFINITY } else { v } };
    let n = 60;
    let (mut bi, mut bv) = (0, f64::INFINITY);
    for i in 0..=n { let v = g(lo + (hi - lo) * i as f64 / n as f64); if v < bv { bv = v; bi = i; } }
    let mut a = lo + (hi - lo) * (bi.max(1) - 1) as f64 / n as f64;
    let mut b = lo + (hi - lo) * (bi + 1).min(n) as f64 / n as f64;
    let r = (5f64.sqrt() - 1.0) / 2.0;
    let mut c = b - r * (b - a); let mut d = a + r * (b - a);
    let (mut fc, mut fd) = (g(c), g(d));
    let mut i = 0;
    while i < 200 && (b - a).abs() > 1e-12 * a.abs().max(1.0) {
        if fc < fd { b = d; d = c; fd = fc; c = b - r * (b - a); fc = g(c); }
        else { a = c; c = d; fc = fd; d = a + r * (b - a); fd = g(d); }
        i += 1;
    }
    let x = (a + b) / 2.0;
    if x.abs() < 1e-11 { 0.0 } else { x }
}

pub fn brent(f: &mut dyn FnMut(f64) -> f64, mut a: f64, mut b: f64) -> R<f64> {
    let (mut fa, mut fb) = (f(a), f(b));
    if fa == 0.0 { return Ok(a); }
    if fb == 0.0 { return Ok(b); }
    if fa * fb > 0.0 || fa.is_nan() || fb.is_nan() { return e("NO SIGN CHNG"); }
    let (mut c, mut fc) = (a, fa);
    let mut d = b - a; let mut ee = d;
    for _ in 0..200 {
        if fb * fc > 0.0 { c = a; fc = fa; d = b - a; ee = d; }
        if fc.abs() < fb.abs() { a = b; b = c; c = a; fa = fb; fb = fc; fc = fa; }
        let tol = 2e-16 * b.abs() + 1e-15;
        let m = (c - b) / 2.0;
        if m.abs() <= tol || fb == 0.0 { return Ok(b); }
        if ee.abs() >= tol && fa.abs() > fb.abs() {
            let s = fb / fa;
            let (mut p, mut q);
            if a == c { p = 2.0 * m * s; q = 1.0 - s; }
            else { let qq = fa / fc; let r = fb / fc; p = s * (2.0 * m * qq * (qq - r) - (b - a) * (r - 1.0)); q = (qq - 1.0) * (r - 1.0) * (s - 1.0); }
            if p > 0.0 { q = -q; } else { p = -p; }
            if 2.0 * p < (3.0 * m * q - (tol * q).abs()).min((ee * q).abs()) { ee = d; d = p / q; } else { d = m; ee = m; }
        } else { d = m; ee = m; }
        a = b; fa = fb;
        b += if d.abs() > tol { d } else if m > 0.0 { tol } else { -tol };
        fb = f(b);
        if !fb.is_finite() { return e("NO SIGN CHNG"); }
    }
    Ok(b)
}

pub fn solve(f: &mut dyn FnMut(f64) -> f64, guess: f64, lo: f64, hi: f64) -> R<f64> {
    if f(guess) == 0.0 { return Ok(guess); }
    let (mut x0, mut x1) = (guess, if guess == 0.0 { 1e-4 } else { guess * (1.0 + 1e-4) });
    let (mut f0, mut f1) = (f(x0), f(x1));
    for _ in 0..60 {
        if !f0.is_finite() || !f1.is_finite() { break; }
        if f0 * f1 < 0.0 { return brent(f, x0.min(x1), x0.max(x1)); }
        if f1 == f0 { break; }
        let x2 = x1 - f1 * (x1 - x0) / (f1 - f0);
        if !x2.is_finite() || x2 < lo || x2 > hi { break; }
        x0 = x1; f0 = f1; x1 = x2; f1 = f(x1);
        if f1 == 0.0 || (x1 - x0).abs() < 1e-14 * x1.abs().max(1.0) {
            if f1.abs() < 1e-9 { return Ok(x1); }
        }
    }
    let fg = f(guess);
    let mut step = (guess.abs() * 1e-3).max(1e-3);
    while step < 1e12 {
        for s in [1.0, -1.0] {
            let x = guess + s * step;
            if x < lo || x > hi { continue; }
            let fx = f(x);
            if fx.is_finite() && fg.is_finite() && fx * fg <= 0.0 { return brent(f, guess.min(x), guess.max(x)); }
        }
        step *= 1.6;
    }
    e("NO SIGN CHNG")
}

/* ---------- regression helpers ---------- */
pub fn polyfit(xs: &[f64], ys: &[f64], deg: usize) -> R<Vec<f64>> {
    let n = deg + 1;
    if xs.len() < n { return e("DIM MISMATCH"); }
    let mut a = vec![vec![0.0; n + 1]; n];
    for i in 0..xs.len() {
        let p: Vec<f64> = (0..2 * n).map(|k| xs[i].powi(k as i32)).collect();
        for r in 0..n {
            for c in 0..n { a[r][c] += p[r + c]; }
            a[r][n] += ys[i] * p[r];
        }
    }
    let mut sol: Vec<f64> = rref(&a, true).iter().map(|r| r[n]).collect();
    sol.reverse();
    Ok(sol)
}
pub fn corr(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let (mx, my) = (sum(xs) / n, sum(ys) / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..xs.len() { sxy += (xs[i] - mx) * (ys[i] - my); sxx += (xs[i] - mx).powi(2); syy += (ys[i] - my).powi(2); }
    sxy / (sxx * syy).sqrt()
}
pub fn r2(xs: &[f64], ys: &[f64], f: &dyn Fn(f64) -> f64) -> f64 {
    let my = sum(ys) / ys.len() as f64;
    let (mut ssr, mut sst) = (0.0, 0.0);
    for i in 0..xs.len() { ssr += (ys[i] - f(xs[i])).powi(2); sst += (ys[i] - my).powi(2); }
    1.0 - ssr / sst
}
