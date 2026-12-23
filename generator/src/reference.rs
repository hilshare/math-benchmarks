//! The f64 reference math. Plain code with no library, so no tested library computes its own
//! expected values. Vectors are x, y, z; quaternions w, x, y, z; matrices row-major.

/// `a × b`.
pub fn cross(a: &[f64], b: &[f64]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `√(Σ vᵢ²)`.
pub fn norm(vector: &[f64]) -> f64 {
    vector.iter().map(|value| value * value).sum::<f64>().sqrt()
}

/// `v / ‖v‖`.
pub fn normalize(vector: &[f64]) -> Vec<f64> {
    let length = norm(vector);
    vector.iter().map(|value| value / length).collect()
}

/// The Hamilton product: `(w₁w₂ − v₁·v₂, w₁v₂ + w₂v₁ + v₁ × v₂)`.
pub fn quaternion_product(left: &[f64], right: &[f64]) -> [f64; 4] {
    let (left_w, left_v) = (left[0], &left[1..]);
    let (right_w, right_v) = (right[0], &right[1..]);
    let dot = left_v[0] * right_v[0] + left_v[1] * right_v[1] + left_v[2] * right_v[2];
    let cross = cross(left_v, right_v);
    [
        left_w * right_w - dot,
        left_w * right_v[0] + right_w * left_v[0] + cross[0],
        left_w * right_v[1] + right_w * left_v[1] + cross[1],
        left_w * right_v[2] + right_w * left_v[2] + cross[2],
    ]
}

/// `v' = v + 2w(u × v) + 2u × (u × v)`, with `u` = (x, y, z) of a unit quaternion.
pub fn rotate_vector(quaternion: &[f64], vector: &[f64]) -> [f64; 3] {
    let (w, u) = (quaternion[0], &quaternion[1..]);
    let u_cross_v = cross(u, vector);
    let u_cross_u_cross_v = cross(u, &u_cross_v);
    [
        vector[0] + 2.0 * w * u_cross_v[0] + 2.0 * u_cross_u_cross_v[0],
        vector[1] + 2.0 * w * u_cross_v[1] + 2.0 * u_cross_u_cross_v[1],
        vector[2] + 2.0 * w * u_cross_v[2] + 2.0 * u_cross_u_cross_v[2],
    ]
}

/// The rotation matrix of a unit quaternion, row-major.
pub fn quaternion_to_matrix(quaternion: &[f64]) -> [f64; 9] {
    let [w, x, y, z] = [quaternion[0], quaternion[1], quaternion[2], quaternion[3]];
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y - w * z),
        2.0 * (x * z + w * y),
        2.0 * (x * y + w * z),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z - w * x),
        2.0 * (x * z - w * y),
        2.0 * (y * z + w * x),
        1.0 - 2.0 * (x * x + y * y),
    ]
}

/// `A B` of two `size × size` matrices.
pub fn matrix_product(size: usize, left: &[f64], right: &[f64]) -> Vec<f64> {
    let mut product = vec![0.0; size * size];
    for row in 0..size {
        for column in 0..size {
            product[row * size + column] = (0..size)
                .map(|inner| left[row * size + inner] * right[inner * size + column])
                .sum();
        }
    }
    product
}

/// `A⁻¹` by Gauss-Jordan with partial pivots. `None` for a zero pivot.
pub fn inverse(size: usize, matrix: &[f64]) -> Option<Vec<f64>> {
    let mut left = matrix.to_vec();
    let mut right = vec![0.0; size * size];
    for index in 0..size {
        right[index * size + index] = 1.0;
    }
    for column in 0..size {
        let pivot_row = (column..size)
            .max_by(|&a, &b| {
                left[a * size + column]
                    .abs()
                    .total_cmp(&left[b * size + column].abs())
            })
            .unwrap_or(column);
        if left[pivot_row * size + column] == 0.0 {
            return None;
        }
        for inner in 0..size {
            left.swap(column * size + inner, pivot_row * size + inner);
            right.swap(column * size + inner, pivot_row * size + inner);
        }
        let pivot = left[column * size + column];
        for inner in 0..size {
            left[column * size + inner] /= pivot;
            right[column * size + inner] /= pivot;
        }
        for row in 0..size {
            if row == column {
                continue;
            }
            let factor = left[row * size + column];
            for inner in 0..size {
                left[row * size + inner] -= factor * left[column * size + inner];
                right[row * size + inner] -= factor * right[column * size + inner];
            }
        }
    }
    Some(right)
}

/// `‖A‖₁`: the largest column sum of `|aᵢⱼ|`.
fn norm_one(size: usize, matrix: &[f64]) -> f64 {
    (0..size)
        .map(|column| (0..size).map(|row| matrix[row * size + column].abs()).sum())
        .fold(0.0, f64::max)
}

/// `κ₁ = ‖A‖₁ ‖A⁻¹‖₁`, infinite for a singular matrix.
pub fn condition_number_one(size: usize, matrix: &[f64]) -> f64 {
    match inverse(size, matrix) {
        Some(inverse) => norm_one(size, matrix) * norm_one(size, &inverse),
        None => f64::INFINITY,
    }
}

/// `y = A x` of a `size × size` matrix.
pub fn matrix_vector_product(size: usize, matrix: &[f64], vector: &[f64]) -> Vec<f64> {
    (0..size)
        .map(|row| {
            (0..size)
                .map(|column| matrix[row * size + column] * vector[column])
                .sum()
        })
        .collect()
}

/// `(sin((1−t)θ) q₁ + sin(tθ) q₂) / sin θ` with `θ = acos(q₁·q₂)`. The caller keeps `q₁·q₂` in
/// [0, 0.99].
pub fn slerp(start: &[f64], end: &[f64], fraction: f64) -> [f64; 4] {
    let dot: f64 = start.iter().zip(end).map(|(a, b)| a * b).sum();
    let angle = dot.acos();
    let start_weight = ((1.0 - fraction) * angle).sin() / angle.sin();
    let end_weight = (fraction * angle).sin() / angle.sin();
    core::array::from_fn(|index| start_weight * start[index] + end_weight * end[index])
}

/// `X[k] = Σ x[n] e^(−2πi k n / N)`, with the angle reduced as `2π ((k n) mod N) / N`. Points
/// are (re, im).
pub fn discrete_fourier_transform(signal: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let length = signal.len();
    (0..length)
        .map(|bin| {
            signal
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(sum_re, sum_im), (index, &(re, im))| {
                    let angle = 2.0 * core::f64::consts::PI * ((bin * index) % length) as f64
                        / length as f64;
                    let (sin, cos) = angle.sin_cos();
                    (sum_re + re * cos + im * sin, sum_im + im * cos - re * sin)
                })
        })
        .collect()
}
