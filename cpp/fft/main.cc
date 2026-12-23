// The FFT checks: a 256-point real FFT and a 256-point complex FFT with kissfft and CMSIS-DSP, 4
// calls each. The error of a call is max |X − X_f64| / max(|re|, |im| of X_f64), in f32 epsilons.

#include "hilshare/run.h"

#include "accuracy.h"
#include "arm_const_structs.h"
#include "arm_math.h"
#include "inputs.h"
#include "kiss_fft.h"
#include "kiss_fftr.h"

static_assert(answer_size == 65);

// The CFFT tables of arm_rfft_fast_init_256_f32 (128 points) and of the complex check (256
// points). The Makefile leaves out arm_const_structs.c, so these two are the only ones in flash.
const arm_cfft_instance_f32 arm_cfft_sR_f32_len128 = {128, twiddleCoef_128, armBitRevIndexTable128,
                                                      ARMBITREVINDEXTABLE_128_TABLE_LENGTH};
const arm_cfft_instance_f32 arm_cfft_sR_f32_len256 = {256, twiddleCoef_256, armBitRevIndexTable256,
                                                      ARMBITREVINDEXTABLE_256_TABLE_LENGTH};

namespace {

constexpr uint32_t fft_length = 256;
constexpr uint32_t work_length = 2048;
constexpr uint32_t output_length = 2048;
float work[work_length];
float output[output_length];

// Set up before the first check, so no check pays for the twiddles or a malloc.
arm_rfft_fast_instance_f32 rfft_instance;
alignas(8) char kissfft_real_memory[3072];
alignas(8) char kissfft_complex_memory[2560];
kiss_fftr_cfg kissfft_real = nullptr;
kiss_fft_cfg kissfft_complex = nullptr;

// Copies `count` inputs to the start of work, off the clock.
void load(const float* inputs, uint32_t count) {
  for (uint32_t index = 0; index < count; index++) work[index] = inputs[index];
}

// Loads `inputs` before each run, then times `function`, which returns the answer.
template <typename Function>
void check_on_inputs(Run& run, const char* name, const Task& task, const float* inputs, uint32_t count,
                     Function function) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load(inputs, count);
        return NoInput{};
      },
      [=](NoInput&) { return function(); });
}

constexpr Task empty_loop_task{.expected = empty_loop_expected, .value_count = 32, .values_per_call = 1,
                               .metric = Metric::ulp, .guard = empty_loop_guard_ulps};
// 129 bins of (re, im) for each call.
constexpr Task real_fft_task{.expected = real_fft_256_expected, .scales = real_fft_256_scales,
                             .value_count = call_count * (fft_length + 2), .values_per_call = fft_length + 2,
                             .metric = Metric::normwise, .guard = fft_guard_epsilons};
// 256 bins of (re, im) for each call.
constexpr Task complex_fft_task{.expected = complex_fft_256_expected, .scales = complex_fft_256_scales,
                                .value_count = call_count * 2 * fft_length, .values_per_call = 2 * fft_length,
                                .metric = Metric::normwise, .guard = fft_guard_epsilons};

}  // namespace

int main() {
  arm_rfft_fast_init_256_f32(&rfft_instance);
  size_t length = sizeof(kissfft_real_memory);
  kissfft_real = kiss_fftr_alloc(fft_length, 0, kissfft_real_memory, &length);
  if (kissfft_real == nullptr) {
    printf("kissfft needs %u bytes: raise the buffer in main.cc\n", static_cast<unsigned>(length));
    return 1;
  }
  length = sizeof(kissfft_complex_memory);
  kissfft_complex = kiss_fft_alloc(fft_length, 0, kissfft_complex_memory, &length);
  if (kissfft_complex == nullptr) {
    printf("kissfft needs %u bytes: raise the buffer in main.cc\n", static_cast<unsigned>(length));
    return 1;
  }

  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  check_on_inputs(run, "empty_loop", empty_loop_task, empty_loop_inputs, 32, [] {
    for (uint32_t index = 0; index < 32; index++) output[index] = work[index];
    return float_answer(empty_loop_task, output, Layout::same);
  });

  // kiss_fftr writes 129 kiss_fft_cpx (re, im) for each call.
  check_on_inputs(run, "real_fft_256_kissfft", real_fft_task, real_fft_256_inputs, call_count * fft_length, [] {
    for (uint32_t call = 0; call < call_count; call++) {
      kiss_fftr(kissfft_real, work + fft_length * call,
                reinterpret_cast<kiss_fft_cpx*>(output + (fft_length + 2) * call));
    }
    return float_answer(real_fft_task, output, Layout::same);
  });
  // arm_rfft_fast_f32 packs the real DC and Nyquist bins into the first two floats, then bins 1
  // to 127. It also overwrites its input, so the setup reloads work before each run.
  check_on_inputs(run, "real_fft_256_cmsis_dsp", real_fft_task, real_fft_256_inputs, call_count * fft_length, [] {
    for (uint32_t call = 0; call < call_count; call++) {
      arm_rfft_fast_f32(&rfft_instance, work + fft_length * call, output + fft_length * call, 0);
    }
    return float_answer(real_fft_task, output, Layout::packed_spectrum);
  });

  check_on_inputs(run, "complex_fft_256_kissfft", complex_fft_task, complex_fft_256_inputs,
                  call_count * 2 * fft_length, [] {
                    for (uint32_t call = 0; call < call_count; call++) {
                      kiss_fft(kissfft_complex, reinterpret_cast<const kiss_fft_cpx*>(work + 2 * fft_length * call),
                               reinterpret_cast<kiss_fft_cpx*>(output + 2 * fft_length * call));
                    }
                    return float_answer(complex_fft_task, output, Layout::same);
                  });
  // In place, with the bit reversal at the end (the last argument 1).
  check_on_inputs(run, "complex_fft_256_cmsis_dsp", complex_fft_task, complex_fft_256_inputs,
                  call_count * 2 * fft_length, [] {
                    for (uint32_t call = 0; call < call_count; call++) {
                      arm_cfft_f32(&arm_cfft_sR_f32_len256, work + 2 * fft_length * call, 0, 1);
                    }
                    return float_answer(complex_fft_task, work, Layout::same);
                  });
  finish_run(run);
  return 0;
}
