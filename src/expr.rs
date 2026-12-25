//! Expression lexer, parser, and evaluator.
//!
//! Grammar (loosest to tightest binding):
//!   expr    := term (('+' | '-') term)*
//!   term    := unary (('*' | '/') unary)*
//!   unary   := '-' unary | '+' unary | power
//!   power   := postfix ('^' unary)?        // right-associative
//!   postfix := primary
//!   primary := NUMBER | IDENT | IDENT '(' args ')' | '(' expr ')'
//!
//! Domain errors (sqrt of a negative, log of <= 0, ...) evaluate to
//! `NaN` so plotters can render them as gaps instead of aborting.
//! Parse errors are hard [`ParseError`]s.

use std::collections::HashMap;
use std::fmt;

/// Parse/lex failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Ran out of input mid-expression.
    UnexpectedEof,
    /// Token where an expression was expected.
    UnexpectedToken(String),
    /// Unclosed `(`.
    UnclosedParen,
    /// Trailing tokens after a complete expression.
    TrailingInput(String),
    /// Unknown function or constant name.
    UnknownName(String),
    /// Wrong argument count for a function.
    BadArity {
        /// Function name.
        name: String,
        /// Expected count.
        want: usize,
        /// Got count.
        got: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => write!(f, "unexpected end of expression"),
            Self::UnexpectedToken(t) => write!(f, "unexpected token: {t}"),
            Self::UnclosedParen => write!(f, "unclosed '('"),
            Self::TrailingInput(t) => write!(f, "trailing input: {t}"),
            Self::UnknownName(n) => write!(f, "unknown name: {n}"),
            Self::BadArity { name, want, got } => {
                write!(f, "{name}: expected {want} args, got {got}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
    Comma,
    Eof,
}

fn lex(src: &str) -> Result<Vec<Tok>, ParseError> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i] as char;
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '0'..='9' | '.' => {
                let start = i;
                let mut seen_dot = false;
                while i < b.len() {
                    let c = b[i] as char;
                    if c.is_ascii_digit() {
                        i += 1;
                    } else if c == '.' && !seen_dot {
                        seen_dot = true;
                        i += 1;
                    } else if (c == 'e' || c == 'E') && i + 1 < b.len() {
                        // exponent: e[+-]?digits
                        let mut j = i + 1;
                        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                            j += 1;
                        }
                        if j < b.len() && (b[j] as char).is_ascii_digit() {
                            i = j;
                            while i < b.len() && (b[i] as char).is_ascii_digit() {
                                i += 1;
                            }
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                let text = &src[start..i];
                let v: f64 = text
                    .parse()
                    .map_err(|_| ParseError::UnexpectedToken(text.to_string()))?;
                out.push(Tok::Num(v));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let start = i;
                while i < b.len() {
                    let c = b[i] as char;
                    if c.is_ascii_alphanumeric() || c == '_' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push(Tok::Ident(src[start..i].to_string()));
            }
            '+' | '-' | '*' | '/' | '^' => {
                out.push(Tok::Op(c));
                i += 1;
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            _ => return Err(ParseError::UnexpectedToken(c.to_string())),
        }
    }
    out.push(Tok::Eof);
    Ok(out)
}

/// Parsed expression tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Numeric literal.
    Num(f64),
    /// Variable lookup (`x` by convention).
    Var(String),
    /// Named constant (`pi`, `e`, ...).
    Const(f64),
    /// `f(args...)`.
    Call(String, Vec<Expr>),
    /// `a + b`, `a - b`, `a * b`, `a / b`, `a ^ b`.
    Bin(char, Box<Expr>, Box<Expr>),
    /// `-a` / `+a`.
    Neg(Box<Expr>),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }
    fn next(&mut self) -> Tok {
        let t = self.toks[self.pos.min(self.toks.len() - 1)].clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.term()?;
        loop {
            match self.peek() {
                Tok::Op('+') | Tok::Op('-') => {
                    let op = match self.next() {
                        Tok::Op(c) => c,
                        _ => unreachable!(),
                    };
                    let rhs = self.term()?;
                    lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.unary()?;
        loop {
            match self.peek() {
                Tok::Op('*') | Tok::Op('/') => {
                    let op = match self.next() {
                        Tok::Op(c) => c,
                        _ => unreachable!(),
                    };
                    let rhs = self.unary()?;
                    lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            Tok::Op('-') => {
                self.next();
                Ok(Expr::Neg(Box::new(self.unary()?)))
            }
            Tok::Op('+') => {
                self.next();
                self.unary()
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Result<Expr, ParseError> {
        let base = self.primary()?;
        if matches!(self.peek(), Tok::Op('^')) {
            self.next();
            // Right-associative: exponent parses at unary level so
            // `2^-3` and `2^3^2` both work.
            let exp = self.unary()?;
            Ok(Expr::Bin('^', Box::new(base), Box::new(exp)))
        } else {
            Ok(base)
        }
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        match self.next() {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::Ident(name) => {
                if matches!(self.peek(), Tok::LParen) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Tok::RParen) {
                        loop {
                            args.push(self.expr()?);
                            match self.peek() {
                                Tok::Comma => {
                                    self.next();
                                }
                                Tok::RParen => break,
                                _ => return Err(ParseError::UnexpectedEof),
                            }
                        }
                    }
                    if !matches!(self.next(), Tok::RParen) {
                        return Err(ParseError::UnclosedParen);
                    }
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Tok::LParen => {
                let e = self.expr()?;
                if !matches!(self.next(), Tok::RParen) {
                    return Err(ParseError::UnclosedParen);
                }
                Ok(e)
            }
            Tok::Eof => Err(ParseError::UnexpectedEof),
            other => Err(ParseError::UnexpectedToken(tok_text(&other))),
        }
    }
}

fn tok_text(t: &Tok) -> String {
    match t {
        Tok::Num(v) => v.to_string(),
        Tok::Ident(s) => s.clone(),
        Tok::Op(c) => c.to_string(),
        Tok::LParen => "(".into(),
        Tok::RParen => ")".into(),
        Tok::Comma => ",".into(),
        Tok::Eof => "<eof>".into(),
    }
}

/// Parse a source string into an [`Expr`].
pub fn parse(src: &str) -> Result<Expr, ParseError> {
    let toks = lex(src)?;
    let mut p = Parser { toks, pos: 0 };
    let e = p.expr()?;
    match p.peek() {
        Tok::Eof => Ok(e),
        other => Err(ParseError::TrailingInput(tok_text(other))),
    }
}

/// Named constants available to expressions.
fn constant(name: &str) -> Option<f64> {
    match name {
        "pi" | "PI" | "π" => Some(std::f64::consts::PI),
        "e" | "E" => Some(std::f64::consts::E),
        "tau" | "TAU" | "τ" => Some(std::f64::consts::TAU),
        _ => None,
    }
}

/// Variable bindings for evaluation (`x` is the conventional name).
pub type Vars = HashMap<String, f64>;

fn func(name: &str, args: &[f64]) -> Option<f64> {
    let f = match name {
        "sin" => f64::sin,
        "cos" => f64::cos,
        "tan" => f64::tan,
        "asin" => f64::asin,
        "acos" => f64::acos,
        "atan" => f64::atan,
        "atan2" => return args.first().zip(args.get(1)).map(|(a, b)| a.atan2(*b)),
        "sinh" => f64::sinh,
        "cosh" => f64::cosh,
        "tanh" => f64::tanh,
        "sqrt" => f64::sqrt,
        "cbrt" => f64::cbrt,
        "abs" => f64::abs,
        "exp" => f64::exp,
        "ln" | "log" => f64::ln,
        "log10" | "log2" => {
            return args
                .first()
                .map(|v| if name == "log10" { v.log10() } else { v.log2() })
        }
        "floor" => f64::floor,
        "ceil" => f64::ceil,
        "round" => f64::round,
        "trunc" => f64::trunc,
        "min" => return args.iter().copied().reduce(f64::min),
        "max" => return args.iter().copied().reduce(f64::max),
        "pow" => return args.first().zip(args.get(1)).map(|(a, b)| a.powf(*b)),
        "hypot" => return args.first().zip(args.get(1)).map(|(a, b)| a.hypot(*b)),
        _ => return None,
    };
    args.first().map(|v| f(*v))
}

fn arity(name: &str) -> Option<(usize, usize)> {
    // (min, max) argument counts; None = variadic ≥1.
    Some(match name {
        "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh" | "sqrt"
        | "cbrt" | "abs" | "exp" | "ln" | "log" | "log10" | "log2" | "floor" | "ceil" | "round"
        | "trunc" => (1, 1),
        "atan2" | "pow" | "hypot" => (2, 2),
        "min" | "max" => (1, usize::MAX),
        _ => return None,
    })
}

/// Evaluate `expr` with the given variable bindings.
///
/// Unknown identifiers resolve as variables; missing variables evaluate
/// to `NaN`. Domain errors produce `NaN`.
pub fn eval(expr: &Expr, vars: &Vars) -> f64 {
    match expr {
        Expr::Num(v) => *v,
        Expr::Var(name) => {
            if let Some(c) = constant(name) {
                return c;
            }
            vars.get(name).copied().unwrap_or(f64::NAN)
        }
        Expr::Const(v) => *v,
        Expr::Call(name, args) => {
            if let Some((lo, hi)) = arity(name) {
                if args.len() < lo || args.len() > hi {
                    return f64::NAN;
                }
            } else {
                return f64::NAN; // unknown function
            }
            let vals: Vec<f64> = args.iter().map(|a| eval(a, vars)).collect();
            func(name, &vals).unwrap_or(f64::NAN)
        }
        Expr::Bin(op, a, b) => {
            let x = eval(a, vars);
            let y = eval(b, vars);
            match op {
                '+' => x + y,
                '-' => x - y,
                '*' => x * y,
                '/' => x / y,
                '^' => x.powf(y),
                _ => f64::NAN,
            }
        }
        Expr::Neg(a) => -eval(a, vars),
    }
}

/// Parse and evaluate in one step.
pub fn eval_str(src: &str, vars: &Vars) -> Result<f64, ParseError> {
    Ok(eval(&parse(src)?, vars))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(src: &str) -> f64 {
        let vars = HashMap::from([("x".to_string(), 3.0)]);
        eval_str(src, &vars).unwrap()
    }

    #[test]
    fn arithmetic() {
        assert_eq!(v("1+2*3"), 7.0);
        assert_eq!(v("(1+2)*3"), 9.0);
        assert_eq!(v("10/4"), 2.5);
        assert_eq!(v("-2^2"), -4.0); // unary binds looser than ^? check: -2^2 = -(2^2)
        assert_eq!(v("2^-1"), 0.5);
        assert_eq!(v("2^3^2"), 512.0); // right assoc
    }

    #[test]
    fn variables_and_constants() {
        assert_eq!(v("x*2"), 6.0);
        assert!((v("pi") - std::f64::consts::PI).abs() < 1e-12);
        assert!((v("sin(pi/2)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn functions() {
        assert_eq!(v("sqrt(16)+abs(-3)+floor(2.7)"), 9.0);
        assert_eq!(v("min(3,1,2)+max(3,1,2)"), 4.0);
        assert_eq!(v("pow(2,10)"), 1024.0);
        assert!(v("atan2(1,1)") > 0.7);
    }

    #[test]
    fn domain_errors_are_nan() {
        assert!(v("sqrt(-1)").is_nan());
        assert!(!v("ln(0)").is_finite()); // -inf
        assert!(v("1/0").is_infinite());
    }

    #[test]
    fn parse_errors() {
        assert!(matches!(parse("1+"), Err(ParseError::UnexpectedEof)));
        assert!(matches!(parse("(1+2"), Err(ParseError::UnclosedParen)));
        assert!(matches!(parse("1 2"), Err(ParseError::TrailingInput(_))));
        assert!(matches!(parse("@"), Err(ParseError::UnexpectedToken(_))));
    }

    #[test]
    fn missing_var_is_nan() {
        let vars = HashMap::new();
        assert!(eval_str("y+1", &vars).unwrap().is_nan());
    }
}
