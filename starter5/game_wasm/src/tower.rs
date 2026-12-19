pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

fn dot3(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(v: Vec3) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

fn finite_vec3(v: Vec3) -> bool {
    v.iter().all(|x| x.is_finite())
}

fn multiply_mat2(a: Mat2, b: Mat2) -> Mat2 {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    // Skalar tidak valid membuat pemeriksaan gagal, termasuk saat tidak ada sampel.
    if scalars.iter().any(|scalar| !scalar.is_finite()) {
        return false;
    }

    // Syarat pertama: himpunan harus memuat vektor nol.
    if !in_set([0.0, 0.0, 0.0]) {
        return false;
    }

    // Sampel yang bukan anggota tidak ikut dalam pengujian ketertutupan.
    let members: Vec<Vec3> = samples
        .iter()
        .copied()
        .filter(|sample| in_set(*sample))
        .collect();

    // Syarat kedua: jumlah setiap pasangan anggota tetap berada di himpunan.
    for &u in &members {
        for &v in &members {
            let sum = [u[0] + v[0], u[1] + v[1], u[2] + v[2]];
            if !finite_vec3(sum) || !in_set(sum) {
                return false;
            }
        }
    }

    // Syarat ketiga: setiap hasil kali skalar yang diberikan tetap menjadi anggota.
    for &scalar in scalars {
        for &u in &members {
            let scaled = [scalar * u[0], scalar * u[1], scalar * u[2]];
            if !finite_vec3(scaled) || !in_set(scaled) {
                return false;
            }
        }
    }

    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    let input = [v1, v2, v3];
    if input.iter().any(|&v| !finite_vec3(v)) {
        return None;
    }

    let mut basis = [[0.0; 3]; 3];

    // Modified Gram-Schmidt: setiap residual diproyeksikan terhadap basis
    // yang sudah ortonormal, kemudian dinormalisasi.
    for (index, vector) in input.into_iter().enumerate() {
        let mut residual = vector;
        for &unit in &basis[..index] {
            let projection = dot3(residual, unit);
            if !projection.is_finite() {
                return None;
            }
            for component in 0..3 {
                residual[component] -= projection * unit[component];
            }
        }

        let length = norm3(residual);
        if !length.is_finite() || length <= EPS {
            return None;
        }

        for component in 0..3 {
            basis[index][component] = residual[component] / length;
        }
        if !finite_vec3(basis[index]) {
            return None;
        }
    }

    Some(basis)
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    multiply_mat2(multiply_mat2(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if a.iter().flatten().any(|value| !value.is_finite()) {
        return None;
    }

    let trace = a[0][0] + a[1][1];
    let determinant = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    if !trace.is_finite() || !determinant.is_finite() {
        return None;
    }

    let mut discriminant = trace * trace - 4.0 * determinant;
    if !discriminant.is_finite() {
        return None;
    }

    if discriminant < -EPS {
        return None;
    }
    if discriminant.abs() <= EPS {
        discriminant = 0.0;
    }

    let root = discriminant.sqrt();
    let first = (trace - root) / 2.0;
    let second = (trace + root) / 2.0;
    if !first.is_finite() || !second.is_finite() {
        return None;
    }

    Some((first.min(second), first.max(second)))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || a.iter().flatten().any(|value| !value.is_finite()) {
        return None;
    }

    // Pastikan lambda cocok dengan salah satu nilai eigen riil.
    let (small, large) = eigenvalues_2x2(a)?;
    let matches_eigenvalue = [small, large].into_iter().any(|eigenvalue| {
        let scale = 1.0_f64.max(lambda.abs()).max(eigenvalue.abs());
        (lambda - eigenvalue).abs() <= EPS * scale
    });
    if !matches_eigenvalue {
        return None;
    }

    let c00 = a[0][0] - lambda;
    let c01 = a[0][1];
    let c10 = a[1][0];
    let c11 = a[1][1] - lambda;
    if [c00, c01, c10, c11].iter().any(|value| !value.is_finite()) {
        return None;
    }

    // Ambil baris dengan norma terbesar. Vektor yang tegak lurus terhadap
    // baris tersebut menjadi kandidat kernel satu dimensi.
    let row0_norm = c00.hypot(c01);
    let row1_norm = c10.hypot(c11);
    let largest_row = row0_norm.max(row1_norm);
    let scale = 1.0_f64
        .max(a.iter().flatten().map(|x| x.abs()).fold(0.0, f64::max))
        .max(lambda.abs());
    let residual_tolerance = EPS * scale;

    let candidate = if largest_row <= residual_tolerance {
        // Jika A - lambda I mendekati matriks nol, semua vektor adalah
        // vektor eigen; pilih salah satu vektor satuan.
        [1.0, 0.0]
    } else if row0_norm >= row1_norm {
        [-c01 / row0_norm, c00 / row0_norm]
    } else {
        [-c11 / row1_norm, c10 / row1_norm]
    };

    if candidate.iter().any(|value| !value.is_finite()) {
        return None;
    }

    // Validasi kedua baris agar kandidat benar-benar menyelesaikan
    // (A - lambda I)x ~= 0 dalam toleransi relatif.
    let r0 = c00 * candidate[0] + c01 * candidate[1];
    let r1 = c10 * candidate[0] + c11 * candidate[1];
    let residual = r0.hypot(r1);
    if !residual.is_finite() || residual > residual_tolerance {
        return None;
    }

    Some(candidate)
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !lambda.is_finite()
        || !tol.is_finite()
        || tol < 0.0
        || v.iter().any(|value| !value.is_finite())
        || a.iter().flatten().any(|value| !value.is_finite())
    {
        return false;
    }

    // Skala vektor terlebih dahulu agar norma dan residu tetap stabil
    // untuk vektor yang sangat besar maupun sangat kecil.
    let scale = v[0].abs().max(v[1].abs());
    if scale == 0.0 {
        return false;
    }
    let scaled = [v[0] / scale, v[1] / scale];
    let scaled_norm = scaled[0].hypot(scaled[1]);

    // ||v|| > EPS, ditulis ulang agar tidak perlu menghitung norma besar
    // yang berpotensi overflow.
    if scale <= EPS / scaled_norm {
        return false;
    }

    let unit = [scaled[0] / scaled_norm, scaled[1] / scaled_norm];
    let av = [
        a[0][0] * unit[0] + a[0][1] * unit[1],
        a[1][0] * unit[0] + a[1][1] * unit[1],
    ];
    let lambda_v = [lambda * unit[0], lambda * unit[1]];
    let residual = (av[0] - lambda_v[0]).hypot(av[1] - lambda_v[1]);

    residual.is_finite() && residual <= tol
}

#[cfg(test)]
mod tests;
