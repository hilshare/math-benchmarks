//! The inputs and the expected values of each category. Each input is drawn in f64 and rounded
//! to f32 (or to Q16.16), and the reference works on the rounded value, widened to f64.

use crate::random::Random;
use crate::reference;

use core::f64::consts::PI;

pub struct Category {
    /// As in the first line of the inputs file: `linear algebra`, `FFT`.
    pub name: &'static str,
    pub call_count: usize,
    pub arrays: Vec<Array>,
}

pub struct Array {
    pub name: String,
    pub values: Values,
}

pub enum Values {
    Single(Vec<f32>),
    Double(Vec<f64>),
    Fixed(Vec<i32>),
}

impl Category {
    /// The folder of the category's apps: `linear-algebra`, `fft`.
    pub fn folder(&self) -> String {
        self.name.to_lowercase().replace(' ', "-")
    }
}

/// The calls of `empty_loop`, the same in every app.
const EMPTY_LOOP_CALL_COUNT: usize = 32;
/// A drawn input whose expected output is nearer zero than this is drawn again, so a ULP error
/// stays a fair figure: 2⁻⁴.
const NEAR_ZERO: f64 = 0.0625;
/// The largest `κ₁` of a matrix to invert or to solve.
const CONDITION_NUMBER_LIMIT: f64 = 100.0;
/// One Q16.16 LSB is 1 / 65536.
const Q16_ONE: f64 = 65_536.0;
const FFT_LENGTH: usize = 256;

/// One call: its rounded inputs, one list for each input array, its expected values, and its
/// scale.
struct Call {
    inputs: Vec<Vec<f64>>,
    expected: Vec<f64>,
    scale: f64,
}

/// How a task stores its inputs, and whether it has scales.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// f32 inputs, no scales.
    Scalar,
    /// f32 inputs, one scale for each call.
    Scaled,
    /// Q16.16 inputs, no scales.
    Fixed,
}

fn round_f32(value: f64) -> f64 {
    f64::from(value as f32)
}

fn round_q16(value: f64) -> f64 {
    (value * Q16_ONE).round() / Q16_ONE
}

fn largest_magnitude(values: &[f64]) -> f64 {
    values
        .iter()
        .fold(0.0, |largest, value| value.abs().max(largest))
}

fn singles(values: &[f64]) -> Values {
    Values::Single(values.iter().map(|&value| value as f32).collect())
}

/// A rounded random unit vector of `length` components; a draw with a norm below 0.1 is drawn
/// again.
fn unit(random: &mut Random, length: usize) -> Vec<f64> {
    loop {
        let vector: Vec<f64> = (0..length).map(|_| random.uniform(-1.0, 1.0)).collect();
        let norm = reference::norm(&vector);
        if norm >= 0.1 {
            return vector.iter().map(|value| round_f32(value / norm)).collect();
        }
    }
}

/// `count` rounded values from `uniform(low, high)`.
fn uniform_values(random: &mut Random, count: usize, low: f64, high: f64) -> Vec<f64> {
    (0..count)
        .map(|_| round_f32(random.uniform(low, high)))
        .collect()
}

impl Category {
    fn new(name: &'static str, call_count: usize) -> Category {
        let mut random = Random::for_task("empty_loop");
        let inputs = uniform_values(&mut random, EMPTY_LOOP_CALL_COUNT, -1.0, 1.0);
        let arrays = vec![
            Array {
                name: "empty_loop_inputs".into(),
                values: singles(&inputs),
            },
            Array {
                name: "empty_loop_expected".into(),
                values: Values::Double(inputs),
            },
        ];
        Category {
            name,
            call_count,
            arrays,
        }
    }

    /// Draws `call_count` calls of task `name`, and adds the arrays `<name>_<suffix>` for each
    /// input suffix, `<name>_expected` and, for `Kind::Scaled`, `<name>_scales`. `draw` returns
    /// `None` to draw again.
    fn task(
        &mut self,
        name: &str,
        input_suffixes: &[&str],
        kind: Kind,
        mut draw: impl FnMut(&mut Random) -> Option<Call>,
    ) {
        let mut random = Random::for_task(name);
        let mut inputs = vec![Vec::new(); input_suffixes.len()];
        let mut expected = Vec::new();
        let mut scales = Vec::new();
        while scales.len() < self.call_count {
            let Some(call) = draw(&mut random) else {
                continue;
            };
            for (all, one) in inputs.iter_mut().zip(call.inputs) {
                all.extend(one);
            }
            expected.extend(call.expected);
            scales.push(call.scale);
        }
        for (suffix, values) in input_suffixes.iter().zip(inputs) {
            let values = if kind == Kind::Fixed {
                Values::Fixed(
                    values
                        .iter()
                        .map(|value| (value * Q16_ONE).round() as i32)
                        .collect(),
                )
            } else {
                singles(&values)
            };
            self.arrays.push(Array {
                name: format!("{name}_{suffix}"),
                values,
            });
        }
        self.arrays.push(Array {
            name: format!("{name}_expected"),
            values: Values::Double(expected),
        });
        if kind == Kind::Scaled {
            self.arrays.push(Array {
                name: format!("{name}_scales"),
                values: Values::Double(scales),
            });
        }
    }

    /// A scalar task of one input, drawn again when `|expected|` < 2⁻⁴ if `reject_near_zero`.
    fn scalar_task(
        &mut self,
        name: &str,
        reject_near_zero: bool,
        mut draw: impl FnMut(&mut Random) -> f64,
        function: impl Fn(f64) -> f64,
    ) {
        self.task(name, &["inputs"], Kind::Scalar, |random| {
            let input = round_f32(draw(random));
            let expected = function(input);
            if reject_near_zero && expected.abs() < NEAR_ZERO {
                return None;
            }
            Some(Call {
                inputs: vec![vec![input]],
                expected: vec![expected],
                scale: 0.0,
            })
        });
    }

    /// A scaled task: the scale of a call is its largest `|expected value|`.
    fn scaled_task(
        &mut self,
        name: &str,
        input_suffixes: &[&str],
        mut draw: impl FnMut(&mut Random) -> Option<(Vec<Vec<f64>>, Vec<f64>)>,
    ) {
        self.task(name, input_suffixes, Kind::Scaled, |random| {
            let (inputs, expected) = draw(random)?;
            Some(Call {
                inputs,
                scale: largest_magnitude(&expected),
                expected,
            })
        });
    }
}

pub fn scalar() -> Category {
    let mut category = Category::new("scalar", 32);
    category.scalar_task("sqrt", false, |random| random.uniform(0.0, 1e4), f64::sqrt);
    category.scalar_task("sin", true, |random| random.uniform(-PI, PI), f64::sin);
    category.scalar_task("cos", true, |random| random.uniform(-PI, PI), f64::cos);
    category.task("atan2", &["y", "x"], Kind::Scalar, |random| {
        let y = round_f32(random.uniform(-100.0, 100.0));
        let x = round_f32(random.uniform(-100.0, 100.0));
        let expected = y.atan2(x);
        (expected.abs() >= NEAR_ZERO).then(|| Call {
            inputs: vec![vec![y], vec![x]],
            expected: vec![expected],
            scale: 0.0,
        })
    });
    category.scalar_task("exp", false, |random| random.uniform(-10.0, 10.0), f64::exp);
    category.scalar_task(
        "ln",
        true,
        |random| 10f64.powf(random.uniform(-3.0, 3.0)),
        f64::ln,
    );
    category
}

pub fn geometry() -> Category {
    let mut category = Category::new("geometry", 32);
    category.scaled_task("cross", &["left", "right"], |random| {
        let (left, right) = (unit(random, 3), unit(random, 3));
        let expected = reference::cross(&left, &right).to_vec();
        (largest_magnitude(&expected) >= 0.1).then(|| (vec![left, right], expected))
    });
    category.scaled_task("normalize", &["inputs"], |random| {
        let direction = unit(random, 3);
        let length = random.uniform(0.1, 100.0);
        let vector: Vec<f64> = direction
            .iter()
            .map(|value| round_f32(value * length))
            .collect();
        let expected = reference::normalize(&vector);
        Some((vec![vector], expected))
    });
    category.scaled_task("quaternion_product", &["left", "right"], |random| {
        let (left, right) = (unit(random, 4), unit(random, 4));
        let expected = reference::quaternion_product(&left, &right).to_vec();
        Some((vec![left, right], expected))
    });
    category.scaled_task("rotate_vector", &["quaternions", "vectors"], |random| {
        let (quaternion, vector) = (unit(random, 4), unit(random, 3));
        let expected = reference::rotate_vector(&quaternion, &vector).to_vec();
        Some((vec![quaternion, vector], expected))
    });
    category.scaled_task("quaternion_to_matrix", &["inputs"], |random| {
        let quaternion = unit(random, 4);
        let expected = reference::quaternion_to_matrix(&quaternion).to_vec();
        Some((vec![quaternion], expected))
    });
    category.scaled_task("product_3x3", &["left", "right"], |random| {
        let left = uniform_values(random, 9, -1.0, 1.0);
        let right = uniform_values(random, 9, -1.0, 1.0);
        let expected = reference::matrix_product(3, &left, &right);
        Some((vec![left, right], expected))
    });
    category.scaled_task("inverse_3x3", &["inputs"], |random| {
        well_conditioned_inverse(random, 3)
    });
    category.scaled_task("slerp", &["start", "end", "fractions"], |random| {
        let start = unit(random, 4);
        let mut end = unit(random, 4);
        let dot: f64 = start.iter().zip(&end).map(|(a, b)| a * b).sum();
        if dot < 0.0 {
            end.iter_mut().for_each(|value| *value = -*value);
        }
        if dot.abs() > 0.99 {
            return None;
        }
        let fraction = round_f32(random.uniform(0.0, 1.0));
        let expected = reference::slerp(&start, &end, fraction).to_vec();
        Some((vec![start, end, vec![fraction]], expected))
    });
    category
}

/// A `size × size` matrix with entries in [−1, 1] and `κ₁ ≤ 100`, and its inverse.
fn well_conditioned_inverse(random: &mut Random, size: usize) -> Option<(Vec<Vec<f64>>, Vec<f64>)> {
    let matrix = uniform_values(random, size * size, -1.0, 1.0);
    if reference::condition_number_one(size, &matrix) > CONDITION_NUMBER_LIMIT {
        return None;
    }
    let expected = reference::inverse(size, &matrix)?;
    Some((vec![matrix], expected))
}

pub fn linear_algebra() -> Category {
    let mut category = Category::new("linear algebra", 8);
    category.scaled_task("product_9x9", &["left", "right"], |random| {
        let left = uniform_values(random, 81, -1.0, 1.0);
        let right = uniform_values(random, 81, -1.0, 1.0);
        let expected = reference::matrix_product(9, &left, &right);
        Some((vec![left, right], expected))
    });
    category.scaled_task("inverse_9x9", &["inputs"], |random| {
        well_conditioned_inverse(random, 9)
    });
    category.scaled_task(
        "cholesky_solve_9x9",
        &["matrices", "right_sides"],
        |random| {
            // A = BᵀB + I is symmetric positive definite.
            let factor: Vec<f64> = (0..81).map(|_| random.uniform(-1.0, 1.0)).collect();
            let mut matrix = vec![0.0; 81];
            for row in 0..9 {
                for column in 0..9 {
                    let sum: f64 = (0..9)
                        .map(|inner| factor[inner * 9 + row] * factor[inner * 9 + column])
                        .sum();
                    let identity = if row == column { 1.0 } else { 0.0 };
                    matrix[row * 9 + column] = round_f32(sum + identity);
                }
            }
            if reference::condition_number_one(9, &matrix) > CONDITION_NUMBER_LIMIT {
                return None;
            }
            let right_side = uniform_values(random, 9, -1.0, 1.0);
            let inverse = reference::inverse(9, &matrix)?;
            let expected = reference::matrix_vector_product(9, &inverse, &right_side);
            Some((vec![matrix, right_side], expected))
        },
    );
    category.task(
        "dot_product_64",
        &["left", "right"],
        Kind::Scaled,
        |random| {
            let left = uniform_values(random, 64, -1.0, 1.0);
            let right = uniform_values(random, 64, -1.0, 1.0);
            let products = left.iter().zip(&right).map(|(a, b)| a * b);
            let expected = products.clone().sum();
            // The scale is Σ |aᵢ bᵢ|, the size of the rounding of each sum.
            let scale = products.map(f64::abs).sum();
            Some(Call {
                inputs: vec![left, right],
                expected: vec![expected],
                scale,
            })
        },
    );
    category
}

/// `0.5 sin(2π k₁ n / 256 + φ₁) + 0.3 sin(2π k₂ n / 256 + φ₂) + 0.2 (2u − 1)`: two tones in
/// noise, inside [−1, 1].
fn test_signal(random: &mut Random) -> Vec<f64> {
    let first_bin = 1.0 + random.uniform(0.0, 127.0).floor();
    let first_phase = random.uniform(0.0, 2.0 * PI);
    let second_bin = 1.0 + random.uniform(0.0, 127.0).floor();
    let second_phase = random.uniform(0.0, 2.0 * PI);
    (0..FFT_LENGTH)
        .map(|index| {
            let time = 2.0 * PI * index as f64 / FFT_LENGTH as f64;
            let noise = 2.0 * random.uniform(0.0, 1.0) - 1.0;
            round_f32(
                0.5 * (first_bin * time + first_phase).sin()
                    + 0.3 * (second_bin * time + second_phase).sin()
                    + 0.2 * noise,
            )
        })
        .collect()
}

pub fn fft() -> Category {
    let mut category = Category::new("FFT", 4);
    category.scaled_task("real_fft_256", &["inputs"], |random| {
        let signal = test_signal(random);
        let complex: Vec<(f64, f64)> = signal.iter().map(|&value| (value, 0.0)).collect();
        let spectrum = reference::discrete_fourier_transform(&complex);
        // Bins 0 to 128, each (re, im). The input is real, so bins 0 and 128 have im = 0.
        let mut expected = Vec::new();
        for (bin, &(re, im)) in spectrum.iter().enumerate().take(FFT_LENGTH / 2 + 1) {
            let im = if bin == 0 || bin == FFT_LENGTH / 2 {
                0.0
            } else {
                im
            };
            expected.extend([re, im]);
        }
        Some((vec![signal], expected))
    });
    category.scaled_task("complex_fft_256", &["inputs"], |random| {
        let real = test_signal(random);
        let imaginary = test_signal(random);
        let complex: Vec<(f64, f64)> = real.iter().copied().zip(imaginary).collect();
        let interleaved = complex.iter().flat_map(|&(re, im)| [re, im]).collect();
        let expected = reference::discrete_fourier_transform(&complex)
            .iter()
            .flat_map(|&(re, im)| [re, im])
            .collect();
        Some((vec![interleaved], expected))
    });
    category
}

/// A Q16.16 value from `uniform(low, high)`.
fn uniform_q16(random: &mut Random, low: f64, high: f64) -> f64 {
    round_q16(random.uniform(low, high))
}

pub fn fixed_point() -> Category {
    let mut category = Category::new("fixed point", 32);
    // Each expected value is the exact real result of the Q16.16 inputs.
    category.task("multiply", &["left", "right"], Kind::Fixed, |random| {
        let left = uniform_q16(random, -100.0, 100.0);
        let right = uniform_q16(random, -100.0, 100.0);
        Some(Call {
            inputs: vec![vec![left], vec![right]],
            expected: vec![left * right],
            scale: 0.0,
        })
    });
    category.task(
        "divide",
        &["dividends", "divisors"],
        Kind::Fixed,
        |random| {
            let dividend = uniform_q16(random, -100.0, 100.0);
            let magnitude = random.uniform(1.0, 100.0);
            let sign = if random.uniform(0.0, 1.0) < 0.5 {
                -1.0
            } else {
                1.0
            };
            let divisor = round_q16(sign * magnitude);
            Some(Call {
                inputs: vec![vec![dividend], vec![divisor]],
                expected: vec![dividend / divisor],
                scale: 0.0,
            })
        },
    );
    category.task(
        "dot_product_16",
        &["left", "right"],
        Kind::Fixed,
        |random| {
            let left: Vec<f64> = (0..16).map(|_| uniform_q16(random, -10.0, 10.0)).collect();
            let right: Vec<f64> = (0..16).map(|_| uniform_q16(random, -10.0, 10.0)).collect();
            let expected = left.iter().zip(&right).map(|(a, b)| a * b).sum();
            Some(Call {
                inputs: vec![left, right],
                expected: vec![expected],
                scale: 0.0,
            })
        },
    );
    category.task("sqrt", &["inputs"], Kind::Fixed, |random| {
        let input = uniform_q16(random, 0.0, 100.0);
        Some(Call {
            inputs: vec![vec![input]],
            expected: vec![input.sqrt()],
            scale: 0.0,
        })
    });
    category
}

pub fn all() -> [Category; 5] {
    [scalar(), geometry(), linear_algebra(), fft(), fixed_point()]
}
