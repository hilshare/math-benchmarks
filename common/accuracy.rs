//! The error of a check: the outputs of a task against the f64 expected values from `generator/`.
//! The task writes into `Floats` or `Integers`, and `Accuracy` reads them after the clock stops.

#![allow(dead_code)]

use core::cell::UnsafeCell;
use core::fmt::{Display, Formatter};

/// One f32 ULP at 1.0: 2⁻²³.
pub const EPSILON: f64 = 1.0 / 8_388_608.0;
/// One Q16.16 LSB is 1 / 65536.
pub const Q16_ONE: f64 = 65_536.0;

pub const EMPTY_LOOP_GUARD_ULPS: f64 = 0.0;
pub const SCALAR_GUARD_ULPS: f64 = 2_097_152.0; // 2²¹
pub const GEOMETRY_GUARD_EPSILONS: f64 = 2_097_152.0; // 2²¹
pub const LINEAR_ALGEBRA_GUARD_EPSILONS: f64 = 65_536.0; // 2¹⁶
pub const FFT_GUARD_EPSILONS: f64 = 65_536.0; // 2¹⁶
pub const FIXED_POINT_GUARD_LSB: f64 = 64.0;

/// A static f32 buffer. A Tock process has one thread.
pub struct Floats<const LENGTH: usize>(UnsafeCell<[f32; LENGTH]>);

// SAFETY: a Tock process has one thread.
unsafe impl<const LENGTH: usize> Sync for Floats<LENGTH> {}

impl<const LENGTH: usize> Floats<LENGTH> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(UnsafeCell::new([0.0; LENGTH]))
    }

    /// # Safety
    /// No other reference to the buffer may be live.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get(&self) -> &mut [f32; LENGTH] {
        // SAFETY: the caller holds no other reference.
        unsafe { &mut *self.0.get() }
    }

    pub fn pointer(&self) -> *const f32 {
        self.0.get().cast()
    }
}

/// A static Q16.16 buffer, as `i32` bits. Same API as `Floats`.
pub struct Integers<const LENGTH: usize>(UnsafeCell<[i32; LENGTH]>);

// SAFETY: a Tock process has one thread.
unsafe impl<const LENGTH: usize> Sync for Integers<LENGTH> {}

impl<const LENGTH: usize> Integers<LENGTH> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(UnsafeCell::new([0; LENGTH]))
    }

    /// # Safety
    /// No other reference to the buffer may be live.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get(&self) -> &mut [i32; LENGTH] {
        // SAFETY: the caller holds no other reference.
        unsafe { &mut *self.0.get() }
    }

    pub fn pointer(&self) -> *const i32 {
        self.0.get().cast()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Metric {
    /// `max |v − e| / ulp(e)`.
    Ulp,
    /// For each call, `max |v − e| / scale / EPSILON`; the largest over the calls.
    Normwise,
    /// `Normwise` with the better of `v` and `−v`, as `q` and `−q` are one rotation.
    NormwiseSignFree,
    /// `max |v − e| × 65536`.
    FixedPointLsb,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Layout {
    /// The outputs are in the canonical layout.
    Same,
    /// A real spectrum of 256 points as 256 floats: DC, Nyquist, then (re, im) of bins 1 to 127.
    PackedSpectrum,
}

#[derive(Clone, Copy)]
pub struct Task {
    /// Canonical, call after call.
    pub expected: &'static [f64],
    /// One for each call; empty for `Ulp` and `FixedPointLsb`.
    pub scales: &'static [f64],
    /// Canonical values of one call.
    pub values_per_call: usize,
    pub metric: Metric,
    pub guard: f64,
}

#[derive(Clone, Copy)]
enum Outputs {
    Floats(*const f32),
    Integers(*const i32),
    Guard,
}

#[derive(Clone, Copy)]
pub struct Accuracy {
    task: Task,
    outputs: Outputs,
    layout: Layout,
}

impl Task {
    /// The `expected` argument of a check: prints the guard.
    pub fn guard_answer(self) -> Accuracy {
        Accuracy {
            task: self,
            outputs: Outputs::Guard,
            layout: Layout::Same,
        }
    }

    pub fn floats(self, outputs: *const f32, layout: Layout) -> Accuracy {
        Accuracy {
            task: self,
            outputs: Outputs::Floats(outputs),
            layout,
        }
    }

    pub fn integers(self, outputs: *const i32) -> Accuracy {
        Accuracy {
            task: self,
            outputs: Outputs::Integers(outputs),
            layout: Layout::Same,
        }
    }
}

/// `2^(max(E, −126) − 23)`, with `E` the unbiased exponent of `value`, so `ulp(0) = 2⁻¹⁴⁹`.
fn ulp(value: f64) -> f64 {
    let exponent = ((value.to_bits() >> 52) & 0x7FF) as i64 - 1023;
    let power = exponent.max(-126) - 23;
    f64::from_bits(((power + 1023) as u64) << 52)
}

impl Accuracy {
    /// The output at canonical index `index`, as f64.
    fn value(&self, index: usize) -> f64 {
        match self.outputs {
            // SAFETY: the task wrote the outputs of every canonical index to this buffer.
            Outputs::Integers(outputs) => f64::from(unsafe { *outputs.add(index) }) / Q16_ONE,
            Outputs::Floats(outputs) => {
                let raw = match self.layout {
                    Layout::Same => Some(index),
                    Layout::PackedSpectrum => {
                        let (call, offset) = (index / 258, index % 258);
                        let (bin, part) = (offset / 2, offset % 2);
                        let base = 256 * call;
                        match (bin, part) {
                            (0, 0) => Some(base),
                            (128, 0) => Some(base + 1),
                            (0 | 128, _) => None,
                            _ => Some(base + 2 * bin + part),
                        }
                    }
                };
                // SAFETY: the task wrote every raw index of its layout.
                raw.map_or(0.0, |raw| f64::from(unsafe { *outputs.add(raw) }))
            }
            Outputs::Guard => 0.0,
        }
    }

    /// NaN if any output is NaN.
    pub fn error(&self) -> f64 {
        let task = &self.task;
        if let Outputs::Guard = self.outputs {
            return task.guard;
        }
        let mut largest = 0.0;
        match task.metric {
            Metric::Ulp | Metric::FixedPointLsb => {
                for (index, &expected) in task.expected.iter().enumerate() {
                    let difference = (self.value(index) - expected).abs();
                    let error = if task.metric == Metric::Ulp {
                        difference / ulp(expected)
                    } else {
                        difference * Q16_ONE
                    };
                    if error.is_nan() {
                        return f64::NAN;
                    }
                    if error > largest {
                        largest = error;
                    }
                }
            }
            Metric::Normwise | Metric::NormwiseSignFree => {
                let per_call = task.values_per_call;
                for (call, &scale) in task.scales.iter().enumerate() {
                    let (mut same, mut negated) = (0.0, 0.0);
                    for index in call * per_call..(call + 1) * per_call {
                        let (value, expected) = (self.value(index), task.expected[index]);
                        let difference = (value - expected).abs();
                        let negated_difference = (-value - expected).abs();
                        if difference.is_nan() {
                            return f64::NAN;
                        }
                        if difference > same {
                            same = difference;
                        }
                        if negated_difference > negated {
                            negated = negated_difference;
                        }
                    }
                    let difference = if task.metric == Metric::NormwiseSignFree && negated < same {
                        negated
                    } else {
                        same
                    };
                    let error = difference / scale / EPSILON;
                    if error > largest {
                        largest = error;
                    }
                }
            }
        }
        largest
    }
}

/// `answer == expected` passes if the error of the answer is within the guard of `expected`.
impl PartialEq for Accuracy {
    fn eq(&self, expected: &Self) -> bool {
        self.error() <= expected.task.guard
    }
}

/// The error, or the guard for `guard_answer`, with two decimals.
impl Display for Accuracy {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{:.2}", self.error())
    }
}
