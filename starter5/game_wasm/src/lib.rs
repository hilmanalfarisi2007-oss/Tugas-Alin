pub mod tower;

use serde::Serialize;
use tower::*;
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

// Soal per tingkat. Angka di sini sengaja berbeda dari contoh di jobsheet dan unit test,
// agar mahasiswa tetap menghitung sendiri.
const CRYSTALS: (Vec3, Vec3, Vec3) = ([3.0, 4.0, 0.0], [7.0, 1.0, 0.0], [10.0, 1.0, 5.0]);
const MIRROR: Mat2 = [[2.0, 1.0], [1.0, 2.0]];
const BEAM: [f64; 2] = [2.0, -1.0];
const CONTROL_M: Mat2 = [[1.0, 3.0], [2.0, 1.0]];
const CONTROL_B: Mat2 = [[0.0, 1.0], [1.0, 0.0]];
const SHIELD: Mat2 = [[4.0, 1.0], [2.0, 3.0]];

fn labels(list: &[&str]) -> Vec<Field> {
    list.iter()
        .map(|s| Field {
            label: s.to_string(),
        })
        .collect()
}

fn problem(floor: u32) -> Problem {
    let (prompt, fields) = match floor {
        1 => (
            "Zona A: aturan z = 0. Zona B: aturan x + y + z = 2. Zona C: aturan semua komponen bilangan bulat.\n\
             Manakah zona yang memenuhi syarat subruang pada sampel yang diuji? Tulis ya atau tidak untuk setiap zona.\n\
             Kristal: v1 = (3, 4, 0), v2 = (7, 1, 0), v3 = (10, 1, 5).\n\
             Tulis hasil Gram-Schmidt e1, e2, e3. Gunakan titik desimal.",
            labels(&[
                "Zona A subruang? (ya/tidak)", "Zona B subruang? (ya/tidak)", "Zona C subruang? (ya/tidak)",
                "e1 x", "e1 y", "e1 z", "e2 x", "e2 y", "e2 z", "e3 x", "e3 y", "e3 z",
            ]),
        ),
        2 => (
            "Cermin A = [[2, 1], [1, 2]] dan laser v = (2, -1). Hitung arah pantulan A v.\n\
             Panel kontrol: T(M) = A M B dengan M = [[1, 3], [2, 1]] dan B = [[0, 1], [1, 0]].\n\
             Tulis hasil T(M) per baris. Gunakan titik desimal.",
            labels(&["A v x", "A v y", "T(M) [1,1]", "T(M) [1,2]", "T(M) [2,1]", "T(M) [2,2]"]),
        ),
        3 => (
            "Perisai Guardian: A = [[4, 1], [2, 3]].\n\
             Hitung kedua nilai eigen dari det(A - lambda I) = 0, lalu satu vektor eigen untuk masing-masing.\n\
             Nilai eigen ditulis menaik. Vektor eigen boleh dikalikan skalar selama normanya lebih dari 0.000001.",
            labels(&[
                "lambda 1", "lambda 2", "vektor eigen 1 x", "vektor eigen 1 y", "vektor eigen 2 x", "vektor eigen 2 y",
            ]),
        ),
        _ => ("Tingkat tidak dikenal.", Vec::new()),
    };
    Problem { prompt, fields }
}

#[wasm_bindgen]
pub fn tower_problem(floor: u32) -> String {
    serde_json::to_string(&problem(floor)).expect("serializable problem")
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
// Jawaban ya/tidak untuk tiga zona. Masukan selain "ya" dan "tidak" ditolak.
fn matches_zone_answers(fields: &[String], expected: [bool; 3]) -> bool {
    fields.len() == expected.len()
        && fields.iter().zip(expected).all(|(answer, expected)| {
            match answer.trim().to_ascii_lowercase().as_str() {
                "ya" | "iya" => expected,
                "tidak" => !expected,
                _ => false,
            }
        })
}

// Jawaban Gram-Schmidt dinilai dari sifatnya, bukan dengan membandingkan angka,
// karena basis ortonormal hanya tunggal sampai tanda. Syaratnya:
// (1) ortonormal, (2) e1 sejajar v1, (3) span(e1, e2) sama dengan span(v1, v2),
// dan (4) e3 sejajar normal bidang itu. Tanda setiap vektor basis bebas.
fn is_gs_answer(basis: &[Vec3; 3], v: &(Vec3, Vec3, Vec3)) -> bool {
    let d = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let x = |a: Vec3, b: Vec3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let tiny = |c: f64| c.abs() <= 1e-5;
    for i in 0..3 {
        if !tiny(d(basis[i], basis[i]) - 1.0) {
            return false;
        }
        for j in i + 1..3 {
            if !tiny(d(basis[i], basis[j])) {
                return false;
            }
        }
    }
    // e1 sejajar v1.
    if !x(v.0, basis[0]).iter().all(|c| tiny(*c)) {
        return false;
    }
    // span(e1, e2) sama dengan span(v1, v2): normal keduanya sejajar.
    let n_in = x(v.0, v.1);
    if !x(x(basis[0], basis[1]), n_in).iter().all(|c| tiny(*c)) {
        return false;
    }
    // v3 harus berada di luar bidang, dan e3 sejajar normal bidang itu.
    d(n_in, v.2).abs() > 1e-5 && x(n_in, basis[2]).iter().all(|c| tiny(*c))
}

fn floor1(fields: &[String]) -> bool {
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-5;
    let a = |v: Vec3| close(v[2], 0.0);
    let b = |v: Vec3| close(v[0] + v[1] + v[2], 2.0);
    let c = |v: Vec3| v.iter().all(|x| close(*x, x.round()));
    let samples = [[1.0, 2.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 2.0, 1.0]];
    let scalars = [-2.0, 0.5];
    let expected = [
        is_subspace_under_samples(a, &samples, &scalars),
        is_subspace_under_samples(b, &samples, &scalars),
        is_subspace_under_samples(c, &samples, &scalars),
    ];
    if !matches_zone_answers(&fields[..3], expected) {
        return false;
    }
    let Some(basis) = gram_schmidt_3d(CRYSTALS.0, CRYSTALS.1, CRYSTALS.2) else {
        return false;
    };
    if !is_gs_answer(&basis, &CRYSTALS) {
        return false;
    }
    let Some(v) = numbers(&fields[3..]) else {
        return false;
    };
    let mut submitted = [[0.0; 3]; 3];
    for (i, x) in v.iter().enumerate() {
        submitted[i / 3][i % 3] = *x;
    }
    is_gs_answer(&submitted, &CRYSTALS)
}

fn close_values(got: &[f64], expected: &[f64]) -> bool {
    got.len() == expected.len() && got.iter().zip(expected).all(|(&x, &y)| near(x, y))
}

fn reflected_beam() -> [f64; 2] {
    apply_linear_transform([MIRROR[0][0], MIRROR[1][0]], [MIRROR[0][1], MIRROR[1][1]], BEAM)
}

/// Arah laser untuk ditampilkan setelah server memverifikasi lantai 2.
#[wasm_bindgen]
pub fn tower_beam() -> String {
    serde_json::to_string(&reflected_beam()).expect("serializable beam")
}

fn floor2(fields: &[String]) -> bool {
    let Some(v) = numbers(fields) else {
        return false;
    };
    let reflected = reflected_beam();
    let got = apply_matrix_operator(MIRROR, CONTROL_M, CONTROL_B);
    let got = [got[0][0], got[0][1], got[1][0], got[1][1]];
    close_values(&v[..2], &reflected) && close_values(&v[2..], &got)
}

fn floor3(fields: &[String]) -> bool {
    let Some(v) = numbers(fields) else {
        return false;
    };
    let (l1, l2) = (v[0], v[1]);
    Some((l1, l2)) == eigenvalues_2x2(SHIELD)
        && verify_eigenvector(SHIELD, l1, [v[2], v[3]], EPS)
        && verify_eigenvector(SHIELD, l2, [v[4], v[5]], EPS)
}

#[wasm_bindgen]
pub fn tower_check(floor: u32, answers_json: &str) -> bool {
    let Ok(fields) = serde_json::from_str::<Vec<String>>(answers_json) else {
        return false;
    };
    if fields.len() != problem(floor).fields.len() {
        return false;
    }
    match floor {
        1 => floor1(&fields),
        2 => floor2(&fields),
        3 => floor3(&fields),
        _ => false,
    }
}

#[cfg(test)]
mod contract_tests {
    use super::*;

    // Tes ini hanya memeriksa kontrak antarmuka. Jawaban panel yang benar tidak
    // ditulis di sini, dan berasal dari fungsi yang Anda implementasikan di tower.rs.
    #[test]
    fn problem_exposes_the_expected_number_of_fields() {
        assert_eq!(problem(1).fields.len(), 12);
        assert_eq!(problem(2).fields.len(), 6);
        assert_eq!(problem(3).fields.len(), 6);
    }

    #[test]
    fn prompts_state_the_puzzle_data() {
        for floor in 1..=3 {
            assert!(!problem(floor).prompt.is_empty());
            assert!(problem(floor).fields.iter().all(|f| !f.label.is_empty()));
        }
    }

    #[test]
    fn malformed_input_is_rejected_without_calling_student_code() {
        for floor in 1..=3 {
            for bad in ["{}", "[]", "null", "invalid"] {
                assert!(!tower_check(floor, bad));
            }
            // Jumlah kolom yang salah harus ditolak sebelum fungsi latihan dipanggil.
            assert!(!tower_check(floor, r#"["x"]"#));
        }
        for floor in [0, 4, u32::MAX] {
            assert!(problem(floor).fields.is_empty());
            assert!(!tower_check(floor, "[]"));
        }
    }
}
