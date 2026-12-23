// A host test of accuracy.h: g++ -std=gnu++20 -Wall -Wextra -Werror -o accuracy-test accuracy_test.cc

#include <assert.h>
#include <string.h>

#include "accuracy.h"

int main() {
  // ulp: the rounded expected values are within half an ULP; one f32 step above 1.0 is 1 ULP.
  static const double ulp_expected[3] = {1.0, 0.1, -3.7};
  const float rounded[3] = {1.0f, 0.1f, -3.7f};
  Task ulp_task{.expected = ulp_expected, .value_count = 3, .values_per_call = 1, .guard = 1.0};
  assert(float_answer(ulp_task, rounded, Layout::same).error() <= 0.5);
  const float next[1] = {std::bit_cast<float>(std::bit_cast<uint32_t>(1.0f) + 1)};
  Task one_task{.expected = ulp_expected, .value_count = 1, .values_per_call = 1, .guard = 1.0};
  assert(float_answer(one_task, next, Layout::same).error() == 1.0);

  // normwise_sign_free: −q against q has no error.
  static const double quaternion[4] = {0.5, -0.5, 0.5, 0.5};
  static const double quaternion_scale[1] = {0.5};
  const float negated[4] = {-0.5f, 0.5f, -0.5f, -0.5f};
  Task quaternion_task{.expected = quaternion, .scales = quaternion_scale, .value_count = 4, .values_per_call = 4,
                       .metric = Metric::normwise_sign_free, .guard = 1.0};
  assert(float_answer(quaternion_task, negated, Layout::same).error() == 0.0);

  // packed_spectrum: raw [1, 2, 3, 4, 0, …] is bin 0 = (1, 0), bin 128 = (2, 0), bin 1 = (3, 4).
  static double spectrum[258] = {};
  spectrum[0] = 1.0;
  spectrum[256] = 2.0;
  spectrum[2] = 3.0;
  spectrum[3] = 4.0;
  static const double spectrum_scale[1] = {1.0};
  float raw[256] = {1.0f, 2.0f, 3.0f, 4.0f};
  Task spectrum_task{.expected = spectrum, .scales = spectrum_scale, .value_count = 258, .values_per_call = 258,
                     .metric = Metric::normwise, .guard = 1.0};
  assert(float_answer(spectrum_task, raw, Layout::packed_spectrum).error() == 0.0);

  // fixed_point_lsb: bits 65537 against 1.0 is 1 LSB.
  const int32_t fixed[1] = {65537};
  Task fixed_task{.expected = ulp_expected, .value_count = 1, .values_per_call = 1,
                  .metric = Metric::fixed_point_lsb, .guard = 1.0};
  assert(integer_answer(fixed_task, fixed).error() == 1.0);

  // A NaN output fails and prints NaN.
  const float with_nan[3] = {1.0f, NAN, 1.0f};
  Accuracy nan_answer = float_answer(ulp_task, with_nan, Layout::same);
  assert(isnan(nan_answer.error()));
  assert(!(nan_answer == guard_answer(ulp_task)));
  char printed[65];
  format_answer(printed, nan_answer);
  assert(strcmp(printed, "NaN") == 0);
  format_answer(printed, guard_answer(ulp_task));
  assert(strcmp(printed, "1.00") == 0);

  printf("accuracy test: pass\n");
  return 0;
}
