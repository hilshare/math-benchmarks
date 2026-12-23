//! The geometry checks: vectors, quaternions and 3×3 matrices with `glam`, `nalgebra` and
//! `micromath`, 32 calls each. The error is normwise, in f32 epsilons of the largest expected
//! value of a call.

#![no_main]
#![no_std]

#[path = "../../../common/accuracy.rs"]
mod accuracy;
mod allocator;
#[rustfmt::skip]
mod inputs;

use core::fmt::Write;

use accuracy::{Floats, Layout, Metric, Task, EMPTY_LOOP_GUARD_ULPS, GEOMETRY_GUARD_EPSILONS};
use glam::{Mat3, Quat, Vec3};
use hilshare_run::Run;
use libtock::console::Console;
use libtock::runtime::set_main;
use micromath::vector::{Vector, Vector3d};
use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector3};

set_main! {main}
// Keep this equal to `--stack` in build-tab.sh.
hilshare_run::stack_size! {0x4000}

const WORK_LENGTH: usize = 576;
const OUTPUT_LENGTH: usize = 288;
static WORK: Floats<WORK_LENGTH> = Floats::new();
static OUTPUT: Floats<OUTPUT_LENGTH> = Floats::new();

/// Copies `inputs` back to back to the start of `WORK`, off the clock.
fn load(inputs: &[&[f32]]) {
    // SAFETY: the setup and the task use WORK one at a time.
    let work = unsafe { WORK.get() };
    let mut start = 0;
    for input in inputs {
        work[start..start + input.len()].copy_from_slice(input);
        start += input.len();
    }
}

/// Normwise error against the largest |expected value| of each call.
const fn geometry_task(expected: &'static [f64], scales: &'static [f64], metric: Metric) -> Task {
    Task {
        expected,
        scales,
        values_per_call: expected.len() / scales.len(),
        metric,
        guard: GEOMETRY_GUARD_EPSILONS,
    }
}

/// Times `function` on each input of `INPUT_WIDTH` floats.
fn unary_check<Output: Write, const INPUT_WIDTH: usize, const RESULT_WIDTH: usize>(
    run: &mut Run<Output>,
    name: &str,
    task: Task,
    inputs: &'static [f32],
    function: impl Fn([f32; INPUT_WIDTH]) -> [f32; RESULT_WIDTH],
) {
    run.check(name)
        .setup(|| load(&[inputs]))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let (inputs, _) = work[..inputs.len()].as_chunks::<INPUT_WIDTH>();
            let (outputs, _) = output.as_chunks_mut::<RESULT_WIDTH>();
            for (output, &input) in outputs.iter_mut().zip(inputs) {
                *output = function(input);
            }
            task.floats(OUTPUT.pointer(), Layout::Same)
        });
}

/// Times `function` on each pair of `left` and `right` inputs.
fn binary_check<
    Output: Write,
    const LEFT_WIDTH: usize,
    const RIGHT_WIDTH: usize,
    const RESULT_WIDTH: usize,
>(
    run: &mut Run<Output>,
    name: &str,
    task: Task,
    left: &'static [f32],
    right: &'static [f32],
    function: impl Fn([f32; LEFT_WIDTH], [f32; RIGHT_WIDTH]) -> [f32; RESULT_WIDTH],
) {
    run.check(name)
        .setup(|| load(&[left, right]))
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let (left_inputs, right_inputs) = work.split_at(left.len());
            let (left_inputs, _) = left_inputs.as_chunks::<LEFT_WIDTH>();
            let (right_inputs, _) = right_inputs[..right.len()].as_chunks::<RIGHT_WIDTH>();
            let (outputs, _) = output.as_chunks_mut::<RESULT_WIDTH>();
            for ((output, &left), &right) in outputs.iter_mut().zip(left_inputs).zip(right_inputs) {
                *output = function(left, right);
            }
            task.floats(OUTPUT.pointer(), Layout::Same)
        });
}

/// Times `function(start, end, fraction)` on each slerp input.
fn slerp_check<Output: Write>(
    run: &mut Run<Output>,
    name: &str,
    function: impl Fn([f32; 4], [f32; 4], f32) -> [f32; 4],
) {
    let task = geometry_task(
        &inputs::SLERP_EXPECTED,
        &inputs::SLERP_SCALES,
        Metric::NormwiseSignFree,
    );
    run.check(name)
        .setup(|| {
            load(&[
                &inputs::SLERP_START,
                &inputs::SLERP_END,
                &inputs::SLERP_FRACTIONS,
            ])
        })
        .expect(task.guard_answer(), |_: &mut ()| {
            // SAFETY: the setup and the task use WORK and OUTPUT one at a time.
            let (work, output) = unsafe { (WORK.get(), OUTPUT.get()) };
            let (starts, rest) = work.split_at(inputs::SLERP_START.len());
            let (ends, fractions) = rest.split_at(inputs::SLERP_END.len());
            let (starts, _) = starts.as_chunks::<4>();
            let (ends, _) = ends.as_chunks::<4>();
            let (outputs, _) = output.as_chunks_mut::<4>();
            for (((output, &start), &end), &fraction) in
                outputs.iter_mut().zip(starts).zip(ends).zip(fractions)
            {
                *output = function(start, end, fraction);
            }
            task.floats(OUTPUT.pointer(), Layout::Same)
        });
}

/// The 3×3 matrix with `element(row, column)`, row-major.
fn row_major(element: impl Fn(usize, usize) -> f32) -> [f32; 9] {
    core::array::from_fn(|index| element(index / 3, index % 3))
}

/// glam keeps x, y, z, w.
fn glam_quaternion([w, x, y, z]: [f32; 4]) -> Quat {
    Quat::from_xyzw(x, y, z, w)
}

fn glam_components(quaternion: Quat) -> [f32; 4] {
    [quaternion.w, quaternion.x, quaternion.y, quaternion.z]
}

/// `Mat3::from_cols_array` reads columns, so a row-major array needs the transpose.
fn glam_matrix(row_major: [f32; 9]) -> Mat3 {
    Mat3::from_cols_array(&row_major).transpose()
}

fn glam_row_major(matrix: Mat3) -> [f32; 9] {
    row_major(|row, column| matrix.row(row)[column])
}

/// nalgebra keeps i, j, k, w in `coords`; `Quaternion::new` takes w first.
fn nalgebra_quaternion([w, x, y, z]: [f32; 4]) -> UnitQuaternion<f32> {
    UnitQuaternion::new_unchecked(Quaternion::new(w, x, y, z))
}

fn nalgebra_components(quaternion: UnitQuaternion<f32>) -> [f32; 4] {
    [quaternion.w, quaternion.i, quaternion.j, quaternion.k]
}

fn nalgebra_matrix(row_major: [f32; 9]) -> Matrix3<f32> {
    Matrix3::from_row_slice(&row_major)
}

fn nalgebra_row_major(matrix: Matrix3<f32>) -> [f32; 9] {
    row_major(|row, column| matrix[(row, column)])
}

fn micromath_quaternion(components: [f32; 4]) -> micromath::Quaternion {
    micromath::Quaternion::from(components)
}

fn micromath_components(quaternion: micromath::Quaternion) -> [f32; 4] {
    [
        quaternion.w(),
        quaternion.x(),
        quaternion.y(),
        quaternion.z(),
    ]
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
    unary_check(
        &mut run,
        "empty_loop",
        empty_loop,
        &inputs::EMPTY_LOOP_INPUTS,
        |value: [f32; 1]| value,
    );

    let cross = geometry_task(
        &inputs::CROSS_EXPECTED,
        &inputs::CROSS_SCALES,
        Metric::Normwise,
    );
    let (left, right) = (&inputs::CROSS_LEFT, &inputs::CROSS_RIGHT);
    binary_check(&mut run, "cross_glam", cross, left, right, |left, right| {
        Vec3::from_array(left)
            .cross(Vec3::from_array(right))
            .to_array()
    });
    binary_check(
        &mut run,
        "cross_nalgebra",
        cross,
        left,
        right,
        |left, right| Vector3::from(left).cross(&Vector3::from(right)).into(),
    );
    binary_check(
        &mut run,
        "cross_micromath",
        cross,
        left,
        right,
        |left, right| Vector3d::from(left).cross(Vector3d::from(right)).to_array(),
    );

    let normalize = geometry_task(
        &inputs::NORMALIZE_EXPECTED,
        &inputs::NORMALIZE_SCALES,
        Metric::Normwise,
    );
    let vectors = &inputs::NORMALIZE_INPUTS;
    unary_check(&mut run, "normalize_glam", normalize, vectors, |vector| {
        Vec3::from_array(vector).normalize().to_array()
    });
    unary_check(
        &mut run,
        "normalize_nalgebra",
        normalize,
        vectors,
        |vector| Vector3::from(vector).normalize().into(),
    );
    unary_check(
        &mut run,
        "normalize_micromath",
        normalize,
        vectors,
        |vector| Vector3d::from(vector).normalized().to_array(),
    );

    // Hamilton product `(w₁w₂ − v₁·v₂, w₁v₂ + w₂v₁ + v₁ × v₂)`.
    let quaternion_product = geometry_task(
        &inputs::QUATERNION_PRODUCT_EXPECTED,
        &inputs::QUATERNION_PRODUCT_SCALES,
        Metric::NormwiseSignFree,
    );
    let (left, right) = (
        &inputs::QUATERNION_PRODUCT_LEFT,
        &inputs::QUATERNION_PRODUCT_RIGHT,
    );
    binary_check(
        &mut run,
        "quaternion_product_glam",
        quaternion_product,
        left,
        right,
        |left, right| glam_components(glam_quaternion(left) * glam_quaternion(right)),
    );
    binary_check(
        &mut run,
        "quaternion_product_nalgebra",
        quaternion_product,
        left,
        right,
        |left, right| nalgebra_components(nalgebra_quaternion(left) * nalgebra_quaternion(right)),
    );
    binary_check(
        &mut run,
        "quaternion_product_micromath",
        quaternion_product,
        left,
        right,
        |left, right| {
            micromath_components(micromath_quaternion(left) * micromath_quaternion(right))
        },
    );

    // `v' = q v q*`.
    let rotate_vector = geometry_task(
        &inputs::ROTATE_VECTOR_EXPECTED,
        &inputs::ROTATE_VECTOR_SCALES,
        Metric::Normwise,
    );
    let (quaternions, vectors) = (
        &inputs::ROTATE_VECTOR_QUATERNIONS,
        &inputs::ROTATE_VECTOR_VECTORS,
    );
    binary_check(
        &mut run,
        "rotate_vector_glam",
        rotate_vector,
        quaternions,
        vectors,
        |quaternion, vector| {
            glam_quaternion(quaternion)
                .mul_vec3(Vec3::from_array(vector))
                .to_array()
        },
    );
    binary_check(
        &mut run,
        "rotate_vector_nalgebra",
        rotate_vector,
        quaternions,
        vectors,
        |quaternion, vector| {
            nalgebra_quaternion(quaternion)
                .transform_vector(&Vector3::from(vector))
                .into()
        },
    );
    binary_check(
        &mut run,
        "rotate_vector_micromath",
        rotate_vector,
        quaternions,
        vectors,
        |quaternion, vector| {
            micromath_quaternion(quaternion)
                .rotate(Vector3d::from(vector))
                .to_array()
        },
    );

    let quaternion_to_matrix = geometry_task(
        &inputs::QUATERNION_TO_MATRIX_EXPECTED,
        &inputs::QUATERNION_TO_MATRIX_SCALES,
        Metric::Normwise,
    );
    let quaternions = &inputs::QUATERNION_TO_MATRIX_INPUTS;
    unary_check(
        &mut run,
        "quaternion_to_matrix_glam",
        quaternion_to_matrix,
        quaternions,
        |quaternion| glam_row_major(Mat3::from_quat(glam_quaternion(quaternion))),
    );
    unary_check(
        &mut run,
        "quaternion_to_matrix_nalgebra",
        quaternion_to_matrix,
        quaternions,
        |quaternion| {
            nalgebra_row_major(
                nalgebra_quaternion(quaternion)
                    .to_rotation_matrix()
                    .into_inner(),
            )
        },
    );

    let product_3x3 = geometry_task(
        &inputs::PRODUCT_3X3_EXPECTED,
        &inputs::PRODUCT_3X3_SCALES,
        Metric::Normwise,
    );
    let (left, right) = (&inputs::PRODUCT_3X3_LEFT, &inputs::PRODUCT_3X3_RIGHT);
    binary_check(
        &mut run,
        "product_3x3_glam",
        product_3x3,
        left,
        right,
        |left, right| glam_row_major(glam_matrix(left) * glam_matrix(right)),
    );
    binary_check(
        &mut run,
        "product_3x3_nalgebra",
        product_3x3,
        left,
        right,
        |left, right| nalgebra_row_major(nalgebra_matrix(left) * nalgebra_matrix(right)),
    );

    let inverse_3x3 = geometry_task(
        &inputs::INVERSE_3X3_EXPECTED,
        &inputs::INVERSE_3X3_SCALES,
        Metric::Normwise,
    );
    let matrices = &inputs::INVERSE_3X3_INPUTS;
    unary_check(
        &mut run,
        "inverse_3x3_glam",
        inverse_3x3,
        matrices,
        |matrix| glam_row_major(glam_matrix(matrix).inverse()),
    );
    // A singular matrix gives NaN, so the check fails.
    unary_check(
        &mut run,
        "inverse_3x3_nalgebra",
        inverse_3x3,
        matrices,
        |matrix| match nalgebra_matrix(matrix).try_inverse() {
            Some(inverse) => nalgebra_row_major(inverse),
            None => [f32::NAN; 9],
        },
    );

    // `slerp = (sin((1−t)θ) q₁ + sin(tθ) q₂) / sin θ`, with `cos θ = q₁·q₂`.
    slerp_check(&mut run, "slerp_glam", |start, end, fraction| {
        glam_components(glam_quaternion(start).slerp(glam_quaternion(end), fraction))
    });
    slerp_check(&mut run, "slerp_nalgebra", |start, end, fraction| {
        nalgebra_components(nalgebra_quaternion(start).slerp(&nalgebra_quaternion(end), fraction))
    });
    run.finish();
}
