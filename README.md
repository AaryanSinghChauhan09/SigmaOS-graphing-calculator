# SigmaOS-graphing-calculator

Expression evaluator and function plotter for SigmaOS — a
Qalculate-style graphing calculator with a real parser, ~25 math
functions, unicode sparkline output, and SVG export.

- **Category:** Utilities
- **Engine:** graphing_calculator
- **Language:** Rust
- **License:** GPL-3.0-or-later
- **Provides:** `sigmaos-graphing-calculator`

## Features

- Recursive-descent expression parser: `+ - * / ^` (right-assoc),
  unary minus, parentheses, decimals/exponents
- Variables (`x` is the plot variable; `--set NAME=VALUE` binds more)
- Constants `pi`, `e`, `tau` (plus `PI`/`E`/`TAU`/`π`/`τ` aliases)
- Functions: `sin cos tan asin acos atan atan2 sinh cosh tanh sqrt
  cbrt abs exp ln log log10 log2 floor ceil round trunc min max pow
  hypot`
- Domain errors evaluate to `NaN`/`inf` and render as **gaps** in plots
- `eval` subcommand: single-shot or `--json` result
- `plot` subcommand: uniform sampling over `[--from, --to]`,
  unicode sparkline to stdout, optional `--svg FILE` 2D plot with
  axes and NaN-break path segments, `--json` sample dump

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Usage

```sh
sigmaos_graphing_calculator eval "sin(pi/4)*sqrt(2)"        # → 1
sigmaos_graphing_calculator eval "x^2+1" --set x=3           # → 10
sigmaos_graphing_calculator eval "2^3^2" --json              # right-assoc → 512

sigmaos_graphing_calculator plot "sin(x)" --from -6.28 --to 6.28 --samples 200
sigmaos_graphing_calculator plot "sqrt(x*x-1)" --from -2 --to 2 --svg out.svg
```

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
