use std::io::{self, Write};
fn main() {
    let bars = [("hit", 14usize), ("miss", 4), ("stale", 2)];
    let mut out = io::stdout().lock();
    for (label, n) in bars {
        let bar = "#".repeat(n);
        if writeln!(out, "{label:>6} | {bar}").is_err() {
            std::process::exit(0);
        }
    }
}