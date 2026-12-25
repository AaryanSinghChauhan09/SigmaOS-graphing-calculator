//! SigmaOS-graphing-calculator — expression evaluation and function plotting.
//!
//! - [`expr`]: recursive-descent parser + evaluator for arithmetic
//!   expressions with variables, constants (`pi`, `e`, `tau`), and
//!   ~25 functions (`sin`…`max`, `pow`, `hypot`, `atan2`).
//! - [`plot`]: uniform sampling, unicode sparkline renderer, and SVG
//!   output with NaN-gap handling for domain singularities.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod expr;
pub mod plot;

pub use expr::{eval, eval_str, parse, Expr, ParseError, Vars};
pub use plot::{sample, sparkline, to_svg, Sample};
