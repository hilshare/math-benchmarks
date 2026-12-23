// The linear algebra checks: a 9×9 product, inverse and Cholesky solve, and a 64-element dot
// product, with Eigen and CMSIS-DSP, 8 calls each. The error is max |v − e| / scale in units of
// 2⁻²³.

#include "hilshare/run.h"

#include <math.h>

#include <Eigen/Dense>

#include "accuracy.h"
#include "arm_math.h"
#include "inputs.h"

static_assert(answer_size == 65);

namespace {

constexpr uint32_t matrix_values = 81;
constexpr uint32_t vector_values = 9;
constexpr uint32_t dot_length = 64;
// The second input array starts after the first: 8 matrices, or 8 vectors of 64.
constexpr uint32_t right_matrices = call_count * matrix_values;
constexpr uint32_t right_vectors = call_count * dot_length;

constexpr uint32_t work_length = 1296;
constexpr uint32_t output_length = 648;
float work[work_length];
float output[output_length];
// The scratch of the CMSIS-DSP Cholesky solve: L, Lᵀ and y of L y = b.
float cholesky_lower[matrix_values];
float cholesky_upper[matrix_values];
float cholesky_middle[vector_values];

using RowMajorMatrix = Eigen::Matrix<float, 9, 9, Eigen::RowMajor>;
using Vector9 = Eigen::Matrix<float, 9, 1>;
using Vector64 = Eigen::Matrix<float, 64, 1>;

// Copies `left` and then `right` to the start of work, off the clock.
void load(const float* left, uint32_t left_count, const float* right, uint32_t right_count) {
  for (uint32_t index = 0; index < left_count; index++) work[index] = left[index];
  for (uint32_t index = 0; index < right_count; index++) work[left_count + index] = right[index];
}

// call_count calls of `values_per_call` outputs each, against the scale of each call.
constexpr Task normwise_task(const double* expected, const double* scales, uint32_t values_per_call) {
  return Task{.expected = expected, .scales = scales, .value_count = call_count * values_per_call,
              .values_per_call = values_per_call, .metric = Metric::normwise,
              .guard = linear_algebra_guard_epsilons};
}

// Times `call(index)` for each of the call_count calls. Each call writes its outputs to `output`.
// `call` is a template argument, so the compiler can inline it into the timed loop.
template <void (*call)(uint32_t)>
void linear_algebra_check(Run& run, const char* name, const Task& task, const float* left, uint32_t left_count,
                          const float* right, uint32_t right_count) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load(left, left_count, right, right_count);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t index = 0; index < call_count; index++) call(index);
        return float_answer(task, output, Layout::same);
      });
}

// A failed CMSIS-DSP call (a singular matrix, or one that isn't positive definite) gives NaN
// outputs, so the check fails.
void nan_on_failure(arm_status status, float* outputs, uint32_t count) {
  if (status != ARM_MATH_SUCCESS) {
    for (uint32_t index = 0; index < count; index++) outputs[index] = NAN;
  }
}

void product_eigen(uint32_t call) {
  Eigen::Map<const RowMajorMatrix> left(work + matrix_values * call);
  Eigen::Map<const RowMajorMatrix> right(work + right_matrices + matrix_values * call);
  Eigen::Map<RowMajorMatrix>(output + matrix_values * call) = left * right;
}

void inverse_eigen(uint32_t call) {
  Eigen::Map<const RowMajorMatrix> matrix(work + matrix_values * call);
  Eigen::Map<RowMajorMatrix>(output + matrix_values * call) = matrix.inverse();
}

// A x = b by A = L Lᵀ.
void cholesky_solve_eigen(uint32_t call) {
  Eigen::Map<const RowMajorMatrix> matrix(work + matrix_values * call);
  Eigen::Map<const Vector9> right_side(work + right_matrices + vector_values * call);
  Eigen::Map<Vector9>(output + vector_values * call) = Eigen::LLT<RowMajorMatrix>(matrix).solve(right_side);
}

void dot_product_eigen(uint32_t call) {
  Eigen::Map<const Vector64> left(work + dot_length * call);
  Eigen::Map<const Vector64> right(work + right_vectors + dot_length * call);
  output[call] = left.dot(right);
}

void product_cmsis_dsp(uint32_t call) {
  arm_matrix_instance_f32 left;
  arm_matrix_instance_f32 right;
  arm_matrix_instance_f32 product;
  arm_mat_init_f32(&left, 9, 9, work + matrix_values * call);
  arm_mat_init_f32(&right, 9, 9, work + right_matrices + matrix_values * call);
  arm_mat_init_f32(&product, 9, 9, output + matrix_values * call);
  nan_on_failure(arm_mat_mult_f32(&left, &right, &product), output + matrix_values * call, matrix_values);
}

// Gauss-Jordan in place: it overwrites the matrix in work, and the setup loads it again.
void inverse_cmsis_dsp(uint32_t call) {
  arm_matrix_instance_f32 matrix;
  arm_matrix_instance_f32 inverse;
  arm_mat_init_f32(&matrix, 9, 9, work + matrix_values * call);
  arm_mat_init_f32(&inverse, 9, 9, output + matrix_values * call);
  nan_on_failure(arm_mat_inverse_f32(&matrix, &inverse), output + matrix_values * call, matrix_values);
}

// A = L Lᵀ, then L y = b and Lᵀ x = y. The Cholesky call writes only the lower triangle of L.
void cholesky_solve_cmsis_dsp(uint32_t call) {
  for (float& value : cholesky_lower) value = 0.0f;
  arm_matrix_instance_f32 matrix;
  arm_matrix_instance_f32 right_side;
  arm_matrix_instance_f32 lower;
  arm_matrix_instance_f32 upper;
  arm_matrix_instance_f32 middle;
  arm_matrix_instance_f32 solution;
  arm_mat_init_f32(&matrix, 9, 9, work + matrix_values * call);
  arm_mat_init_f32(&right_side, 9, 1, work + right_matrices + vector_values * call);
  arm_mat_init_f32(&lower, 9, 9, cholesky_lower);
  arm_mat_init_f32(&upper, 9, 9, cholesky_upper);
  arm_mat_init_f32(&middle, 9, 1, cholesky_middle);
  arm_mat_init_f32(&solution, 9, 1, output + vector_values * call);
  arm_status status = arm_mat_cholesky_f32(&matrix, &lower);
  if (status == ARM_MATH_SUCCESS) status = arm_mat_solve_lower_triangular_f32(&lower, &right_side, &middle);
  if (status == ARM_MATH_SUCCESS) status = arm_mat_trans_f32(&lower, &upper);
  if (status == ARM_MATH_SUCCESS) status = arm_mat_solve_upper_triangular_f32(&upper, &middle, &solution);
  nan_on_failure(status, output + vector_values * call, vector_values);
}

void dot_product_cmsis_dsp(uint32_t call) {
  arm_dot_prod_f32(work + dot_length * call, work + right_vectors + dot_length * call, dot_length, &output[call]);
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  Task empty_loop_task{.expected = empty_loop_expected, .value_count = 32, .values_per_call = 1,
                       .metric = Metric::ulp, .guard = empty_loop_guard_ulps};
  check_with_setup(
      run, "empty_loop", guard_answer(empty_loop_task),
      [] {
        load(empty_loop_inputs, 32, nullptr, 0);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t index = 0; index < 32; index++) output[index] = work[index];
        return float_answer(empty_loop_task, output, Layout::same);
      });

  Task product_task = normwise_task(product_9x9_expected, product_9x9_scales, matrix_values);
  Task inverse_task = normwise_task(inverse_9x9_expected, inverse_9x9_scales, matrix_values);
  Task cholesky_solve_task = normwise_task(cholesky_solve_9x9_expected, cholesky_solve_9x9_scales, vector_values);
  Task dot_product_task = normwise_task(dot_product_64_expected, dot_product_64_scales, 1);

  linear_algebra_check<product_eigen>(run, "product_9x9_eigen", product_task, product_9x9_left, 648,
                                      product_9x9_right, 648);
  linear_algebra_check<inverse_eigen>(run, "inverse_9x9_eigen", inverse_task, inverse_9x9_inputs, 648, nullptr, 0);
  linear_algebra_check<cholesky_solve_eigen>(run, "cholesky_solve_9x9_eigen", cholesky_solve_task,
                                             cholesky_solve_9x9_matrices, 648, cholesky_solve_9x9_right_sides, 72);
  linear_algebra_check<dot_product_eigen>(run, "dot_product_64_eigen", dot_product_task, dot_product_64_left, 512,
                                          dot_product_64_right, 512);

  linear_algebra_check<product_cmsis_dsp>(run, "product_9x9_cmsis_dsp", product_task, product_9x9_left, 648,
                                          product_9x9_right, 648);
  linear_algebra_check<inverse_cmsis_dsp>(run, "inverse_9x9_cmsis_dsp", inverse_task, inverse_9x9_inputs, 648,
                                          nullptr, 0);
  linear_algebra_check<cholesky_solve_cmsis_dsp>(run, "cholesky_solve_9x9_cmsis_dsp", cholesky_solve_task,
                                                 cholesky_solve_9x9_matrices, 648, cholesky_solve_9x9_right_sides,
                                                 72);
  linear_algebra_check<dot_product_cmsis_dsp>(run, "dot_product_64_cmsis_dsp", dot_product_task, dot_product_64_left,
                                              512, dot_product_64_right, 512);
  finish_run(run);
  return 0;
}
