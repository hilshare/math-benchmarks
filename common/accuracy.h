// The error of a check: the outputs of a task against the f64 expected values from generator/.
// The task writes into a static buffer, and Accuracy reads it after the clock stops. Include it
// after hilshare/run.h.

#ifndef MATH_BENCHMARKS_ACCURACY_H
#define MATH_BENCHMARKS_ACCURACY_H

#include <math.h>
#include <stdint.h>
#include <stdio.h>

#include <bit>

namespace {

// One f32 ULP at 1.0: 2⁻²³.
constexpr double epsilon = 1.0 / 8388608.0;
// One Q16.16 LSB is 1 / 65536.
constexpr double q16_one = 65536.0;
constexpr double empty_loop_guard_ulps = 0.0;
constexpr double scalar_guard_ulps = 2097152.0;              // 2²¹
constexpr double geometry_guard_epsilons = 2097152.0;        // 2²¹
constexpr double linear_algebra_guard_epsilons = 65536.0;    // 2¹⁶
constexpr double fft_guard_epsilons = 65536.0;               // 2¹⁶
constexpr double fixed_point_guard_lsb = 64.0;

// ulp: max |v − e| / ulp(e). normwise: for each call, max |v − e| / scale / epsilon, the largest
// over the calls. normwise_sign_free: normwise with the better of v and −v, as q and −q are one
// rotation. fixed_point_lsb: max |v − e| × 65536.
enum class Metric { ulp, normwise, normwise_sign_free, fixed_point_lsb };
// same: the canonical layout. packed_spectrum: a real spectrum of 256 points as 256 floats: DC,
// Nyquist, then (re, im) of bins 1 to 127.
enum class Layout { same, packed_spectrum };

struct Task {
  const double* expected = nullptr;  // canonical, call after call
  const double* scales = nullptr;    // one for each call; nullptr for ulp and fixed_point_lsb
  uint32_t value_count = 0;          // canonical values of all calls
  uint32_t values_per_call = 0;
  Metric metric = Metric::ulp;
  double guard = 0.0;
};

// 2^(max(E, −126) − 23), with E the unbiased exponent of value, so ulp(0) = 2⁻¹⁴⁹.
[[maybe_unused]] double ulp(double value) {
  int64_t exponent = static_cast<int64_t>((std::bit_cast<uint64_t>(value) >> 52) & 0x7FF) - 1023;
  int64_t power = (exponent > -126 ? exponent : -126) - 23;
  return std::bit_cast<double>(static_cast<uint64_t>(power + 1023) << 52);
}

struct Accuracy {
  Task task{};
  const float* floats = nullptr;  // nullptr and integers nullptr: the guard answer
  const int32_t* integers = nullptr;
  Layout layout = Layout::same;

  // The output at canonical index `index`.
  double value(uint32_t index) const {
    if (integers != nullptr) {
      return integers[index] / q16_one;
    }
    if (layout == Layout::same) {
      return floats[index];
    }
    uint32_t call = index / 258;
    uint32_t offset = index % 258;
    uint32_t bin = offset / 2;
    uint32_t part = offset % 2;
    uint32_t base = 256 * call;
    if (bin == 0 || bin == 128) {
      return part == 0 ? floats[base + (bin == 0 ? 0 : 1)] : 0.0;
    }
    return floats[base + 2 * bin + part];
  }

  // NaN if any output is NaN.
  double error() const {
    if (floats == nullptr && integers == nullptr) {
      return task.guard;
    }
    double largest = 0.0;
    if (task.metric == Metric::ulp || task.metric == Metric::fixed_point_lsb) {
      for (uint32_t index = 0; index < task.value_count; index++) {
        double difference = fabs(value(index) - task.expected[index]);
        double error = task.metric == Metric::ulp ? difference / ulp(task.expected[index]) : difference * q16_one;
        if (isnan(error)) {
          return NAN;
        }
        largest = error > largest ? error : largest;
      }
      return largest;
    }
    uint32_t per_call = task.values_per_call;
    for (uint32_t call = 0; call < task.value_count / per_call; call++) {
      double same = 0.0;
      double negated = 0.0;
      for (uint32_t index = call * per_call; index < (call + 1) * per_call; index++) {
        double output = value(index);
        double difference = fabs(output - task.expected[index]);
        double negated_difference = fabs(-output - task.expected[index]);
        if (isnan(difference)) {
          return NAN;
        }
        same = difference > same ? difference : same;
        negated = negated_difference > negated ? negated_difference : negated;
      }
      double difference = task.metric == Metric::normwise_sign_free && negated < same ? negated : same;
      double error = difference / task.scales[call] / epsilon;
      largest = error > largest ? error : largest;
    }
    return largest;
  }

  // Passes if the error of this answer is within the guard of `expected`.
  bool operator==(const Accuracy& expected) const { return error() <= expected.task.guard; }
};

// The `expected` argument of a check: prints the guard.
[[maybe_unused]] Accuracy guard_answer(const Task& task) { return Accuracy{.task = task}; }

[[maybe_unused]] Accuracy float_answer(const Task& task, const float* outputs, Layout layout) {
  return Accuracy{.task = task, .floats = outputs, .layout = layout};
}

[[maybe_unused]] Accuracy integer_answer(const Task& task, const int32_t* outputs) {
  return Accuracy{.task = task, .integers = outputs};
}

// hilshare/run.h prints an answer through this overload: the error, or the guard, as "%.2f",
// and NaN as "NaN", the same text as the Rust apps. 65 is answer_size of hilshare/run.h.
[[maybe_unused]] void format_answer(char (&printed)[65], const Accuracy& answer) {
  double error = answer.error();
  if (isnan(error)) {
    snprintf(printed, sizeof(printed), "NaN");
  } else {
    snprintf(printed, sizeof(printed), "%.2f", error);
  }
}

}  // namespace

#endif
