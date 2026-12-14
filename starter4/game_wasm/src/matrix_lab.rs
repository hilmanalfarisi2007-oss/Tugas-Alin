pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }
        let mut data = vec![0.0; self.rows * rhs.cols];
        for i in 0..self.rows {
            for j in 0..rhs.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(i, k) * rhs.get(k, j);
                }
                data[i * rhs.cols + j] = sum;
            }
        }
        Some(Matrix::new(self.rows, rhs.cols, data))
    }
    pub fn transpose(&self) -> Matrix {
        let mut out = Matrix::new(self.cols, self.rows, vec![0.0; self.cols * self.rows]);
        for i in 0..self.rows {
            for j in 0..self.cols {
                out.set(j, i, self.get(i, j));
            }
        }
        out
    }
    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut m = self.clone();
        let mut sign = 1.0;
        let mut det = 1.0;

        for col in 0..n {
            let mut pivot_row = col;
            let mut max_abs = m.get(col, col).abs();
            for r in (col + 1)..n {
                let val = m.get(r, col).abs();
                if val > max_abs {
                    max_abs = val;
                    pivot_row = r;
                }
            }
            if max_abs <= EPS {
                return Some(0.0);
            }
            if pivot_row != col {
                swap_rows(&mut m, col, pivot_row);
                sign = -sign;
            }
            let pivot = m.get(col, col);
            det *= pivot;
            for r in (col + 1)..n {
                let factor = m.get(r, col) / pivot;
                m.set(r, col, 0.0);
                for c in (col + 1)..n {
                    let updated = m.get(r, c) - factor * m.get(col, c);
                    m.set(r, c, updated);
                }
            }
        }
        Some(sign * det)
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut inv = Matrix::new(n, n, vec![0.0; n * n]);
        for i in 0..n {
            inv.set(i, i, 1.0);
        }

        for col in 0..n {
            let mut pivot_row = col;
            let mut max_abs = a.get(col, col).abs();
            for r in (col + 1)..n {
                let val = a.get(r, col).abs();
                if val > max_abs {
                    max_abs = val;
                    pivot_row = r;
                }
            }
            if max_abs <= EPS {
                return None;
            }
            if pivot_row != col {
                swap_rows(&mut a, col, pivot_row);
                swap_rows(&mut inv, col, pivot_row);
            }
            let pivot = a.get(col, col);
            for c in 0..n {
                a.set(col, c, a.get(col, c) / pivot);
                inv.set(col, c, inv.get(col, c) / pivot);
            }
            for r in 0..n {
                if r == col {
                    continue;
                }
                let factor = a.get(r, col);
                if factor.abs() > 0.0 {
                    for c in 0..n {
                        a.set(r, c, a.get(r, c) - factor * a.get(col, c));
                        inv.set(r, c, inv.get(r, c) - factor * inv.get(col, c));
                    }
                }
            }
        }
        Some(inv)
    }
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let (_, pivot_cols) = rref(self.clone(), self.cols);
        let rank = pivot_cols.len();
        (rank, self.cols - rank)
    }
}

fn swap_rows(m: &mut Matrix, r1: usize, r2: usize) {
    if r1 == r2 {
        return;
    }
    for c in 0..m.cols {
        let tmp = m.get(r1, c);
        m.set(r1, c, m.get(r2, c));
        m.set(r2, c, tmp);
    }
}

fn rref(mut m: Matrix, pivot_limit: usize) -> (Matrix, Vec<usize>) {
    let mut pivot_cols = Vec::new();
    let mut pivot_row = 0;

    for col in 0..pivot_limit.min(m.cols) {
        if pivot_row >= m.rows {
            break;
        }
        let mut best_row = pivot_row;
        let mut max_abs = m.get(pivot_row, col).abs();
        for r in (pivot_row + 1)..m.rows {
            let val = m.get(r, col).abs();
            if val > max_abs {
                max_abs = val;
                best_row = r;
            }
        }
        if max_abs <= EPS {
            continue;
        }
        if best_row != pivot_row {
            swap_rows(&mut m, pivot_row, best_row);
        }
        let pivot = m.get(pivot_row, col);
        m.set(pivot_row, col, 1.0);
        for c in (col + 1)..m.cols {
            m.set(pivot_row, c, m.get(pivot_row, c) / pivot);
        }
        for r in 0..m.rows {
            if r == pivot_row {
                continue;
            }
            let factor = m.get(r, col);
            if factor.abs() > 0.0 {
                m.set(r, col, 0.0);
                for c in (col + 1)..m.cols {
                    let updated = m.get(r, c) - factor * m.get(pivot_row, c);
                    m.set(r, c, updated);
                }
            }
        }
        pivot_cols.push(col);
        pivot_row += 1;
    }

    (m, pivot_cols)
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    if b.len() != a.rows {
        return NonHomogenSolution::Inconsistent;
    }
    let mut aug = Matrix::new(a.rows, a.cols + 1, vec![0.0; a.rows * (a.cols + 1)]);
    for r in 0..a.rows {
        for c in 0..a.cols {
            aug.set(r, c, a.get(r, c));
        }
        aug.set(r, a.cols, b[r]);
    }
    let (reduced, pivot_cols) = rref(aug, a.cols);
    let rank = pivot_cols.len();

    for r in rank..a.rows {
        if reduced.get(r, a.cols).abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }
    if rank < a.cols {
        return NonHomogenSolution::Infinite;
    }
    let x = (0..a.cols).map(|i| reduced.get(i, a.cols)).collect();
    NonHomogenSolution::Unique(x)
}
pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let (reduced, pivot_cols) = rref(a.clone(), a.cols);
    if pivot_cols.len() == a.cols {
        return HomogenSolution::TrivialOnly;
    }
    let free_col = (0..a.cols)
        .find(|c| !pivot_cols.contains(c))
        .expect("at least one free column exists");
    let mut v = vec![0.0; a.cols];
    v[free_col] = 1.0;
    for (pivot_row, &pcol) in pivot_cols.iter().enumerate() {
        v[pcol] = -reduced.get(pivot_row, free_col);
    }
    HomogenSolution::NonTrivial(v)
}
pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests;
