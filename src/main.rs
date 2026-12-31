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
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
