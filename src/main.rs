#![forbid(unsafe_code)]

//! sigmaos-graphing-calculator — CLI front-end.
//!
//!   eval  "expr" [--set x=2 ...] [--json]
//!   plot  "expr" --from A --to B [--samples N] [--width N]
//!         [--svg FILE] [--set x=2 ...] [--json]
//!
//! Expressions use `x` as the plot variable; `--set` binds additional
//! variables. Domain errors (sqrt of negatives, etc.) render as gaps.

use sigmaos_graphing_calculator_lib::expr::{parse, Vars};
use sigmaos_graphing_calculator_lib::plot::{sample, sparkline, to_svg};
use std::env;
use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "\
sigmaos-graphing-calculator — expression evaluation and plotting

USAGE:
    sigmaos-graphing-calculator eval \"EXPR\" [--set NAME=VALUE ...] [--json]
    sigmaos-graphing-calculator plot \"EXPR\" --from A --to B
        [--samples N] [--width N] [--svg FILE] [--set NAME=VALUE ...] [--json]

EXAMPLES:
    eval \"sin(pi/4)*sqrt(2)\"
    plot \"sin(x)\" --from -6.28 --to 6.28 --samples 200 --svg out.svg
    plot \"x^2 - 4\" --from -3 --to 3 --width 80";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("eval") => run_eval(&args[1..]),
        Some("plot") => run_plot(&args[1..]),
        Some("-h") | Some("--help") | Some("help") | None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown subcommand: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

struct Cli {
    expr_src: String,
    from: Option<f64>,
    to: Option<f64>,
    samples: usize,
    width: usize,
    svg: Option<String>,
    vars: Vars,
    json: bool,
}

fn parse_args(args: &[String]) -> Result<Cli, String> {
    let mut expr_src: Option<String> = None;
    let mut from = None;
    let mut to = None;
    let mut samples = 200usize;
    let mut width = 72usize;
    let mut svg = None;
    let mut json = false;
    let mut sets: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let take = |i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("missing value after {a}"))
        };
        match a {
            "--from" => {
                let v = take(&mut i)?;
                from = Some(v.parse().map_err(|_| format!("bad --from: {v}"))?);
            }
            "--to" => {
                let v = take(&mut i)?;
                to = Some(v.parse().map_err(|_| format!("bad --to: {v}"))?);
            }
            "--samples" => {
                let v = take(&mut i)?;
                samples = v.parse().map_err(|_| format!("bad --samples: {v}"))?;
            }
            "--width" => {
                let v = take(&mut i)?;
                width = v.parse().map_err(|_| format!("bad --width: {v}"))?;
            }
            "--svg" => svg = Some(take(&mut i)?),
            "--set" => sets.push(take(&mut i)?),
            "--json" => json = true,
            "--" => {}
            _ if a.starts_with("--") => return Err(format!("unknown flag: {a}")),
            _ => {
                if expr_src.is_some() {
                    return Err(format!("unexpected extra argument: {a}"));
                }
                expr_src = Some(a.to_string());
            }
        }
        i += 1;
    }
    let expr_src = expr_src.ok_or_else(|| "missing EXPR argument".to_string())?;
    // --set values look like NAME=VALUE
    let mut vars = Vars::new();
    for v in sets {
        let (k, val) = v
            .split_once('=')
            .ok_or_else(|| format!("bad --set (want NAME=VALUE): {v}"))?;
        let f: f64 = val.parse().map_err(|_| format!("bad --set value: {val}"))?;
        vars.insert(k.to_string(), f);
    }
    Ok(Cli {
        expr_src,
        from,
        to,
        samples,
        width,
        svg,
        vars,
        json,
    })
}

fn run_eval(args: &[String]) -> ExitCode {
    let cli = match parse_args(args) {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };
    let expr = match parse(&cli.expr_src) {
        Ok(e) => e,
        Err(e) => return fail(&format!("parse error: {e}")),
    };
    // eval with x=0 unless bound via --set
    let mut vars = cli.vars.clone();
    vars.entry("x".to_string()).or_insert(0.0);
    let y = sigmaos_graphing_calculator_lib::expr::eval(&expr, &vars);
    if cli.json {
        println!("{{\"expr\":{},\"y\":{}}}", json_str(&cli.expr_src), y);
    } else if y.is_nan() {
        println!("nan");
    } else {
        println!("{y}");
    }
    ExitCode::SUCCESS
}

fn run_plot(args: &[String]) -> ExitCode {
    let cli = match parse_args(args) {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };
    let (Some(from), Some(to)) = (cli.from, cli.to) else {
        return fail("plot requires --from and --to");
    };
    if from >= to || from.is_nan() || to.is_nan() {
        return fail("--from must be < --to");
    }
    if cli.samples < 2 {
        return fail("--samples must be >= 2");
    }
    let expr = match parse(&cli.expr_src) {
        Ok(e) => e,
        Err(e) => return fail(&format!("parse error: {e}")),
    };
    let pts = sample(&expr, &cli.vars, from, to, cli.samples);

    if let Some(path) = &cli.svg {
        let svg = to_svg(&pts, 800, 480, &cli.expr_src);
        if let Err(e) = std::fs::write(path, svg) {
            return fail(&format!("write {path}: {e}"));
        }
        eprintln!("wrote {path} ({} samples)", pts.len());
    }

    if cli.json {
        // Compact JSON: samples array.
        let mut s = String::from("{\"expr\":");
        s.push_str(&json_str(&cli.expr_src));
        s.push_str(",\"from\":");
        s.push_str(&from.to_string());
        s.push_str(",\"to\":");
        s.push_str(&to.to_string());
        s.push_str(",\"samples\":[");
        for (i, p) in pts.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let y = if p.y.is_finite() {
                p.y.to_string()
            } else {
                "null".to_string()
            };
            s.push_str(&format!("[{},{y}]", p.x));
        }
        s.push_str("]}");
        println!("{s}");
    } else {
        // Stats line then sparkline.
        let finite: Vec<f64> = pts.iter().map(|p| p.y).filter(|y| y.is_finite()).collect();
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for y in &finite {
            lo = lo.min(*y);
            hi = hi.max(*y);
        }
        eprintln!(
            "f(x) on [{from}, {to}]: {} samples, {} finite, y ∈ [{:.6}, {:.6}]",
            pts.len(),
            finite.len(),
            if lo.is_finite() { lo } else { f64::NAN },
            if hi.is_finite() { hi } else { f64::NAN }
        );
        println!("{}", sparkline(&pts, cli.width));
        if cli.svg.is_none() {
            eprintln!("(use --svg FILE for a full 2D plot)");
        }
    }
    let _ = std::io::stdout().flush();
    ExitCode::SUCCESS
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("error: {msg}");
    ExitCode::from(2)
}
