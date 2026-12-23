// The fixed-point checks: Q16.16 multiply, divide, 16-term dot product and sqrt with libfixmath,
// against plain f32 on the same inputs, 32 calls each. The error is in Q16.16 LSBs against the
// exact f64 answer.

#include "hilshare/run.h"

#include <math.h>

#include "accuracy.h"
#include "fix16.h"
#include "inputs.h"

static_assert(answer_size == 65);

namespace {

constexpr uint32_t work_length = 1024;
constexpr uint32_t output_length = 32;
constexpr uint32_t dot_product_length = 16;
int32_t integer_work[work_length];
float float_work[work_length];
int32_t integer_output[output_length];
float float_output[output_length];

// Copies `left` and then `right` (if any), `count` values each, to integer_work, off the clock.
void load_integers(const int32_t* left, const int32_t* right, uint32_t count) {
  for (uint32_t index = 0; index < count; index++) integer_work[index] = left[index];
  if (right == nullptr) return;
  for (uint32_t index = 0; index < count; index++) integer_work[count + index] = right[index];
}

// The same, but to float_work as f32: bits / 65536, exact for |value| ≤ 100.
void load_floats(const int32_t* left, const int32_t* right, uint32_t count) {
  for (uint32_t index = 0; index < count; index++) float_work[index] = static_cast<float>(left[index]) / 65536.0f;
  if (right == nullptr) return;
  for (uint32_t index = 0; index < count; index++) {
    float_work[count + index] = static_cast<float>(right[index]) / 65536.0f;
  }
}

// One result for each call, in Q16.16 LSBs against the f64 answer.
constexpr Task lsb_task(const double* expected) {
  return Task{.expected = expected, .value_count = call_count, .values_per_call = 1,
              .metric = Metric::fixed_point_lsb, .guard = fixed_point_guard_lsb};
}

// Times output[call] = function(integer_work, call) for each call, with libfixmath.
template <typename Function>
void integer_check(Run& run, const char* name, const int32_t* left, const int32_t* right, uint32_t count,
                   const Task& task, Function function) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load_integers(left, right, count);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t call = 0; call < call_count; call++) integer_output[call] = function(integer_work, call);
        return integer_answer(task, integer_output);
      });
}

// Times output[call] = function(float_work, call) for each call, the f32 baseline.
template <typename Function>
void float_check(Run& run, const char* name, const int32_t* left, const int32_t* right, uint32_t count,
                 const Task& task, Function function) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load_floats(left, right, count);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t call = 0; call < call_count; call++) float_output[call] = function(float_work, call);
        return float_answer(task, float_output, Layout::same);
      });
}

// Σ left[i] × right[i] over the 16 terms of `call`; the right arrays start at 16 × 32.
fix16_t fix16_dot_product(const int32_t* work, uint32_t call) {
  const int32_t* left = work + dot_product_length * call;
  const int32_t* right = work + dot_product_length * (call_count + call);
  fix16_t accumulator = 0;
  for (uint32_t index = 0; index < dot_product_length; index++) {
    accumulator = fix16_add(accumulator, fix16_mul(left[index], right[index]));
  }
  return accumulator;
}

float float_dot_product(const float* work, uint32_t call) {
  const float* left = work + dot_product_length * call;
  const float* right = work + dot_product_length * (call_count + call);
  float accumulator = 0.0f;
  for (uint32_t index = 0; index < dot_product_length; index++) accumulator += left[index] * right[index];
  return accumulator;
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
        for (uint32_t index = 0; index < 32; index++) float_work[index] = empty_loop_inputs[index];
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t index = 0; index < 32; index++) float_output[index] = float_work[index];
        return float_answer(empty_loop_task, float_output, Layout::same);
      });

  Task multiply_task = lsb_task(multiply_expected);
  integer_check(run, "multiply_libfixmath", multiply_left, multiply_right, call_count, multiply_task,
                [](const int32_t* work, uint32_t call) { return fix16_mul(work[call], work[call_count + call]); });
  float_check(run, "multiply_f32", multiply_left, multiply_right, call_count, multiply_task,
              [](const float* work, uint32_t call) { return work[call] * work[call_count + call]; });
  Task divide_task = lsb_task(divide_expected);
  integer_check(run, "divide_libfixmath", divide_dividends, divide_divisors, call_count, divide_task,
                [](const int32_t* work, uint32_t call) { return fix16_div(work[call], work[call_count + call]); });
  float_check(run, "divide_f32", divide_dividends, divide_divisors, call_count, divide_task,
              [](const float* work, uint32_t call) { return work[call] / work[call_count + call]; });
  Task dot_product_task = lsb_task(dot_product_16_expected);
  constexpr uint32_t dot_product_count = dot_product_length * call_count;
  integer_check(run, "dot_product_16_libfixmath", dot_product_16_left, dot_product_16_right, dot_product_count,
                dot_product_task, fix16_dot_product);
  float_check(run, "dot_product_16_f32", dot_product_16_left, dot_product_16_right, dot_product_count,
              dot_product_task, float_dot_product);
  Task sqrt_task = lsb_task(sqrt_expected);
  integer_check(run, "sqrt_libfixmath", sqrt_inputs, nullptr, call_count, sqrt_task,
                [](const int32_t* work, uint32_t call) { return fix16_sqrt(work[call]); });
  float_check(run, "sqrt_f32", sqrt_inputs, nullptr, call_count, sqrt_task,
              [](const float* work, uint32_t call) { return sqrtf(work[call]); });
  finish_run(run);
  return 0;
}
