//! Prints `archive/twin/fleet/days.csv`: the same simulated days with fewer and with more trucks (plan §44.43, BD-130).
//!
//! ```sh
//! cargo run --locked -p fconc-world --example fleet_days > archive/twin/fleet/days.csv
//! ```

use fconc_world::fleet::{COLUMNS, keys, row};
use std::fmt::Write as _;

fn main() {
    let keys = keys();
    let mut out = format!("{COLUMNS}\n");
    std::thread::scope(|scope| {
        // Every other row each, so that both have as many long days.
        let threads = [0, 1].map(|first| {
            let mine: Vec<_> = keys.iter().skip(first).step_by(2).copied().collect();
            scope.spawn(move || mine.into_iter().map(row).collect::<Vec<_>>())
        });
        let rows = threads.map(|thread| thread.join().expect("every day can be played"));
        for n in 0..keys.len() {
            writeln!(out, "{}", rows[n % 2][n / 2]).expect("a string takes text");
        }
    });
    print!("{out}");
}
