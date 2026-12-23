//! Writes `rust/<category>/src/inputs.rs` and `cpp/<category>/inputs.h` for the five categories:
//! the inputs of every check and their f64 expected values. The output is the same on every run.

mod random;
mod reference;
mod tasks;
mod write;

#[cfg(test)]
#[path = "../../common/accuracy.rs"]
mod accuracy;

use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for category in tasks::all() {
        let folder = category.folder();
        let rust_path = root.join("rust").join(&folder).join("src");
        let cpp_path = root.join("cpp").join(&folder);
        fs::create_dir_all(&rust_path)?;
        fs::create_dir_all(&cpp_path)?;
        for (path, text) in [
            (rust_path.join("inputs.rs"), write::rust(&category)),
            (cpp_path.join("inputs.h"), write::cpp(&category)),
        ] {
            fs::write(&path, text)?;
            println!("wrote {}", path.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::accuracy::{Layout, Metric, Task};
    use crate::random::Random;
    use crate::reference;
    use crate::tasks::{self, Values};

    fn task(
        expected: &'static [f64],
        scales: &'static [f64],
        per_call: usize,
        metric: Metric,
    ) -> Task {
        Task {
            expected,
            scales,
            values_per_call: per_call,
            metric,
            guard: 1.0,
        }
    }

    #[test]
    fn ulp_of_rounded_and_next_values() {
        static EXPECTED: [f64; 3] = [1.0, 0.1, -3.7];
        let rounded = EXPECTED.map(|value| value as f32);
        let accuracy = task(&EXPECTED, &[], 1, Metric::Ulp).floats(rounded.as_ptr(), Layout::Same);
        assert!(accuracy.error() <= 0.5);
        static ONE: [f64; 1] = [1.0];
        let next = [f32::from_bits(1.0f32.to_bits() + 1)];
        let accuracy = task(&ONE, &[], 1, Metric::Ulp).floats(next.as_ptr(), Layout::Same);
        assert_eq!(accuracy.error(), 1.0);
    }

    #[test]
    fn negated_quaternion_has_no_error() {
        static EXPECTED: [f64; 4] = [0.5, -0.5, 0.5, 0.5];
        static SCALES: [f64; 1] = [0.5];
        let outputs = [-0.5f32, 0.5, -0.5, -0.5];
        let accuracy = task(&EXPECTED, &SCALES, 4, Metric::NormwiseSignFree)
            .floats(outputs.as_ptr(), Layout::Same);
        assert_eq!(accuracy.error(), 0.0);
    }

    #[test]
    fn packed_spectrum_map() {
        static EXPECTED: [f64; 258] = {
            let mut expected = [0.0; 258];
            expected[0] = 1.0;
            expected[256] = 2.0;
            expected[2] = 3.0;
            expected[3] = 4.0;
            expected
        };
        static SCALES: [f64; 1] = [1.0];
        let mut raw = [0.0f32; 256];
        raw[..4].copy_from_slice(&[1.0, 2.0, 3.0, 4.0]);
        let accuracy = task(&EXPECTED, &SCALES, 258, Metric::Normwise)
            .floats(raw.as_ptr(), Layout::PackedSpectrum);
        assert_eq!(accuracy.error(), 0.0);
    }

    #[test]
    fn fixed_point_lsb() {
        static EXPECTED: [f64; 1] = [1.0];
        let outputs = [65_537i32];
        let accuracy = task(&EXPECTED, &[], 1, Metric::FixedPointLsb).integers(outputs.as_ptr());
        assert_eq!(accuracy.error(), 1.0);
    }

    #[test]
    fn nan_fails() {
        static EXPECTED: [f64; 2] = [1.0, 2.0];
        let outputs = [1.0f32, f32::NAN];
        let ulp_task = task(&EXPECTED, &[], 1, Metric::Ulp);
        let accuracy = ulp_task.floats(outputs.as_ptr(), Layout::Same);
        assert!(accuracy.error().is_nan());
        assert!(accuracy != ulp_task.guard_answer());
        assert_eq!(format!("{accuracy}"), "NaN");
    }

    fn doubles(name: &str) -> Vec<f64> {
        for category in tasks::all() {
            for array in category.arrays {
                if array.name == name {
                    if let Values::Double(values) = array.values {
                        return values;
                    }
                }
            }
        }
        panic!("no f64 array {name}");
    }

    fn singles(name: &str) -> Vec<f64> {
        for category in tasks::all() {
            for array in category.arrays {
                if array.name == name {
                    if let Values::Single(values) = array.values {
                        return values.iter().map(|&value| f64::from(value)).collect();
                    }
                }
            }
        }
        panic!("no f32 array {name}");
    }

    #[test]
    fn rounded_scalar_expected_values_are_within_half_an_ulp() {
        for name in ["sqrt", "sin", "cos", "atan2", "exp", "ln"] {
            let expected: &'static [f64] = doubles(&format!("{name}_expected")).leak();
            let rounded: Vec<f32> = expected.iter().map(|&value| value as f32).collect();
            let accuracy =
                task(expected, &[], 1, Metric::Ulp).floats(rounded.as_ptr(), Layout::Same);
            assert!(accuracy.error() <= 0.5, "{name}: {}", accuracy.error());
        }
    }

    #[test]
    fn inverses_are_inverses_and_well_conditioned() {
        for (name, size) in [("inverse_3x3", 3), ("inverse_9x9", 9)] {
            let matrices = singles(&format!("{name}_inputs"));
            let inverses = doubles(&format!("{name}_expected"));
            let area = size * size;
            for (matrix, inverse) in matrices.chunks(area).zip(inverses.chunks(area)) {
                assert!(reference::condition_number_one(size, matrix) <= 100.0);
                let product = reference::matrix_product(size, matrix, inverse);
                for row in 0..size {
                    for column in 0..size {
                        let identity = if row == column { 1.0 } else { 0.0 };
                        assert!((product[row * size + column] - identity).abs() < 1e-12);
                    }
                }
            }
        }
        for matrix in singles("cholesky_solve_9x9_matrices").chunks(81) {
            assert!(reference::condition_number_one(9, matrix) <= 100.0);
        }
    }

    #[test]
    fn transform_of_a_cosine() {
        let signal: Vec<(f64, f64)> = (0..256)
            .map(|index| {
                let angle = 2.0 * core::f64::consts::PI * (5 * index) as f64 / 256.0;
                (angle.cos(), 0.0)
            })
            .collect();
        let spectrum = reference::discrete_fourier_transform(&signal);
        for (bin, &(re, im)) in spectrum.iter().enumerate() {
            let expected = if bin == 5 || bin == 251 { 128.0 } else { 0.0 };
            assert!((re - expected).abs() < 1e-9 && im.abs() < 1e-9, "bin {bin}");
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        assert_eq!(
            Random::for_task("sin").next(),
            Random::for_task("sin").next()
        );
    }
}
