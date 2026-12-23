//! Debugging tool: weighs the given paths and times it.
use std::path::Path;
use std::time::Instant;

fn main() {
    for path in std::env::args().skip(1) {
        let start = Instant::now();
        let weight = scan::weight::weigh(Path::new(&path));
        println!(
            "{:>9.3} GB given back  {:>9.3} GB in Finder  {:>6} ms  {path}",
            weight.bytes as f64 / 1e9,
            weight.apparent as f64 / 1e9,
            start.elapsed().as_millis()
        );
    }
}
