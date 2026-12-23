//! The linear algebra checks: the 9×9 product, inverse and Cholesky solve and the 64-element dot
//! product with `nalgebra` and `faer`, 8 calls each. faer runs on the Arm boards only. The error is
//! `max |v − e| / scale` of each call, in f32 epsilons.

#![no_main]
#![no_std]

#[path = "../../../common/accuracy.rs"]
mod accuracy;
mod allocator;
#[rustfmt::skip]
mod inputs;

#[cfg(not(target_arch = "riscv32"))]
use core::cell::UnsafeCell;
use core::fmt::Write;
#[cfg(not(target_arch = "riscv32"))]
use core::mem::MaybeUninit;

use accuracy::{
    Floats, Layout, Metric, Task, EMPTY_LOOP_GUARD_ULPS, LINEAR_ALGEBRA_GUARD_EPSILONS,
};
#[cfg(not(target_arch = "riscv32"))]
use dyn_stack::{MemStack, StackReq};
#[cfg(not(target_arch = "riscv32"))]
use faer::linalg::cholesky::llt;
#[cfg(not(target_arch = "riscv32"))]
use faer::linalg::lu::partial_pivoting;
#[cfg(not(target_arch = "riscv32"))]
use faer::linalg::matmul::matmul;
#[cfg(not(target_arch = "riscv32"))]
use faer::{Accum, MatMut, MatRef, Par};
use hilshare_run::Run;
use libtock::console::Console;
use libtock::runtime::set_main;
use nalgebra::{Cholesky, SMatrix, SVector};

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const WORK_LENGTH: usize = 1296;
const OUTPUT_LENGTH: usize = 648;
static WORK: Floats<WORK_LENGTH> = Floats::new();
static OUTPUT: Floats<OUTPUT_LENGTH> = Floats::new();

type Matrix9 = SMatrix<f32, 9, 9>;

/// Copies `left` and then `right` to the start of `WORK`, off the clock.
fn load(left: &[f32], right: &[f32]) {
    // SAFETY: the setup and the task use WORK one at a time.
    let work = unsafe { WORK.get() };
    work[..left.len()].copy_from_slice(left);
    work[left.len()..left.len() + right.len()].copy_from_slice(right);
}

/// `values_per_call` outputs for each call, each call against its own scale.
const fn normwise_task(
    expected: &'static [f64],
    scales: &'static [f64],
    values_per_call: usize,
) -> Task {
    Task {
        expected,
        scales,
        values_per_call,
        metric: Metric::Normwise,
        guard: LINEAR_ALGEBRA_GUARD_EPSILONS,
    }
}

const PRODUCT_9X9: Task = normwise_task(
    &inputs::PRODUCT_9X9_EXPECTED,
    &inputs::PRODUCT_9X9_SCALES,
    81,
);
const INVERSE_9X9: Task = normwise_task(
    &inputs::INVERSE_9X9_EXPECTED,
    &inputs::INVERSE_9X9_SCALES,
    81,
);
const CHOLESKY_SOLVE_9X9: Task = normwise_task(
    &inputs::CHOLESKY_SOLVE_9X9_EXPECTED,
    &inputs::CHOLESKY_SOLVE_9X9_SCALES,
    9,
);
const DOT_PRODUCT_64: Task = normwise_task(
    &inputs::DOT_PRODUCT_64_EXPECTED,
    &inputs::DOT_PRODUCT_64_SCALES,
    1,
);

/// Times `function` once for each call. Call `c` gets the `c`-th slice of `left` and of `right`
/// in `WORK` and the `c`-th `values_per_call` floats of `OUTPUT`.
fn call_check<Output: Write>(
    run: &mut Run<Output>,
    name: &str,
    task: Task,
    left: &'static [f32],
    right: &'static [f32],
    function: impl Fn(&mut [f32], &mut [f32], &mut [f32]),
) {
    let left_per_call = left.len() / inputs::CALL_COUNT;
    let right_per_call = right.len() / inputs::CALL_COUNT;
    let output_per_call = task.values_per_call;
    run.check(name)
        .setup(|| load(left, right))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let (left_work, right_work) = work.split_at_mut(left.len());
            for call in 0..inputs::CALL_COUNT {
                function(
                    &mut left_work[call * left_per_call..(call + 1) * left_per_call],
                    &mut right_work[call * right_per_call..(call + 1) * right_per_call],
                    &mut output[call * output_per_call..(call + 1) * output_per_call],
                );
            }
            task.floats(OUTPUT.pointer(), Layout::Same)
        });
}

/// Stores `matrix` row-major.
fn store(matrix: &Matrix9, output: &mut [f32]) {
    for row in 0..9 {
        for column in 0..9 {
            output[9 * row + column] = matrix[(row, column)];
        }
    }
}

/// The faer scratch: the LU and the Cholesky factorizations borrow it for their temporaries.
#[cfg(not(target_arch = "riscv32"))]
struct FaerScratch(UnsafeCell<[MaybeUninit<u8>; FAER_SCRATCH_BYTES]>);

// SAFETY: a Tock process has one thread.
#[cfg(not(target_arch = "riscv32"))]
unsafe impl Sync for FaerScratch {}

#[cfg(not(target_arch = "riscv32"))]
const FAER_SCRATCH_BYTES: usize = 4096;
#[cfg(not(target_arch = "riscv32"))]
static FAER_SCRATCH: FaerScratch =
    FaerScratch(UnsafeCell::new([MaybeUninit::uninit(); FAER_SCRATCH_BYTES]));

/// A fresh stack on `FAER_SCRATCH`.
///
/// # Safety
/// No other reference to the scratch may be live.
#[cfg(not(target_arch = "riscv32"))]
unsafe fn faer_stack() -> &'static mut MemStack {
    // SAFETY: the caller holds no other reference.
    MemStack::new(unsafe { &mut *FAER_SCRATCH.0.get() })
}

/// Panics if the 9×9 LU, inverse, Cholesky and solve need more than `FAER_SCRATCH_BYTES`.
#[cfg(not(target_arch = "riscv32"))]
fn check_faer_scratch() {
    let required = StackReq::any_of(&[
        partial_pivoting::factor::lu_in_place_scratch::<usize, f32>(
            9,
            9,
            Par::Seq,
            Default::default(),
        ),
        partial_pivoting::inverse::inverse_scratch::<usize, f32>(9, Par::Seq),
        llt::factor::cholesky_in_place_scratch::<f32>(9, Par::Seq, Default::default()),
        llt::solve::solve_in_place_scratch::<f32>(9, 1, Par::Seq),
    ])
    .unaligned_bytes_required();
    if required > FAER_SCRATCH_BYTES {
        panic!("faer needs {required} scratch bytes: raise FAER_SCRATCH");
    }
}

/// The row-major 9×9 matrix in `values`: the transpose of its column-major view.
#[cfg(not(target_arch = "riscv32"))]
fn faer_matrix(values: &[f32]) -> MatRef<'_, f32> {
    MatRef::from_column_major_slice(values, 9, 9).transpose()
}

/// A row-major 9×9 view of `values`.
#[cfg(not(target_arch = "riscv32"))]
fn faer_matrix_mut(values: &mut [f32]) -> MatMut<'_, f32> {
    MatMut::from_column_major_slice_mut(values, 9, 9).transpose_mut()
}

fn main() {
    #[cfg(not(target_arch = "riscv32"))]
    check_faer_scratch();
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
        .setup(|| load(&inputs::EMPTY_LOOP_INPUTS, &[]))
        .expect(empty_loop.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let count = inputs::EMPTY_LOOP_INPUTS.len();
            output[..count].copy_from_slice(&work[..count]);
            empty_loop.floats(OUTPUT.pointer(), Layout::Same)
        });

    call_check(
        &mut run,
        "product_9x9_nalgebra",
        PRODUCT_9X9,
        &inputs::PRODUCT_9X9_LEFT,
        &inputs::PRODUCT_9X9_RIGHT,
        |left, right, output| {
            let product = Matrix9::from_row_slice(left) * Matrix9::from_row_slice(right);
            store(&product, output);
        },
    );
    call_check(
        &mut run,
        "inverse_9x9_nalgebra",
        INVERSE_9X9,
        &inputs::INVERSE_9X9_INPUTS,
        &[],
        |matrix, _, output| match Matrix9::from_row_slice(matrix).try_inverse() {
            Some(inverse) => store(&inverse, output),
            None => output.fill(f32::NAN),
        },
    );
    call_check(
        &mut run,
        "cholesky_solve_9x9_nalgebra",
        CHOLESKY_SOLVE_9X9,
        &inputs::CHOLESKY_SOLVE_9X9_MATRICES,
        &inputs::CHOLESKY_SOLVE_9X9_RIGHT_SIDES,
        |matrix, right_side, output| {
            let right_side = SVector::<f32, 9>::from_column_slice(right_side);
            match Cholesky::new(Matrix9::from_row_slice(matrix))
                .map(|cholesky| cholesky.solve(&right_side))
            {
                Some(solution) => output.copy_from_slice(solution.as_slice()),
                None => output.fill(f32::NAN),
            }
        },
    );
    call_check(
        &mut run,
        "dot_product_64_nalgebra",
        DOT_PRODUCT_64,
        &inputs::DOT_PRODUCT_64_LEFT,
        &inputs::DOT_PRODUCT_64_RIGHT,
        |left, right, output| {
            let left = SVector::<f32, 64>::from_column_slice(left);
            output[0] = left.dot(&SVector::<f32, 64>::from_column_slice(right));
        },
    );

    #[cfg(not(target_arch = "riscv32"))]
    {
        call_check(
            &mut run,
            "product_9x9_faer",
            PRODUCT_9X9,
            &inputs::PRODUCT_9X9_LEFT,
            &inputs::PRODUCT_9X9_RIGHT,
            |left, right, output| {
                matmul(
                    faer_matrix_mut(output),
                    Accum::Replace,
                    faer_matrix(left),
                    faer_matrix(right),
                    1.0f32,
                    Par::Seq,
                );
            },
        );
        // LU with partial pivots in place on WORK, then the inverse from the packed L and U.
        call_check(
            &mut run,
            "inverse_9x9_faer",
            INVERSE_9X9,
            &inputs::INVERSE_9X9_INPUTS,
            &[],
            |matrix, _, output| {
                let mut lu = faer_matrix_mut(matrix);
                let (mut permutation, mut inverse_permutation) = ([0usize; 9], [0usize; 9]);
                // SAFETY: each check uses the scratch alone.
                let stack = unsafe { faer_stack() };
                let (_, row_permutation) = partial_pivoting::factor::lu_in_place(
                    lu.as_mut(),
                    &mut permutation,
                    &mut inverse_permutation,
                    Par::Seq,
                    stack,
                    Default::default(),
                );
                partial_pivoting::inverse::inverse(
                    faer_matrix_mut(output),
                    lu.as_ref(),
                    lu.as_ref(),
                    row_permutation,
                    Par::Seq,
                    stack,
                );
            },
        );
        // `A = L·Lᵀ` in place on WORK, then `L·Lᵀ·x = b` in place on OUTPUT.
        call_check(
            &mut run,
            "cholesky_solve_9x9_faer",
            CHOLESKY_SOLVE_9X9,
            &inputs::CHOLESKY_SOLVE_9X9_MATRICES,
            &inputs::CHOLESKY_SOLVE_9X9_RIGHT_SIDES,
            |matrix, right_side, output| {
                let mut factor = faer_matrix_mut(matrix);
                // SAFETY: each check uses the scratch alone.
                let stack = unsafe { faer_stack() };
                let factored = llt::factor::cholesky_in_place(
                    factor.as_mut(),
                    Default::default(),
                    Par::Seq,
                    stack,
                    Default::default(),
                );
                if factored.is_err() {
                    output.fill(f32::NAN);
                    return;
                }
                output.copy_from_slice(right_side);
                llt::solve::solve_in_place(
                    factor.as_ref(),
                    MatMut::from_column_major_slice_mut(output, 9, 1),
                    Par::Seq,
                    stack,
                );
            },
        );
        call_check(
            &mut run,
            "dot_product_64_faer",
            DOT_PRODUCT_64,
            &inputs::DOT_PRODUCT_64_LEFT,
            &inputs::DOT_PRODUCT_64_RIGHT,
            |left, right, output| {
                matmul(
                    MatMut::from_column_major_slice_mut(output, 1, 1),
                    Accum::Replace,
                    MatRef::from_column_major_slice(left, 1, 64),
                    MatRef::from_column_major_slice(right, 64, 1),
                    1.0f32,
                    Par::Seq,
                );
            },
        );
    }
    run.finish();
}
