//! The fixed-point checks: Q16.16 multiply, divide, a 16-term dot product and sqrt with `fixed`,
//! each against plain `f32` (with `libm` for sqrt), 32 calls each. The error is in Q16.16 LSBs
//! (2⁻¹⁶) against the f64 answer.

#![no_main]
#![no_std]

#[path = "../../../common/accuracy.rs"]
mod accuracy;
mod allocator;
#[rustfmt::skip]
mod inputs;

use core::fmt::Write;

use accuracy::{
    Floats, Integers, Layout, Metric, Task, EMPTY_LOOP_GUARD_ULPS, FIXED_POINT_GUARD_LSB,
};
use fixed::types::I16F16;
use hilshare_run::Run;
use libtock::console::Console;
use libtock::runtime::set_main;

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const WORK_LENGTH: usize = 1024;
const OUTPUT_LENGTH: usize = 32;
static WORK_FIXED: Integers<WORK_LENGTH> = Integers::new();
static WORK_FLOATS: Floats<WORK_LENGTH> = Floats::new();
static OUTPUT_FIXED: Integers<OUTPUT_LENGTH> = Integers::new();
static OUTPUT_FLOATS: Floats<OUTPUT_LENGTH> = Floats::new();

/// The values of a dot product call.
const DOT_PRODUCT_LENGTH: usize = 16;

/// Copies the Q16.16 bits of `left` and then `right` to the start of `WORK_FIXED`, off the clock.
fn load_fixed(left: &[i32], right: &[i32]) {
    // SAFETY: the setup and the task use WORK_FIXED one at a time.
    let work = unsafe { WORK_FIXED.get() };
    work[..left.len()].copy_from_slice(left);
    work[left.len()..left.len() + right.len()].copy_from_slice(right);
}

/// Converts `left` and then `right` to f32 at the start of `WORK_FLOATS`, off the clock:
/// `bits / 65536`, exact while |value| < 256.
fn load_floats(left: &[i32], right: &[i32]) {
    // SAFETY: the setup and the task use WORK_FLOATS one at a time.
    let work = unsafe { WORK_FLOATS.get() };
    for (work, &bits) in work.iter_mut().zip(left.iter().chain(right)) {
        *work = bits as f32 / 65536.0;
    }
}

/// One output for each call, `max |v − e| × 65536`.
const fn lsb_task(expected: &'static [f64]) -> Task {
    Task {
        expected,
        scales: &[],
        values_per_call: 1,
        metric: Metric::FixedPointLsb,
        guard: FIXED_POINT_GUARD_LSB,
    }
}

/// Times `function(left[i], right[i])` in Q16.16, one call for each pair.
fn binary_fixed_check<Output: Write>(
    run: &mut Run<Output>,
    name: &str,
    left: &'static [i32],
    right: &'static [i32],
    task: Task,
    function: impl Fn(I16F16, I16F16) -> I16F16,
) {
    run.check(name)
        .setup(|| load_fixed(left, right))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FIXED and OUTPUT_FIXED one at a time.
            let (work, output) = unsafe { (WORK_FIXED.get(), OUTPUT_FIXED.get()) };
            let (left, right) = work.split_at(inputs::CALL_COUNT);
            for ((output, &left), &right) in output.iter_mut().zip(left).zip(right) {
                *output = function(I16F16::from_bits(left), I16F16::from_bits(right)).to_bits();
            }
            task.integers(OUTPUT_FIXED.pointer())
        });
}

/// Times `function(left[i], right[i])` in f32, one call for each pair.
fn binary_f32_check<Output: Write>(
    run: &mut Run<Output>,
    name: &str,
    left: &'static [i32],
    right: &'static [i32],
    task: Task,
    function: impl Fn(f32, f32) -> f32,
) {
    run.check(name)
        .setup(|| load_floats(left, right))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FLOATS and OUTPUT_FLOATS one at a time.
            let (work, output) = unsafe { (WORK_FLOATS.get(), OUTPUT_FLOATS.get()) };
            let (left, right) = work.split_at(inputs::CALL_COUNT);
            for ((output, &left), &right) in output.iter_mut().zip(left).zip(right) {
                *output = function(left, right);
            }
            task.floats(OUTPUT_FLOATS.pointer(), Layout::Same)
        });
}

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    let empty_loop = Task {
        expected: &inputs::EMPTY_LOOP_EXPECTED,
        scales: &[],
        values_per_call: 1,
        metric: Metric::Ulp,
        guard: EMPTY_LOOP_GUARD_ULPS,
    };
    run.check("empty_loop")
        .setup(|| {
            // SAFETY: the setup and the task use WORK_FLOATS one at a time.
            let work = unsafe { WORK_FLOATS.get() };
            work[..inputs::CALL_COUNT].copy_from_slice(&inputs::EMPTY_LOOP_INPUTS);
        })
        .expect(empty_loop.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FLOATS and OUTPUT_FLOATS one at a time.
            let (work, output) = unsafe { (WORK_FLOATS.get(), OUTPUT_FLOATS.get()) };
            output.copy_from_slice(&work[..inputs::CALL_COUNT]);
            empty_loop.floats(OUTPUT_FLOATS.pointer(), Layout::Same)
        });

    let multiply = lsb_task(&inputs::MULTIPLY_EXPECTED);
    let (left, right) = (&inputs::MULTIPLY_LEFT, &inputs::MULTIPLY_RIGHT);
    binary_fixed_check(&mut run, "multiply_fixed", left, right, multiply, |a, b| {
        a * b
    });
    binary_f32_check(&mut run, "multiply_f32", left, right, multiply, |a, b| {
        a * b
    });

    let divide = lsb_task(&inputs::DIVIDE_EXPECTED);
    let (left, right) = (&inputs::DIVIDE_DIVIDENDS, &inputs::DIVIDE_DIVISORS);
    binary_fixed_check(&mut run, "divide_fixed", left, right, divide, |a, b| a / b);
    binary_f32_check(&mut run, "divide_f32", left, right, divide, |a, b| a / b);

    // Each call is `Σ leftᵢ × rightᵢ` over 16 terms, a plain `*` and `+` in order.
    let dot_product = lsb_task(&inputs::DOT_PRODUCT_16_EXPECTED);
    let (left, right) = (&inputs::DOT_PRODUCT_16_LEFT, &inputs::DOT_PRODUCT_16_RIGHT);
    run.check("dot_product_16_fixed")
        .setup(|| load_fixed(left, right))
        .expect(dot_product.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FIXED and OUTPUT_FIXED one at a time.
            let (work, output) = unsafe { (WORK_FIXED.get(), OUTPUT_FIXED.get()) };
            let (left, right) = work.split_at(left.len());
            let calls = left
                .chunks_exact(DOT_PRODUCT_LENGTH)
                .zip(right.chunks_exact(DOT_PRODUCT_LENGTH));
            for (output, (left, right)) in output.iter_mut().zip(calls) {
                let mut sum = I16F16::ZERO;
                for (&left, &right) in left.iter().zip(right) {
                    sum += I16F16::from_bits(left) * I16F16::from_bits(right);
                }
                *output = sum.to_bits();
            }
            dot_product.integers(OUTPUT_FIXED.pointer())
        });
    run.check("dot_product_16_f32")
        .setup(|| load_floats(left, right))
        .expect(dot_product.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FLOATS and OUTPUT_FLOATS one at a time.
            let (work, output) = unsafe { (WORK_FLOATS.get(), OUTPUT_FLOATS.get()) };
            let (left, right) = work.split_at(left.len());
            let calls = left
                .chunks_exact(DOT_PRODUCT_LENGTH)
                .zip(right.chunks_exact(DOT_PRODUCT_LENGTH));
            for (output, (left, right)) in output.iter_mut().zip(calls) {
                let mut sum = 0.0;
                for (&left, &right) in left.iter().zip(right) {
                    sum += left * right;
                }
                *output = sum;
            }
            dot_product.floats(OUTPUT_FLOATS.pointer(), Layout::Same)
        });

    let sqrt = lsb_task(&inputs::SQRT_EXPECTED);
    run.check("sqrt_fixed")
        .setup(|| load_fixed(&inputs::SQRT_INPUTS, &[]))
        .expect(sqrt.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FIXED and OUTPUT_FIXED one at a time.
            let (work, output) = unsafe { (WORK_FIXED.get(), OUTPUT_FIXED.get()) };
            for (output, &input) in output.iter_mut().zip(&work[..inputs::CALL_COUNT]) {
                *output = I16F16::from_bits(input).sqrt().to_bits();
            }
            sqrt.integers(OUTPUT_FIXED.pointer())
        });
    run.check("sqrt_f32")
        .setup(|| load_floats(&inputs::SQRT_INPUTS, &[]))
        .expect(sqrt.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK_FLOATS and OUTPUT_FLOATS one at a time.
            let (work, output) = unsafe { (WORK_FLOATS.get(), OUTPUT_FLOATS.get()) };
            for (output, &input) in output.iter_mut().zip(&work[..inputs::CALL_COUNT]) {
                *output = libm::sqrtf(input);
            }
            sqrt.floats(OUTPUT_FLOATS.pointer(), Layout::Same)
        });
    run.finish();
}
