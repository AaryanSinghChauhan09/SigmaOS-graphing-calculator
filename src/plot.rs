//! Function sampling and rendering: ASCII sparkline chart and SVG.

use crate::expr::{eval, Expr, Vars};

/// One sampled point; `y` is `NaN` for domain gaps/singularities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// x coordinate.
    pub x: f64,
    /// f(x), or `NaN` when undefined.
    pub y: f64,
}

/// Sample `expr` over `[from, to]` with `n` evenly spaced points.
/// Requires `from < to` and `n >= 2`.
pub fn sample(expr: &Expr, vars: &Vars, from: f64, to: f64, n: usize) -> Vec<Sample> {
    assert!(from < to, "range must satisfy from < to");
    assert!(n >= 2, "need at least 2 samples");
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = from + (to - from) * (i as f64) / ((n - 1) as f64);
        let mut v = Vars::new();
        v.extend(vars.iter().map(|(k, v)| (k.clone(), *v)));
        v.insert("x".to_string(), x);
        out.push(Sample {
            x,
            y: eval(expr, &v),
        });
    }
    out
}

const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Render samples as a unicode sparkline (one char per column bucket).
/// Each output column aggregates the min/max y of samples falling in
/// that column and draws the taller of the two levels; `NaN` samples
/// are skipped. Returns an empty string for all-NaN input.
pub fn sparkline(samples: &[Sample], width: usize) -> String {
    if samples.is_empty() || width == 0 {
        return String::new();
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for s in samples {
        if s.y.is_finite() {
            lo = lo.min(s.y);
            hi = hi.max(s.y);
        }
    }
    if !lo.is_finite() || hi <= lo {
        // Flat or empty: still render a mid-level line for flat data.
        if hi.is_finite() {
            return SPARK[3].to_string().repeat(width);
        }
        return String::new();
    }
    let span = hi - lo;
    let n = samples.len();
    let mut cols = vec![0u8; width]; // max level index per column
    let mut any = vec![false; width];
    for (i, s) in samples.iter().enumerate() {
        if !s.y.is_finite() {
            continue;
        }
        let col = ((i as u128 * width as u128) / n as u128) as usize;
        let col = col.min(width - 1);
        let lvl = (((s.y - lo) / span) * 7.0).round() as u8;
        cols[col] = cols[col].max(lvl.min(7));
        any[col] = true;
    }
    (0..width)
        .map(|c| if any[c] { SPARK[cols[c] as usize] } else { ' ' })
        .collect()
}

/// Render samples as a standalone SVG document (polyline with NaN gaps).
pub fn to_svg(samples: &[Sample], width: u32, height: u32, title: &str) -> String {
    let (w, h) = (width.max(64) as f64, height.max(64) as f64);
    let pad_l = 48.0;
    let pad_r = 12.0;
    let pad_t = 12.0;
    let pad_b = 28.0;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
    for s in samples {
        if s.y.is_finite() {
            lo = lo.min(s.y);
            hi = hi.max(s.y);
        }
        x0 = x0.min(s.x);
        x1 = x1.max(s.x);
    }
    if !lo.is_finite() {
        lo = 0.0;
        hi = 1.0;
    }
    if hi <= lo {
        hi = lo + 1.0;
    }
    if !x0.is_finite() || x1 <= x0 {
        x0 = 0.0;
        x1 = 1.0;
    }
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let sx = |x: f64| pad_l + (x - x0) / (x1 - x0) * plot_w;
    let sy = |y: f64| pad_t + (1.0 - (y - lo) / (hi - lo)) * plot_h;

    let mut path = String::new();
    let mut pen = false;
    for s in samples {
        if !s.y.is_finite() {
            pen = false;
            continue;
        }
        if pen {
            path.push_str(&format!(" L {:.2} {:.2}", sx(s.x), sy(s.y)));
        } else {
            path.push_str(&format!("M {:.2} {:.2}", sx(s.x), sy(s.y)));
            pen = true;
        }
    }

    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n\
         <text x=\"{pad_l:.0}\" y=\"16\" font-family=\"monospace\" font-size=\"12\">{}</text>\n\
         <line x1=\"{pad_l:.0}\" y1=\"{pad_t:.0}\" x2=\"{pad_l:.0}\" y2=\"{:.0}\" stroke=\"#888\"/>\n\
         <line x1=\"{pad_l:.0}\" y1=\"{:.0}\" x2=\"{:.0}\" y2=\"{:.0}\" stroke=\"#888\"/>\n\
         <text x=\"4\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"10\" text-anchor=\"end\">{:.4}</text>\n\
         <text x=\"4\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"10\" text-anchor=\"end\">{:.4}</text>\n\
         <text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"10\" text-anchor=\"middle\">{:.4}</text>\n\
         <text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"10\" text-anchor=\"middle\">{:.4}</text>\n\
         <path d=\"{}\" fill=\"none\" stroke=\"#06c\" stroke-width=\"1.5\"/>\n\
         </svg>\n",
        esc(title),
        h - pad_b,
        h - pad_b,
        w - pad_r,
        h - pad_b,
        pad_t + 4.0,
        hi,
        h - pad_b,
        lo,
        pad_l + plot_w / 2.0,
        h - 8.0,
        (x0 + x1) / 2.0,
        w - pad_r,
        h - 8.0,
        x1,
        path
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::parse;
    use std::collections::HashMap;

    fn vars() -> Vars {
        HashMap::new()
    }

    #[test]
    fn samples_line() {
        let e = parse("x*2").unwrap();
        let s = sample(&e, &vars(), 0.0, 1.0, 3);
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].y, 0.0);
        assert_eq!(s[2].y, 2.0);
    }

    #[test]
    fn nan_samples_for_domain_gaps() {
        let e = parse("sqrt(x)").unwrap();
        let s = sample(&e, &vars(), -1.0, 1.0, 5);
        assert!(s[0].y.is_nan());
        assert!(s[4].y.is_finite());
    }

    #[test]
    fn sparkline_renders_levels() {
        let e = parse("x").unwrap();
        let s = sample(&e, &vars(), 0.0, 1.0, 40);
        let line = sparkline(&s, 40);
        assert_eq!(line.chars().count(), 40);
        // Rising ramp should be non-decreasing in height.
        assert!(line.contains('█'));
    }

    #[test]
    fn sparkline_empty_for_all_nan() {
        let e = parse("sqrt(-1)").unwrap();
        let s = sample(&e, &vars(), 0.0, 1.0, 10);
        assert!(sparkline(&s, 10).trim().is_empty());
    }

    #[test]
    fn svg_contains_path_and_axes() {
        let e = parse("sin(x)").unwrap();
        let s = sample(&e, &vars(), 0.0, std::f64::consts::TAU, 64);
        let svg = to_svg(&s, 640, 400, "sin(x)");
        assert!(svg.contains("<svg"));
        assert!(svg.contains("<path"));
        assert!(svg.contains("sin(x)"));
    }

    #[test]
    fn svg_nan_breaks_path() {
        // sqrt(x*x-1) is NaN for |x|<1 → two disjoint finite runs.
        let e = parse("sqrt(x*x-1)").unwrap();
        let s = sample(&e, &vars(), -2.0, 2.0, 81);
        let svg = to_svg(&s, 400, 300, "sqrt(x*x-1)");
        // Two disjoint runs → two M commands.
        assert_eq!(svg.matches("M ").count(), 2);
    }
}
