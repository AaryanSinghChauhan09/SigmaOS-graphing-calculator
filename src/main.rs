//! SigmaOS-graphing-calculator — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_graphing_calculator_lib::{Component, ComponentLifecycle};

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-graphing-calculator: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-graphing-calculator: ok");
}
