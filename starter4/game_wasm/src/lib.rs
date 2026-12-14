pub mod matrix_lab;

use matrix_lab::*;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct Field {
    label: String,
}
#[derive(Serialize)]
struct Problem {
    prompt: &'static str,
    fields: Vec<Field>,
}

fn problem(room: u32) -> Problem {
    let (prompt, labels, shape) = match room {
        1 => ("A = [[0,2,0],[1,3,0],[0,1,1]]. Hitung determinan A dan entri invers A. Gunakan titik desimal.", &["det(A)"][..], Some(("A⁻¹",3,3))),
        2 => ("I: x + 2y = 0, 2x − y = 5. II: x + 2y = 3, 2x + 4y = 6. III: x + 2y = 3, 2x + 4y = 7. Tulis jenis setiap SPL (unik / tak hingga / tidak konsisten) dan solusi I. Untuk sistem homogen dengan koefisien II, berikan satu vektor solusi bukan nol.", &["Jenis I","x (I)","y (I)","Jenis II","Jenis III","x (homogen)","y (homogen)"][..], None),
        3 => ("Lift memakai arah a × b, dengan a = (2, −1, 3) dan b = (1, 4, −2). Masukkan ketiga komponen menurut kaidah tangan kanan.", &["x","y","z"][..], None),
        4 => ("A = [[1,2,−1],[2,4,−2]]. Hitung rank, nulitas, dan semua entri transpos A.", &["Rank","Nulitas"][..], Some(("Aᵀ",3,2))),
        _ => ("Ruangan tidak dikenal.", &[][..], None),
    };
    let mut fields: Vec<_> = labels
        .iter()
        .map(|s| Field {
            label: s.to_string(),
        })
        .collect();
    if let Some((name, rows, cols)) = shape {
        for i in 1..=rows {
            for j in 1..=cols {
                fields.push(Field {
                    label: format!("{name} [{i},{j}]"),
                });
            }
        }
    }
    Problem { prompt, fields }
}

#[wasm_bindgen]
pub fn lab_problem(room: u32) -> String {
    serde_json::to_string(&problem(room)).expect("serializable problem")
}

fn numbers(fields: &[String]) -> Option<Vec<f64>> {
    fields
        .iter()
        .map(|s| s.trim().parse::<f64>().ok().filter(|x| x.is_finite()))
        .collect()
}
fn near(x: f64, y: f64) -> bool {
    (x - y).abs() <= EPS
}
fn matches_values(fields: &[String], expected: &[f64]) -> bool {
    fields.len() == expected.len()
        && numbers(fields).is_some_and(|v| v.iter().zip(expected).all(|(&x, &y)| near(x, y)))
}
fn safe(room_fields: &[String]) -> bool {
    let a = Matrix::new(3, 3, vec![0., 2., 0., 1., 3., 0., 0., 1., 1.]);
    let (Some(det), Some(inv)) = (a.det_obe(), a.inverse_gauss_jordan()) else {
        return false;
    };
    if inv.rows != a.rows
        || inv.cols != a.cols
        || !matches_values(&room_fields[..1], &[det])
        || !matches_values(&room_fields[1..], &inv.data)
    {
        return false;
    }
    a.multiply(&inv).is_some_and(|m| {
        m.rows == a.rows
            && m.cols == a.cols
            && (0..m.rows)
                .all(|i| (0..m.cols).all(|j| near(m.get(i, j), if i == j { 1. } else { 0. })))
    })
}
fn kind(solution: &NonHomogenSolution) -> &'static str {
    match solution {
        NonHomogenSolution::Unique(_) => "unik",
        NonHomogenSolution::Infinite => "tak hingga",
        NonHomogenSolution::Inconsistent => "tidak konsisten",
    }
}
fn kernel_vector(a: &Matrix, v: &[f64]) -> bool {
    if v.len() != a.cols || !v.iter().all(|x| x.is_finite()) {
        return false;
    }
    let scale = v.iter().map(|x| x.abs()).fold(0.0, f64::max);
    scale > 0.0
        && (0..a.rows).all(|i| near((0..a.cols).map(|j| a.get(i, j) * (v[j] / scale)).sum(), 0.0))
}
fn systems(fields: &[String]) -> bool {
    let a = Matrix::new(2, 2, vec![1., 2., 2., -1.]);
    let b = Matrix::new(2, 2, vec![1., 2., 2., 4.]);
    let first = solve_spl_non_homogen(&a, &[0., 5.]);
    let second = solve_spl_non_homogen(&b, &[3., 6.]);
    let third = solve_spl_non_homogen(&b, &[3., 7.]);
    for (i, s) in [(0, &first), (3, &second), (4, &third)] {
        if !fields[i].trim().eq_ignore_ascii_case(kind(s)) {
            return false;
        }
    }
    let (NonHomogenSolution::Unique(x), HomogenSolution::NonTrivial(w)) =
        (first, solve_spl_homogen(&b))
    else {
        return false;
    };
    matches_values(&fields[1..3], &x)
        && kernel_vector(&b, &w)
        && numbers(&fields[5..]).is_some_and(|v| kernel_vector(&b, &v))
}
#[wasm_bindgen]
pub fn lab_check(room: u32, answers_json: &str) -> bool {
    let Ok(fields) = serde_json::from_str::<Vec<String>>(answers_json) else {
        return false;
    };
    if fields.len() != problem(room).fields.len() {
        return false;
    }
    match room {
        1 => safe(&fields),
        2 => systems(&fields),
        3 => {
            let cross = cross_product_3d([2., -1., 3.], [1., 4., -2.]);
            cross.iter().any(|x| x.abs() > EPS) && matches_values(&fields, &cross)
        }
        4 => {
            let a = Matrix::new(2, 3, vec![1., 2., -1., 2., 4., -2.]);
            let (rank, nullity) = a.rank_and_nullity();
            let t = a.transpose();
            rank <= a.rows
                && rank.checked_add(nullity) == Some(a.cols)
                && (t.rows, t.cols) == (a.cols, a.rows)
                && matches_values(&fields[..2], &[rank as f64, nullity as f64])
                && matches_values(&fields[2..], &t.data)
        }
        _ => false,
    }
}

#[cfg(test)]
mod panel_tests {
    use super::*;
    #[test]
    fn public_contract_and_invalid_submissions() {
        for (room, count) in [(1, 10), (2, 7), (3, 3), (4, 8)] {
            let p: serde_json::Value = serde_json::from_str(&lab_problem(room)).unwrap();
            assert_eq!(p.as_object().unwrap().len(), 2);
            assert!(!p["prompt"].as_str().unwrap().is_empty());
            let fields = p["fields"].as_array().unwrap();
            assert_eq!(fields.len(), count);
            assert!(fields
                .iter()
                .all(|f| f.as_object().unwrap().len() == 1
                    && !f["label"].as_str().unwrap().is_empty()));
            for bad in ["{}", "[]", "null", "[1,2,3]", "invalid"] {
                assert!(!lab_check(room, bad));
            }
            for bad in ["0", "NaN", "inf", ""] {
                assert!(!lab_check(
                    room,
                    &serde_json::to_string(&vec![bad; count]).unwrap()
                ));
            }
        }
        for room in [0, 5, u32::MAX] {
            assert!(problem(room).fields.is_empty());
            assert!(!lab_check(room, "[]"));
        }
    }
}
