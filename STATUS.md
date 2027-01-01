# SigmaOS-graphing-calculator — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-graphing-calculator` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Graphing calculator — expression parser/evaluator (~25 fns) + sparkline/SVG plotting (Qalculate-inspired)
- **Working State**: Working — CLI verified end-to-end
- **Declared Maturity**: Beta
- **Test Evidence**: 12 tests green (arithmetic precedence/right-assoc `^`, vars+constants, 25-fn coverage, domain→NaN/inf, parse errors, missing-var NaN, sampling, sparkline levels/empty, SVG path+axes+NaN-break); e2e: `eval` (incl. `--set`, `--json`), `plot` sparkline + `--svg` file verified live
- **Next Milestone**: implicit multiplication (`2x`, `2(x+1)`), user-defined functions/variables, piecewise `if(cond,a,b)`, units/constants DB, interactive REPL, PNG raster backend
- **CI Workflows**: scaffold workflows present; candidate for `cargo test` matrix
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 2. What's implemented

`expr` (lexer + recursive-descent parser + evaluator: precedence-correct `^`/unary, ~25 functions, arity checking, NaN domain semantics) · `plot` (uniform `sample`, unicode `sparkline` with per-column min/max levels, `to_svg` with axes/labels/NaN-break path segments) · CLI `eval`/`plot` with `--set`, `--from/--to/--samples/--width/--svg/--json`.

## 3. Architecture

Two modules (`expr`, `plot`) behind one lib; `Expr` AST kept `Clone`/`PartialEq` for testability. Pure safe Rust, no deps beyond thiserror/log (scaffold leftovers unused at runtime).

## 4. Honest limits & scope split

No implicit multiplication, no user-defined functions, no unit handling, no GUI — this is the engine + CLI. Domain singularities render as gaps rather than computed limits. Published calculators (`SigmaOS-calculator`, `SigmaOS-calc`, `SigmaOS-tools-calc`) are arithmetic/desktop and do not plot.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** implicit multiplication, user functions, piecewise if(), units DB, REPL, PNG backend
- **Test evidence:** 12 tests green; CLI e2e verified (eval/plot/sparkline/SVG)
- Declared next milestone: implicit multiplication, user functions, piecewise if(), units DB, REPL, PNG backend
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
