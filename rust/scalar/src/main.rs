//! The scalar checks: sqrt, sin, cos, atan2, exp and ln with `libm` and `micromath`, 32 calls
//! each. The error is in ULPs against the f64 answer.

#![no_main]
#![no_std]

#[path = "../../../common/accuracy.rs"]
mod accuracy;
mod allocator;
#[rustfmt::skip]
mod inputs;

use core::fmt::Write;

use accuracy::{Floats, Layout, Metric, Task, EMPTY_LOOP_GUARD_ULPS, SCALAR_GUARD_ULPS};
use hilshare_run::Run;
use libtock::console::Console;
use libtock::runtime::set_main;
use micromath::F32Ext;

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const WORK_LENGTH: usize = 64;
const OUTPUT_LENGTH: usize = 32;
static WORK: Floats<WORK_LENGTH> = Floats::new();
static OUTPUT: Floats<OUTPUT_LENGTH> = Floats::new();

/// Copies `left` and then `right` to the start of `WORK`, off the clock.
fn load(left: &[f32], right: &[f32]) {
    // SAFETY: the setup and the task use WORK one at a time.
    let work = unsafe { WORK.get() };
    work[..left.len()].copy_from_slice(left);
    work[left.len()..left.len() + right.len()].copy_from_slice(right);
}

/// One call for each input: `y = function(x)`.
const fn ulp_task(expected: &'static [f64], guard: f64) -> Task {
    Task {
        expected,
        scales: &[],
        values_per_call: 1,
        metric: Metric::Ulp,
        guard,
    }
}

/// Times `function` on each value of `inputs`, one call for each.
fn unary_check<Output: Write>(
    run: &mut Run<Output>,
    name: &str,
    inputs: &'static [f32],
    task: Task,
    function: impl Fn(f32) -> f32,
) {
    run.check(name)
        .setup(|| load(inputs, &[]))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            for (output, &input) in output.iter_mut().zip(&work[..inputs.len()]) {
                *output = function(input);
            }
            task.floats(OUTPUT.pointer(), Layout::Same)
        });
}

/// Times `atan2(y, x)` on each pair of inputs.
fn atan2_check<Output: Write>(
    run: &mut Run<Output>,
    name: &str,
    function: impl Fn(f32, f32) -> f32,
) {
    let task = ulp_task(&inputs::ATAN2_EXPECTED, SCALAR_GUARD_ULPS);
    run.check(name)
        .setup(|| load(&inputs::ATAN2_Y, &inputs::ATAN2_X))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let (y, x) = work.split_at(inputs::CALL_COUNT);
            for ((output, &y), &x) in output.iter_mut().zip(y).zip(x) {
                *output = function(y, x);
            }
            task.floats(OUTPUT.pointer(), Layout::Same)
        });
}

fn main() {
    let Some(mut run) = hilshare_run::start!(Console::writer()) else {
        return;
    };
    let empty_loop = ulp_task(&inputs::EMPTY_LOOP_EXPECTED, EMPTY_LOOP_GUARD_ULPS);
    unary_check(
        &mut run,
        "empty_loop",
        &inputs::EMPTY_LOOP_INPUTS,
        empty_loop,
        |x| x,
    );

    let sqrt = ulp_task(&inputs::SQRT_EXPECTED, SCALAR_GUARD_ULPS);
    unary_check(
        &mut run,
        "sqrt_libm",
        &inputs::SQRT_INPUTS,
        sqrt,
        libm::sqrtf,
    );
    unary_check(
        &mut run,
        "sqrt_micromath",
        &inputs::SQRT_INPUTS,
        sqrt,
        |x| x.sqrt(),
    );
    let sin = ulp_task(&inputs::SIN_EXPECTED, SCALAR_GUARD_ULPS);
    unary_check(&mut run, "sin_libm", &inputs::SIN_INPUTS, sin, libm::sinf);
    unary_check(&mut run, "sin_micromath", &inputs::SIN_INPUTS, sin, |x| {
        x.sin()
    });
    let cos = ulp_task(&inputs::COS_EXPECTED, SCALAR_GUARD_ULPS);
    unary_check(&mut run, "cos_libm", &inputs::COS_INPUTS, cos, libm::cosf);
    unary_check(&mut run, "cos_micromath", &inputs::COS_INPUTS, cos, |x| {
        x.cos()
    });
    atan2_check(&mut run, "atan2_libm", libm::atan2f);
    atan2_check(&mut run, "atan2_micromath", |y, x| y.atan2(x));
    let exp = ulp_task(&inputs::EXP_EXPECTED, SCALAR_GUARD_ULPS);
    unary_check(&mut run, "exp_libm", &inputs::EXP_INPUTS, exp, libm::expf);
    unary_check(&mut run, "exp_micromath", &inputs::EXP_INPUTS, exp, |x| {
        x.exp()
    });
    let ln = ulp_task(&inputs::LN_EXPECTED, SCALAR_GUARD_ULPS);
    unary_check(&mut run, "ln_libm", &inputs::LN_INPUTS, ln, libm::logf);
    unary_check(&mut run, "ln_micromath", &inputs::LN_INPUTS, ln, |x| x.ln());
    run.finish();
}
