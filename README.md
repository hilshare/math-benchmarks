# HILShare math benchmarks

[![Tested on HILShare](https://img.shields.io/badge/tested_on-HILShare-2457c5)](https://hilshare.dev)
[![Board](https://github.com/hilshare/math-benchmarks/actions/workflows/board.yml/badge.svg)](https://github.com/hilshare/math-benchmarks/actions/workflows/board.yml)

How fast, and how accurate, are the math libraries people actually use on microcontrollers? I run
14 of them, Rust and C/C++, on the five dev boards on my desk: a Nucleo-F411RE, a Raspberry Pi
Pico 2, a XIAO ESP32-C3, an nRF52840-DK and a Nucleo-H753ZI. That's Arm Cortex-M4, Cortex-M33 and
Cortex-M7, plus the RISC-V core of the XIAO, which has no FPU at all.

The same figures are on [the results page](https://hilshare.github.io/math-benchmarks/) too, as
bar charts with all five boards side by side.

| Category | What it times | Rust | C and C++ |
|---|---|---|---|
| Scalar | sqrt, sin, cos, atan2, exp, ln | [`libm`](rust/scalar), [`micromath`](rust/scalar) | [newlib](cpp/scalar), [CMSIS-DSP](cpp/scalar) |
| Geometry | cross product, normalize, quaternions, 3×3 matrices, slerp | [`glam`, `nalgebra`, `micromath`](rust/geometry) | [glm, cglm, Eigen, CMSIS-DSP](cpp/geometry) |
| Linear algebra | 9×9 product, inverse and Cholesky solve, a 64-element dot product | [`nalgebra`, `faer`](rust/linear-algebra) | [Eigen, CMSIS-DSP](cpp/linear-algebra) |
| FFT | real and complex FFT of 256 points | [`microfft`](rust/fft) | [kissfft, CMSIS-DSP](cpp/fft) |
| Fixed point | Q16.16 multiply, divide, dot product, sqrt, against plain `f32` | [`fixed`](rust/fixed-point) | [libfixmath](cpp/fixed-point) |

## How a check works

Each check runs one task with one library, say `sin_libm`, over the same set of inputs (32 calls,
or 8 for the 9×9 tasks and 4 for the FFTs). It runs once to warm up the caches, then 5 more times
on the cycle counter. The tables give the mean time of one call.

Every output is compared with an f64 answer that a small generator in [`generator/`](generator)
works out ahead of time, and the tables give the worst error over all calls and boards:

- scalar: ULPs, the distance in f32 steps from the exact answer (0.5 is as good as it gets);
- geometry, linear algebra and FFT: the worst error of a call over the size of its answer, in
  units of f32 epsilon (2⁻²³);
- fixed point: Q16.16 steps (2⁻¹⁶).

A check only fails if its answer is plain wrong (a broken build or a wrong call), so a fast, rough
library like `micromath` still passes. The error column is where you compare.

## The figures

From [one run on 2026-12-24](https://github.com/hilshare/math-benchmarks/actions/runs/51613181831). Times are in microseconds for one call.

#### Scalar

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ULP) |
|---|---|---:|---:|---:|---:|---:|---:|
| `sqrt_libm` | Rust | 0.706 | 0.624 | 1.1 | 1.15 | 0.153 | 0.48 |
| `sqrt_micromath` | Rust | 0.13 | 0.179 | 0.249 | 0.282 | 0.0262 | 662,144.04 |
| `sin_libm` | Rust | 18.8 | 11.5 | 11.4 | 32.5 | 0.257 | 0.44 |
| `sin_micromath` | Rust | 0.433 | 0.546 | 8.14 | 0.918 | 0.116 | 126,790.32 |
| `cos_libm` | Rust | 19 | 11.6 | 11.5 | 31 | 0.261 | 0.49 |
| `cos_micromath` | Rust | 0.437 | 0.34 | 7.14 | 0.708 | 0.124 | 128,142.18 |
| `atan2_libm` | Rust | 1.66 | 1 | 10 | 2.83 | 0.353 | 0.57 |
| `atan2_micromath` | Rust | 0.545 | 0.906 | 6.4 | 0.884 | 0.13 | 134,021.29 |
| `exp_libm` | Rust | 1.18 | 0.764 | 10.5 | 2.03 | 0.271 | 0.59 |
| `exp_micromath` | Rust | 0.923 | 0.655 | 12.4 | 1.48 | 0.287 | 0.79 |
| `ln_libm` | Rust | 0.822 | 0.543 | 11.4 | 1.38 | 0.207 | 0.48 |
| `ln_micromath` | Rust | 0.926 | 1.01 | 8.72 | 1.88 | 0.31 | 718.33 |
| `sqrt_newlib` | C++ | 0.223 | 0.144 | 4.76 | 0.347 | 0.0456 | 0.48 |
| `sqrt_cmsis_dsp` | C++ | 0.343 | 0.217 | 5.02 | 0.547 | 0.0981 | 0.48 |
| `sin_newlib` | C++ | 1.23 | 0.844 | 16 | 2.3 | 0.297 | 1.00 |
| `sin_cmsis_dsp` | C++ | 0.635 | 0.42 | 6.99 | 1.09 | 0.172 | 308.04 |
| `cos_newlib` | C++ | 1.22 | 0.726 | 16 | 2.17 | 0.309 | 0.74 |
| `cos_cmsis_dsp` | C++ | 0.658 | 0.438 | 7.45 | 1.13 | 0.17 | 312.32 |
| `atan2_newlib` | C++ | 1.99 | 1.21 | 21.5 | 3.45 | 0.407 | 0.57 |
| `atan2_cmsis_dsp` | C++ | 1.3 | 0.794 | 15.9 | 2.21 | 0.36 | 2.47 |
| `exp_newlib` | C++ | 1.61 | 0.956 | 17.2 | 2.95 | 0.258 | 0.59 |
| `exp_cmsis_dsp` | C++ | 1.42 | 0.869 | 17.1 | 2.53 | 0.21 | 0.59 |
| `ln_newlib` | C++ | 1.41 | 0.955 | 18.3 | 2.49 | 0.245 | 0.48 |
| `ln_cmsis_dsp` | C++ | 1.27 | 0.849 | 18.1 | 2.26 | 0.2 | 0.48 |

#### Geometry

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ε) |
|---|---|---:|---:|---:|---:|---:|---:|
| `cross_glam` | Rust | 0.245 | 0.143 | 4.35 | 0.385 | 0.05 | 0.71 |
| `cross_nalgebra` | Rust | 0.245 | 0.143 | 4.34 | 0.393 | 0.05 | 0.71 |
| `cross_micromath` | Rust | 0.244 | 0.609 | 4.34 | 0.384 | 0.05 | 0.71 |
| `normalize_glam` | Rust | 0.93 | 0.662 | 5.3 | 1.51 | 0.203 | 0.75 |
| `normalize_nalgebra` | Rust | 1.17 | 0.841 | 5.48 | 1.89 | 0.271 | 0.75 |
| `normalize_micromath` | Rust | 0.707 | 0.67 | 5.13 | 1.12 | 0.168 | 434,320.54 |
| `quaternion_product_glam` | Rust | 0.529 | 0.353 | 13.8 | 0.834 | 0.0963 | 0.98 |
| `quaternion_product_nalgebra` | Rust | 0.53 | 0.334 | 13.8 | 0.831 | 0.105 | 0.98 |
| `quaternion_product_micromath` | Rust | 0.53 | 0.397 | 13.8 | 0.851 | 0.105 | 0.98 |
| `rotate_vector_glam` | Rust | 0.71 | 0.587 | 18.6 | 1.14 | 0.113 | 1.15 |
| `rotate_vector_nalgebra` | Rust | 0.65 | 0.332 | 15.3 | 1.02 | 0.0984 | 1.21 |
| `rotate_vector_micromath` | Rust | 0.826 | 0.438 | 23.3 | 1.31 | 0.136 | 1.19 |
| `quaternion_to_matrix_glam` | Rust | 0.457 | 0.607 | 13 | 0.714 | 0.0638 | 0.99 |
| `quaternion_to_matrix_nalgebra` | Rust | 0.517 | 0.327 | 16 | 0.818 | 0.0803 | 0.82 |
| `product_3x3_glam` | Rust | 1.11 | 0.631 | 22.4 | 1.76 | 0.183 | 1.03 |
| `product_3x3_nalgebra` | Rust | 1.11 | 0.708 | 22.3 | 1.8 | 0.191 | 1.03 |
| `inverse_3x3_glam` | Rust | 0.9 | 0.858 | 19.7 | 1.4 | 0.17 | 2.50 |
| `inverse_3x3_nalgebra` | Rust | 2.16 | 1.74 | 21.8 | 3.38 | 0.53 | 3.84 |
| `slerp_glam` | Rust | 58.1 | 35.9 | 57.1 | 97.6 | 1.37 | 1.38 |
| `slerp_nalgebra` | Rust | 40.3 | 24.7 | 51 | 67.6 | 1.27 | 1.03 |
| `cross_glm` | C++ | 0.271 | 0.194 | 6.47 | 0.428 | 0.0394 | 0.71 |
| `cross_cglm` | C++ | 0.32 | 0.18 | 6.44 | 0.548 | 0.0425 | 0.71 |
| `cross_eigen` | C++ | 0.32 | 0.194 | 6.64 | 0.501 | 0.0419 | 0.71 |
| `normalize_glm` | C++ | 0.541 | 0.376 | 11.3 | 0.847 | 0.138 | 0.85 |
| `normalize_cglm` | C++ | 0.587 | 0.399 | 11.5 | 0.944 | 0.147 | 0.85 |
| `normalize_eigen` | C++ | 0.84 | 0.565 | 12 | 1.31 | 0.222 | 0.65 |
| `quaternion_product_glm` | C++ | 0.58 | 0.639 | 19.3 | 0.96 | 0.0688 | 0.98 |
| `quaternion_product_cglm` | C++ | 0.601 | 0.387 | 19.4 | 0.938 | 0.0694 | 0.98 |
| `quaternion_product_eigen` | C++ | 0.58 | 0.396 | 19.3 | 0.906 | 0.0722 | 0.98 |
| `quaternion_product_cmsis_dsp` | C++ | 1.23 | 0.85 | 19.4 | 1.88 | 0.183 | 0.98 |
| `rotate_vector_glm` | C++ | 0.582 | 0.532 | 20.2 | 0.958 | 0.0794 | 1.52 |
| `rotate_vector_cglm` | C++ | 1.24 | 0.821 | 37.9 | 1.98 | 0.297 | 2.42 |
| `rotate_vector_eigen` | C++ | 0.6 | 0.441 | 20.1 | 0.941 | 0.139 | 1.67 |
| `quaternion_to_matrix_glm` | C++ | 0.862 | 0.52 | 18.3 | 1.36 | 0.14 | 0.99 |
| `quaternion_to_matrix_cglm` | C++ | 1.25 | 0.775 | 28.1 | 1.99 | 0.263 | 5.09 |
| `quaternion_to_matrix_eigen` | C++ | 0.681 | 0.434 | 15.8 | 1.06 | 0.1 | 0.99 |
| `quaternion_to_matrix_cmsis_dsp` | C++ | 0.922 | 0.584 | 18.9 | 1.68 | 0.167 | 0.93 |
| `product_3x3_glm` | C++ | 1.08 | 0.638 | 31.2 | 1.7 | 0.16 | 1.03 |
| `product_3x3_cglm` | C++ | 1.09 | 0.725 | 31.2 | 1.71 | 0.16 | 1.03 |
| `product_3x3_eigen` | C++ | 1.09 | 0.671 | 31.3 | 1.71 | 0.167 | 0.90 |
| `product_3x3_cmsis_dsp` | C++ | 1.36 | 1.02 | 34.5 | 2.13 | 0.219 | 1.03 |
| `inverse_3x3_glm` | C++ | 0.9 | 0.66 | 31 | 1.42 | 0.164 | 4.39 |
| `inverse_3x3_cglm` | C++ | 0.902 | 0.67 | 31.2 | 1.42 | 0.162 | 2.50 |
| `inverse_3x3_eigen` | C++ | 0.901 | 0.654 | 30.8 | 1.41 | 0.154 | 2.72 |
| `inverse_3x3_cmsis_dsp` | C++ | 12.5 | 7.51 | 58.9 | 19.6 | 2.5 | 1.97 |
| `slerp_glm` | C++ | 7.57 | 4.62 | 82.7 | 12.9 | 1.76 | 1.31 |
| `slerp_cglm` | C++ | 5.87 | 3.76 | 72.6 | 10.1 | 1.35 | 1.18 |
| `slerp_eigen` | C++ | 5.64 | 3.68 | 70.2 | 9.42 | 1.34 | 1.55 |

#### Linear algebra

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ε) |
|---|---|---:|---:|---:|---:|---:|---:|
| `product_9x9_nalgebra` | Rust | 39.8 | 22.7 | 705 | 62.8 | 6.79 | 0.90 |
| `inverse_9x9_nalgebra` | Rust | 301 | 214 | 913 | 494 | 41.3 | 2.17 |
| `cholesky_solve_9x9_nalgebra` | Rust | 63.7 | 40 | 266 | 103 | 10.4 | 1.62 |
| `dot_product_64_nalgebra` | Rust | 4.19 | 2.17 | 68.8 | 6.74 | 0.716 | 0.27 |
| `product_9x9_faer` | Rust | 147 | 86.4 | — | 234 | 19.2 | 0.90 |
| `inverse_9x9_faer` | Rust | 539 | 683 | — | 882 | 86.1 | 2.34 |
| `cholesky_solve_9x9_faer` | Rust | 96.3 | 62.5 | — | 167 | 15.4 | 2.50 |
| `dot_product_64_faer` | Rust | 30.2 | 18 | — | 51 | 4.36 | 0.14 |
| `product_9x9_eigen` | C++ | 77.4 | 56.9 | 1,106 | 118 | 11.6 | 0.92 |
| `inverse_9x9_eigen` | C++ | 176 | 115 | 1,366 | 283 | 28 | 3.70 |
| `cholesky_solve_9x9_eigen` | C++ | 65.5 | 47.8 | 480 | 106 | 12.3 | 1.62 |
| `dot_product_64_eigen` | C++ | 5.92 | 3.29 | 84.4 | 9.26 | 1.14 | 0.37 |
| `product_9x9_cmsis_dsp` | C++ | 69 | 41.8 | 974 | 108 | 10.6 | 0.90 |
| `inverse_9x9_cmsis_dsp` | C++ | 170 | 99.5 | 1,408 | 265 | 31.2 | 5.40 |
| `cholesky_solve_9x9_cmsis_dsp` | C++ | 89.5 | 52.8 | 390 | 140 | 15.2 | 2.70 |
| `dot_product_64_cmsis_dsp` | C++ | 4.46 | 2.82 | 85.5 | 6.97 | 0.725 | 0.37 |

#### FFT

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ε) |
|---|---|---:|---:|---:|---:|---:|---:|
| `real_fft_256_microfft` | Rust | 143 | 190 | 2,708 | 260 | 21.6 | 0.82 |
| `complex_fft_256_microfft` | Rust | 274 | 776 | 4,678 | 506 | 46.1 | 1.04 |
| `real_fft_256_kissfft` | C++ | 226 | 144 | 3,328 | 355 | 32.4 | 0.54 |
| `real_fft_256_cmsis_dsp` | C++ | 163 | 148 | 3,218 | 263 | 23.2 | 0.55 |
| `complex_fft_256_kissfft` | C++ | 316 | 212 | 5,640 | 508 | 48 | 1.04 |
| `complex_fft_256_cmsis_dsp` | C++ | 250 | 196 | 4,731 | 399 | 37.4 | 0.85 |

#### Fixed point

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (LSB) |
|---|---|---:|---:|---:|---:|---:|---:|
| `multiply_fixed` | Rust | 0.126 | 0.11 | 0.111 | 0.194 | 0.0109 | 0.96 |
| `multiply_f32` | Rust | 0.0753 | 0.0406 | 0.423 | 0.142 | 0.00594 | 15.15 |
| `divide_fixed` | Rust | 2.35 | 1.72 | 1.45 | 3.71 | 0.41 | 1.00 |
| `divide_f32` | Rust | 0.185 | 0.149 | 0.748 | 0.305 | 0.0434 | 0.03 |
| `dot_product_16_fixed` | Rust | 1.97 | 1.06 | 1.5 | 3.06 | 0.162 | 10.88 |
| `dot_product_16_f32` | Rust | 0.941 | 0.963 | 15.8 | 1.49 | 0.179 | 1.38 |
| `sqrt_fixed` | Rust | 2.23 | 1.42 | 2 | 3.5 | 0.369 | 1.00 |
| `sqrt_f32` | Rust | 0.706 | 0.504 | 1.11 | 1.12 | 0.151 | 0.03 |
| `multiply_libfixmath` | C++ | 0.234 | 0.182 | 0.192 | 0.402 | 0.0425 | 0.47 |
| `multiply_f32` | C++ | 0.125 | 0.123 | 0.79 | 0.223 | 0.0163 | 15.15 |
| `divide_libfixmath` | C++ | 1.23 | 0.805 | 1.32 | 1.92 | 0.224 | 0.49 |
| `divide_f32` | C++ | 0.246 | 0.157 | 1.22 | 0.383 | 0.0528 | 0.03 |
| `dot_product_16_libfixmath` | C++ | 4.43 | 2.75 | 3.39 | 6.92 | 0.994 | 2.42 |
| `dot_product_16_f32` | C++ | 1.17 | 0.906 | 21.1 | 1.83 | 0.231 | 1.50 |
| `sqrt_libfixmath` | C++ | 2.29 | 1.51 | 1.38 | 3.59 | 0.437 | 0.49 |
| `sqrt_f32` | C++ | 0.225 | 0.138 | 4.55 | 0.35 | 0.0453 | 0.03 |

Before you compare these:

- The XIAO has no FPU, so its float math runs in software. The fixed-point table is where it gets
  to fight back.
- `faer` doesn't build for the XIAO: its sparse module needs atomics that the RISC-V core doesn't
  have, so its XIAO cells are empty.
- Rust gets the FPU from the hard-float targets with `target-cpu` set for each core. C++ uses
  `-mfloat-abi=softfp`, so a call into a library that isn't inlined moves its floats through
  integer registers, a `vmov` or two each way.
- Rust's `sqrt` without `std` is `libm::sqrtf`, in software. C++ `sqrtf` and CMSIS-DSP's
  `arm_sqrt_f32` are one `VSQRT` instruction on the Arm boards.
- `libm`'s `sinf` and `cosf` work in f64 inside, and f64 is software on every board but the
  H753. That's why they're slow on the Cortex-M4 and Cortex-M33 boards and fast on the H753.
- CMSIS-DSP's exp and ln are vector functions: one call does all 32 inputs. On a core without
  Helium, though, they just loop over newlib's `expf` and `logf`, so they time the same as newlib.
- On the XIAO, CMSIS-DSP builds its plain C code (there's no Arm core to tune for).
- Each library builds its own vector or matrix type from plain row-major floats in RAM, inside the
  timed part, the way you'd call it with your own arrays.
- The C++ apps build with `-O3`, `-flto` and `-fno-trapping-math`, so the C libraries inline
  into the checks, as Rust's do with fat LTO. newlib's math functions, `memcpy` and `memset`
  build from source with the same flags: the newlib that libtock-c ships is built with `-Os`,
  and its `memcpy` copies one byte at a time. It's the same newlib version and the same code,
  so the errors don't move. CMSIS-DSP gets `-DARM_MATH_LOOPUNROLL`, the default of its CMake
  build.
- I tried `-funroll-loops -falign-loops=16` on the C++ apps as well, in
  [a second run](https://github.com/hilshare/math-benchmarks/actions/runs/51615699457). They
  made `product_9x9_eigen` on the Pi Pico 2 62% slower, so they're out.
- No `-ffast-math` on either side: it lets the compiler change results, and then the error
  column stops meaning anything.
- Rust is stable 1.92. A nightly toolchain could make `libm::sqrtf` one `VSQRT` and build
  `core` for the exact CPU, but most people use stable, so the figures do too.
- The clocks: Nucleo-F411RE 100 MHz, Pi Pico 2 150 MHz, XIAO ESP32-C3 160 MHz, nRF52840-DK
  64 MHz, Nucleo-H753ZI 400 MHz.
- These are real boards, so the next run gives figures that are a little different.

## Build on your own machine

- Rust: install elf2tab 0.13.0 (`cargo install elf2tab --version 0.13.0 --locked`). From an app's
  folder, run `./build-tab.sh`. The TAB is `target/tab/<name>.tab`.
- C++: install `arm-none-eabi-gcc` and `riscv64-unknown-elf-gcc` (GCC 13, as on Ubuntu 24.04),
  `unzip`, `curl` and elf2tab 0.13.0. From an app's folder, run `./fetch-dependencies.sh`, then
  `./build-tab.sh`. The TAB is `build/<name>.tab`.
- New inputs: `cargo run --release` in `generator/` writes every `inputs.rs` and `inputs.h`.

Each app is a copy of `board/` from [hilshare/template-rust](https://github.com/hilshare/template-rust)
or [hilshare/template-cpp](https://github.com/hilshare/template-cpp), and its README lists what
changed. Each app is a [Tock](https://github.com/tock/tock) app; Tock keeps each app in its own
memory, so a crash only stops the app.

## Licence

Apache License 2.0, in [LICENSE](LICENSE). The libraries keep their own licences.
