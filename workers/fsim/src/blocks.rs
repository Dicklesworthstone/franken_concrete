//! Linear algebra for a line of cells that feel only their neighbours.

/// Unknowns in a cell.
pub const M: usize = 10;
/// One value for each unknown of a cell.
pub type Cell = [f64; M];
/// Derivatives of a cell's equations: one row for each equation, one column for each unknown.
pub type Block = [Cell; M];

/// The greatest size among all entries; not a number if any entry is not.
#[must_use]
pub fn largest(rows: &[Cell]) -> f64 {
    rows.iter().flatten().fold(0.0, |most: f64, v| if v.is_nan() || v.abs() > most { v.abs() } else { most })
}

/// Solves `a x = b` for several right-hand sides, the columns of `b`: Gaussian elimination, largest pivot first.
fn eliminate<const N: usize>(mut a: Block, mut b: [[f64; N]; M]) -> [[f64; N]; M] {
    for c in 0..M {
        let pivot = (c..M).fold(c, |best, r| if a[r][c].abs() > a[best][c].abs() { r } else { best });
        a.swap(c, pivot);
        b.swap(c, pivot);
        let (top, answer) = (a[c], b[c]);
        for r in c + 1..M {
            let f = a[r][c] / top[c];
            a[r].iter_mut().zip(&top).for_each(|(v, t)| *v -= f * t);
            b[r].iter_mut().zip(&answer).for_each(|(v, t)| *v -= f * t);
        }
    }
    for c in (0..M).rev() {
        let own = a[c][c];
        b[c].iter_mut().for_each(|v| *v /= own);
        let answer = b[c];
        for r in 0..c {
            let f = a[r][c];
            b[r].iter_mut().zip(&answer).for_each(|(v, t)| *v -= f * t);
        }
    }
    b
}

/// What a cell's equations feel of the cell before, itself and the cell after.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// Derivatives by the unknowns of the cell before.
    pub before: Block,
    /// By its own.
    pub own: Block,
    /// By those of the cell after.
    pub after: Block,
}

impl Row {
    /// A row of zeros.
    pub const ZERO: Self = Self { before: [[0.0; M]; M], own: [[0.0; M]; M], after: [[0.0; M]; M] };
}

/// Solves the block tridiagonal system `rows * x = rhs`.
#[must_use]
pub fn thomas(rows: &[Row], rhs: &[Cell]) -> Vec<Cell> {
    // Each entry holds the block that multiplies the next cell, and in the last column the answer without it.
    let mut solved: Vec<[[f64; M + 1]; M]> = Vec::with_capacity(rows.len());
    for (row, want) in rows.iter().zip(rhs) {
        let mut own = row.own;
        let mut right = [[0.0; M + 1]; M];
        for r in 0..M {
            right[r][..M].copy_from_slice(&row.after[r]);
            right[r][M] = want[r];
            for (share, above) in row.before[r].iter().zip(solved.last().into_iter().flatten()) {
                own[r].iter_mut().zip(above).for_each(|(v, a)| *v -= share * a);
                right[r][M] -= share * above[M];
            }
        }
        solved.push(eliminate(own, right));
    }
    let mut x: Vec<Cell> = solved.iter().map(|s| s.map(|row| row[M])).collect();
    for i in (0..x.len().saturating_sub(1)).rev() {
        let next = x[i + 1];
        for (v, row) in x[i].iter_mut().zip(&solved[i]) {
            *v -= row.iter().zip(&next).map(|(a, b)| a * b).sum::<f64>();
        }
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_system_gives_back_the_answer_it_was_made_from() {
        // A fixed scramble whose diagonal blocks need pivoting.
        let n = 7;
        let v = |a: usize, b: usize, c: usize| (((a * 37 + b * 101 + c * 59) % 97) as f64 - 48.0) / 16.0;
        let block =
            |f: &dyn Fn(usize, usize) -> f64| -> Block { std::array::from_fn(|r| std::array::from_fn(|c| f(r, c))) };
        let row = |i: usize| Row {
            before: block(&|r, c| if i > 0 { v(i + 9, c, r) } else { 0.0 }),
            own: block(&|r, c| v(i, r, c) + if c == (r + 3) % M { 40.0 } else { 0.0 }),
            after: block(&|r, c| if i + 1 < n { v(i + 5, r, c + 2) } else { 0.0 }),
        };
        let rows: Vec<Row> = (0..n).map(row).collect();
        let want: Vec<Cell> = (0..n).map(|i| std::array::from_fn(|c| v(c, i, 4))).collect();
        let dot = |block: &Block, r: usize, x: &Cell| block[r].iter().zip(x).map(|(a, b)| a * b).sum::<f64>();
        let rhs = |i: usize| -> Cell {
            std::array::from_fn(|r| {
                let before = if i > 0 { dot(&rows[i].before, r, &want[i - 1]) } else { 0.0 };
                let after = if i + 1 < n { dot(&rows[i].after, r, &want[i + 1]) } else { 0.0 };
                before + dot(&rows[i].own, r, &want[i]) + after
            })
        };
        let rhs: Vec<Cell> = (0..n).map(rhs).collect();
        for (got, want) in thomas(&rows, &rhs).iter().zip(&want) {
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 1e-9, "{g} is not {w}");
            }
        }
    }

    #[test]
    fn a_lost_number_is_never_the_smaller_one() {
        let mut cells = [[0.5; M]; 3];
        assert_eq!(largest(&cells), 0.5);
        cells[1][4] = f64::NAN;
        assert!(largest(&cells).is_nan());
    }
}
