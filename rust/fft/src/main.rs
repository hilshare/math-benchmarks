//! The FFT checks: a real and a complex FFT of 256 points with `microfft`, 4 calls each. The error
//! of a call is `max |v − e| / scale / 2⁻²³`, with the scale the largest |re| or |im| of the f64
//! spectrum.

#![no_main]
#![no_std]

#[path = "../../../common/accuracy.rs"]
mod accuracy;
mod allocator;
#[rustfmt::skip]
mod inputs;

use accuracy::{Floats, Layout, Metric, Task, EMPTY_LOOP_GUARD_ULPS, FFT_GUARD_EPSILONS};
use libtock::console::Console;
use libtock::runtime::set_main;
use microfft::Complex32;

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const POINTS: usize = 256;
const WORK_LENGTH: usize = 2048;
const OUTPUT_LENGTH: usize = 2048;
static WORK: Floats<WORK_LENGTH> = Floats::new();
static OUTPUT: Floats<OUTPUT_LENGTH> = Floats::new();

/// Copies `inputs` to the start of `WORK`, off the clock.
fn load(inputs: &[f32]) {
    // SAFETY: the setup and the task use WORK one at a time.
    unsafe { WORK.get()[..inputs.len()].copy_from_slice(inputs) }
}

/// One spectrum for each call, against the largest |re| or |im| of that call.
const fn fft_task(expected: &'static [f64], scales: &'static [f64]) -> Task {
    Task {
        expected,
        scales,
        values_per_call: expected.len() / inputs::CALL_COUNT,
        metric: Metric::Normwise,
        guard: FFT_GUARD_EPSILONS,
    }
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
        .setup(|| load(&inputs::EMPTY_LOOP_INPUTS))
        .expect(empty_loop.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let count = inputs::EMPTY_LOOP_INPUTS.len();
            output[..count].copy_from_slice(&work[..count]);
            empty_loop.floats(OUTPUT.pointer(), Layout::Same)
        });

    // In place: bin 0 comes back as (DC, Nyquist), then (re, im) of bins 1 to 127.
    let real_fft = fft_task(&inputs::REAL_FFT_256_EXPECTED, &inputs::REAL_FFT_256_SCALES);
    run.check("real_fft_256_microfft")
        .setup(|| load(&inputs::REAL_FFT_256_INPUTS))
        .expect(real_fft.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK one at a time.
            let work = unsafe { WORK.get() };
            let (blocks, _) = work[..inputs::CALL_COUNT * POINTS].as_chunks_mut::<POINTS>();
            for block in blocks {
                let _ = microfft::real::rfft_256(block);
            }
            real_fft.floats(WORK.pointer(), Layout::PackedSpectrum)
        });

    // In place on 256 interleaved (re, im) pairs for each call.
    let complex_fft = fft_task(
        &inputs::COMPLEX_FFT_256_EXPECTED,
        &inputs::COMPLEX_FFT_256_SCALES,
    );
    run.check("complex_fft_256_microfft")
        .setup(|| load(&inputs::COMPLEX_FFT_256_INPUTS))
        .expect(complex_fft.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK one at a time.
            let work = unsafe { WORK.get() };
            let (blocks, _) =
                work[..inputs::CALL_COUNT * 2 * POINTS].as_chunks_mut::<{ 2 * POINTS }>();
            for block in blocks {
                // SAFETY: `Complex32` is `repr(C)` (re, im) of f32, so 512 floats are 256 of them
                // with the same alignment, and `block` is the only reference to them.
                let block = unsafe { &mut *block.as_mut_ptr().cast::<[Complex32; POINTS]>() };
                let _ = microfft::complex::cfft_256(block);
            }
            complex_fft.floats(WORK.pointer(), Layout::Same)
        });

    run.finish();
}
