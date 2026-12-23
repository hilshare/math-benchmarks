// The scalar checks: sqrt, sin, cos, atan2, exp and ln with newlib and CMSIS-DSP, 32 calls each.
// The error is in ULPs against the f64 answer.

#include "hilshare/run.h"

#include <math.h>

#include "accuracy.h"
#include "arm_math.h"
#include "inputs.h"

static_assert(answer_size == 65);

namespace {

constexpr uint32_t work_length = 64;
constexpr uint32_t output_length = 32;
float work[work_length];
float output[output_length];

// Copies `left` and then `right` to the start of work, off the clock.
void load(const float* left, uint32_t left_count, const float* right, uint32_t right_count) {
  for (uint32_t index = 0; index < left_count; index++) work[index] = left[index];
  for (uint32_t index = 0; index < right_count; index++) work[left_count + index] = right[index];
}

// One call for each input: y = function(x).
constexpr Task ulp_task(const double* expected, uint32_t count, double guard) {
  return Task{.expected = expected, .value_count = count, .values_per_call = 1, .metric = Metric::ulp,
              .guard = guard};
}

// Times `function` on each of `count` inputs, one call for each.
template <typename Function>
void unary_check(Run& run, const char* name, const float* inputs, uint32_t count, const Task& task,
                 Function function) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load(inputs, count, nullptr, 0);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t index = 0; index < count; index++) output[index] = function(work[index]);
        return float_answer(task, output, Layout::same);
      });
}

// Times a function of the whole input array, such as CMSIS-DSP's vector exp: one call does all
// `count` inputs.
template <typename Function>
void vector_check(Run& run, const char* name, const float* inputs, uint32_t count, const Task& task,
                  Function function) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load(inputs, count, nullptr, 0);
        return NoInput{};
      },
      [=](NoInput&) {
        function(work, output, count);
        return float_answer(task, output, Layout::same);
      });
}

// Times atan2(y, x) on each pair of inputs.
template <typename Function>
void atan2_check(Run& run, const char* name, Function function) {
  Task task = ulp_task(atan2_expected, call_count, scalar_guard_ulps);
  check_with_setup(
      run, name, guard_answer(task),
      [] {
        load(atan2_y, call_count, atan2_x, call_count);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t index = 0; index < call_count; index++) {
          output[index] = function(work[index], work[call_count + index]);
        }
        return float_answer(task, output, Layout::same);
      });
}

float cmsis_sqrt(float input) {
  float result;
  arm_sqrt_f32(input, &result);
  return result;
}

float cmsis_atan2(float y, float x) {
  float result;
  arm_atan2_f32(y, x, &result);
  return result;
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  unary_check(run, "empty_loop", empty_loop_inputs, 32, ulp_task(empty_loop_expected, 32, empty_loop_guard_ulps),
              [](float x) { return x; });

  Task sqrt_task = ulp_task(sqrt_expected, call_count, scalar_guard_ulps);
  unary_check(run, "sqrt_newlib", sqrt_inputs, call_count, sqrt_task, [](float x) { return sqrtf(x); });
  unary_check(run, "sqrt_cmsis_dsp", sqrt_inputs, call_count, sqrt_task, cmsis_sqrt);
  Task sin_task = ulp_task(sin_expected, call_count, scalar_guard_ulps);
  unary_check(run, "sin_newlib", sin_inputs, call_count, sin_task, [](float x) { return sinf(x); });
  unary_check(run, "sin_cmsis_dsp", sin_inputs, call_count, sin_task, arm_sin_f32);
  Task cos_task = ulp_task(cos_expected, call_count, scalar_guard_ulps);
  unary_check(run, "cos_newlib", cos_inputs, call_count, cos_task, [](float x) { return cosf(x); });
  unary_check(run, "cos_cmsis_dsp", cos_inputs, call_count, cos_task, arm_cos_f32);
  atan2_check(run, "atan2_newlib", [](float y, float x) { return atan2f(y, x); });
  atan2_check(run, "atan2_cmsis_dsp", cmsis_atan2);
  Task exp_task = ulp_task(exp_expected, call_count, scalar_guard_ulps);
  unary_check(run, "exp_newlib", exp_inputs, call_count, exp_task, [](float x) { return expf(x); });
  vector_check(run, "exp_cmsis_dsp", exp_inputs, call_count, exp_task, arm_vexp_f32);
  Task ln_task = ulp_task(ln_expected, call_count, scalar_guard_ulps);
  unary_check(run, "ln_newlib", ln_inputs, call_count, ln_task, [](float x) { return logf(x); });
  vector_check(run, "ln_cmsis_dsp", ln_inputs, call_count, ln_task, arm_vlog_f32);
  finish_run(run);
  return 0;
}
