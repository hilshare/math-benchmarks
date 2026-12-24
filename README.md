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

From [one run on 2026-12-23](https://github.com/hilshare/math-benchmarks/actions/runs/51464990561). Times are in microseconds for one call.

#### Scalar

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ULP) |
|---|---|---:|---:|---:|---:|---:|---:|
| `empty_loop` | Rust | 0.0778 | 0.144 | 0.162 | 0.116 | 0.0106 | 0.00 |
| `sqrt_libm` | Rust | 0.724 | 0.552 | 1.11 | 1.19 | 0.153 | 0.48 |
| `sqrt_micromath` | Rust | 0.128 | 0.106 | 0.241 | 0.277 | 0.0253 | 662,144.04 |
| `sin_libm` | Rust | 19.1 | 11.6 | 11.4 | 31.2 | 0.257 | 0.44 |
| `sin_micromath` | Rust | 0.434 | 0.584 | 8.05 | 0.914 | 0.116 | 126,790.32 |
| `cos_libm` | Rust | 19.2 | 11.6 | 11.5 | 31 | 0.261 | 0.49 |
| `cos_micromath` | Rust | 0.44 | 0.331 | 7.06 | 0.71 | 0.123 | 128,142.18 |
| `atan2_libm` | Rust | 1.64 | 1 | 10.1 | 2.84 | 0.347 | 0.57 |
| `atan2_micromath` | Rust | 0.531 | 0.733 | 6.41 | 0.849 | 0.13 | 134,021.29 |
| `exp_libm` | Rust | 1.19 | 0.727 | 10.4 | 2.01 | 0.271 | 0.59 |
| `exp_micromath` | Rust | 0.926 | 0.651 | 12.4 | 1.48 | 0.287 | 0.79 |
| `ln_libm` | Rust | 0.827 | 0.529 | 11.5 | 1.3 | 0.207 | 0.48 |
| `ln_micromath` | Rust | 0.926 | 1.1 | 8.7 | 1.87 | 0.31 | 718.33 |
| `empty_loop` | C++ | 0.271 | 0.154 | 0.0272 | 0.614 | 0.0362 | 0.00 |
| `sqrt_newlib` | C++ | 0.23 | 0.14 | 4.48 | 0.359 | 0.0472 | 0.48 |
| `sqrt_cmsis_dsp` | C++ | 0.344 | 0.217 | 4.76 | 0.536 | 0.0741 | 0.48 |
| `sin_newlib` | C++ | 1.73 | 1.11 | 16.2 | 3.24 | 0.37 | 1.00 |
| `sin_cmsis_dsp` | C++ | 0.636 | 0.436 | 6.95 | 1.22 | 0.172 | 308.04 |
| `cos_newlib` | C++ | 1.74 | 1.07 | 16.3 | 2.88 | 0.354 | 0.74 |
| `cos_cmsis_dsp` | C++ | 0.659 | 0.422 | 7.37 | 1.12 | 0.171 | 312.32 |
| `atan2_newlib` | C++ | 2.36 | 1.47 | 21.5 | 4.03 | 0.498 | 0.57 |
| `atan2_cmsis_dsp` | C++ | 1.3 | 0.855 | 16 | 2.26 | 0.357 | 2.47 |
| `exp_newlib` | C++ | 1.87 | 1.16 | 17.3 | 3.36 | 0.274 | 0.59 |
| `exp_cmsis_dsp` | C++ | 1.87 | 1.14 | 17.3 | 3.4 | 0.278 | 0.59 |
| `ln_newlib` | C++ | 1.61 | 1.03 | 18.5 | 2.69 | 0.264 | 0.48 |
| `ln_cmsis_dsp` | C++ | 1.62 | 1.03 | 18.5 | 2.86 | 0.263 | 0.48 |

#### Geometry

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ε) |
|---|---|---:|---:|---:|---:|---:|---:|
| `empty_loop` | Rust | 0.0781 | 0.144 | 0.167 | 0.117 | 0.0106 | 0.00 |
| `cross_glam` | Rust | 0.261 | 0.143 | 4.35 | 0.418 | 0.0497 | 0.71 |
| `cross_nalgebra` | Rust | 0.26 | 0.18 | 4.34 | 0.412 | 0.0497 | 0.71 |
| `cross_micromath` | Rust | 0.261 | 0.297 | 4.35 | 0.422 | 0.0497 | 0.71 |
| `normalize_glam` | Rust | 0.96 | 0.67 | 5.33 | 1.54 | 0.203 | 0.75 |
| `normalize_nalgebra` | Rust | 1.2 | 0.83 | 5.5 | 1.85 | 0.271 | 0.75 |
| `normalize_micromath` | Rust | 0.71 | 0.643 | 5.13 | 1.13 | 0.168 | 434,320.54 |
| `quaternion_product_glam` | Rust | 0.565 | 0.352 | 13.8 | 0.889 | 0.0966 | 0.98 |
| `quaternion_product_nalgebra` | Rust | 0.561 | 0.334 | 13.8 | 0.879 | 0.105 | 0.98 |
| `quaternion_product_micromath` | Rust | 0.56 | 0.579 | 13.8 | 0.883 | 0.105 | 0.98 |
| `rotate_vector_glam` | Rust | 0.626 | 0.682 | 18.6 | 1.03 | 0.113 | 1.15 |
| `rotate_vector_nalgebra` | Rust | 0.581 | 0.332 | 15.3 | 0.948 | 0.1 | 1.21 |
| `rotate_vector_micromath` | Rust | 0.741 | 0.477 | 23.3 | 1.16 | 0.137 | 1.19 |
| `quaternion_to_matrix_glam` | Rust | 0.517 | 0.737 | 12.9 | 0.816 | 0.0638 | 0.99 |
| `quaternion_to_matrix_nalgebra` | Rust | 0.575 | 0.324 | 15.9 | 0.923 | 0.0788 | 0.82 |
| `product_3x3_glam` | Rust | 1.26 | 0.636 | 22.5 | 1.99 | 0.186 | 1.03 |
| `product_3x3_nalgebra` | Rust | 1.26 | 0.682 | 22.4 | 1.99 | 0.194 | 1.03 |
| `inverse_3x3_glam` | Rust | 0.97 | 0.75 | 19.7 | 1.5 | 0.17 | 2.50 |
| `inverse_3x3_nalgebra` | Rust | 2.07 | 1.74 | 21.9 | 3.25 | 0.53 | 3.84 |
| `slerp_glam` | Rust | 58.6 | 43.9 | 57.2 | 96 | 1.38 | 1.38 |
| `slerp_nalgebra` | Rust | 40.6 | 24.4 | 50.2 | 66.9 | 1.26 | 1.03 |
| `empty_loop` | C++ | 0.27 | 0.164 | 0.0353 | 0.42 | 0.0338 | 0.00 |
| `cross_glm` | C++ | 0.264 | 0.211 | 6.43 | 0.415 | 0.0391 | 0.71 |
| `cross_cglm` | C++ | 0.313 | 0.225 | 6.44 | 0.494 | 0.0403 | 0.71 |
| `cross_eigen` | C++ | 0.313 | 0.196 | 6.44 | 0.494 | 0.0409 | 0.71 |
| `normalize_glm` | C++ | 0.535 | 0.422 | 11.2 | 0.844 | 0.135 | 0.85 |
| `normalize_cglm` | C++ | 0.579 | 0.429 | 11.4 | 0.936 | 0.146 | 0.85 |
| `normalize_eigen` | C++ | 0.815 | 0.637 | 12 | 1.27 | 0.22 | 0.65 |
| `quaternion_product_glm` | C++ | 0.578 | 0.483 | 19.2 | 0.903 | 0.07 | 0.98 |
| `quaternion_product_cglm` | C++ | 0.594 | 0.463 | 19.2 | 0.927 | 0.0684 | 0.98 |
| `quaternion_product_eigen` | C++ | 0.573 | 0.484 | 19.1 | 0.898 | 0.0719 | 0.98 |
| `quaternion_product_cmsis_dsp` | C++ | 1.2 | 1.28 | 19.5 | 1.82 | 0.183 | 0.98 |
| `rotate_vector_glm` | C++ | 0.574 | 0.415 | 20 | 0.898 | 0.0794 | 1.52 |
| `rotate_vector_cglm` | C++ | 1.24 | 0.855 | 37.6 | 1.98 | 0.279 | 2.42 |
| `rotate_vector_eigen` | C++ | 0.599 | 0.448 | 19.9 | 0.939 | 0.139 | 1.67 |
| `quaternion_to_matrix_glm` | C++ | 0.736 | 0.657 | 18.2 | 1.16 | 0.139 | 0.99 |
| `quaternion_to_matrix_cglm` | C++ | 1.25 | 0.888 | 27.6 | 1.98 | 0.262 | 5.09 |
| `quaternion_to_matrix_eigen` | C++ | 0.679 | 0.482 | 15.7 | 1.06 | 0.101 | 0.99 |
| `quaternion_to_matrix_cmsis_dsp` | C++ | 0.895 | 0.659 | 18.7 | 1.4 | 0.16 | 0.93 |
| `product_3x3_glm` | C++ | 1.09 | 0.73 | 31 | 1.7 | 0.159 | 1.03 |
| `product_3x3_cglm` | C++ | 0.984 | 0.725 | 31.1 | 1.55 | 0.158 | 1.03 |
| `product_3x3_eigen` | C++ | 1.09 | 0.719 | 31 | 1.76 | 0.167 | 0.90 |
| `product_3x3_cmsis_dsp` | C++ | 1.35 | 0.925 | 34.6 | 2.11 | 0.218 | 1.03 |
| `inverse_3x3_glm` | C++ | 0.901 | 0.672 | 30.8 | 1.42 | 0.163 | 4.39 |
| `inverse_3x3_cglm` | C++ | 0.899 | 0.757 | 30.7 | 1.41 | 0.163 | 2.50 |
| `inverse_3x3_eigen` | C++ | 0.899 | 0.702 | 30.5 | 1.41 | 0.154 | 2.72 |
| `inverse_3x3_cmsis_dsp` | C++ | 12.6 | 7.51 | 58.4 | 19.6 | 2.51 | 1.97 |
| `slerp_glm` | C++ | 6.91 | 4.14 | 83.7 | 11.4 | 1.66 | 1.31 |
| `slerp_cglm` | C++ | 5.21 | 3.2 | 73.9 | 9.08 | 1.25 | 1.18 |
| `slerp_eigen` | C++ | 4.9 | 3.14 | 71.5 | 8.16 | 1.24 | 1.55 |

#### Linear algebra

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ε) |
|---|---|---:|---:|---:|---:|---:|---:|
| `empty_loop` | Rust | 0.0778 | 0.173 | 0.15 | 0.117 | 0.0122 | 0.00 |
| `product_9x9_nalgebra` | Rust | 39.9 | 23.2 | 704 | 63.8 | 6.79 | 0.90 |
| `inverse_9x9_nalgebra` | Rust | 298 | 209 | 914 | 494 | 41.3 | 2.17 |
| `cholesky_solve_9x9_nalgebra` | Rust | 63.8 | 40.7 | 267 | 103 | 10.4 | 1.62 |
| `dot_product_64_nalgebra` | Rust | 4.19 | 3.14 | 69 | 6.75 | 0.719 | 0.27 |
| `product_9x9_faer` | Rust | 147 | 88.5 | — | 230 | 19.2 | 0.90 |
| `inverse_9x9_faer` | Rust | 538 | 678 | — | 889 | 86.6 | 2.34 |
| `cholesky_solve_9x9_faer` | Rust | 96.4 | 64 | — | 167 | 15.4 | 2.50 |
| `dot_product_64_faer` | Rust | 30.2 | 18.7 | — | 47.7 | 4.36 | 0.14 |
| `empty_loop` | C++ | 0.268 | 0.147 | 0.0437 | 0.417 | 0.0294 | 0.00 |
| `product_9x9_eigen` | C++ | 96.5 | 69.2 | 1,116 | 150 | 13.7 | 0.92 |
| `inverse_9x9_eigen` | C++ | 226 | 152 | 1,368 | 358 | 33 | 3.70 |
| `cholesky_solve_9x9_eigen` | C++ | 81.3 | 67.1 | 477 | 129 | 13.7 | 1.62 |
| `dot_product_64_eigen` | C++ | 5.92 | 3.43 | 85.2 | 9.25 | 1.14 | 0.37 |
| `product_9x9_cmsis_dsp` | C++ | 41.6 | 25.4 | 961 | 65.1 | 7.69 | 0.90 |
| `inverse_9x9_cmsis_dsp` | C++ | 182 | 107 | 1,412 | 284 | 32.3 | 5.40 |
| `cholesky_solve_9x9_cmsis_dsp` | C++ | 75.1 | 44.4 | 402 | 124 | 11.4 | 2.70 |
| `dot_product_64_cmsis_dsp` | C++ | 5.38 | 4.05 | 88.8 | 8.38 | 1.16 | 0.37 |

#### FFT

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (ε) |
|---|---|---:|---:|---:|---:|---:|---:|
| `empty_loop` | Rust | 0.0784 | 0.147 | 0.148 | 0.115 | 0.0106 | 0.00 |
| `real_fft_256_microfft` | Rust | 143 | 187 | 2,710 | 261 | 21.6 | 0.82 |
| `complex_fft_256_microfft` | Rust | 274 | 794 | 4,679 | 507 | 46.2 | 1.04 |
| `empty_loop` | C++ | 0.268 | 0.147 | 0.03 | 0.418 | 0.0284 | 0.00 |
| `real_fft_256_kissfft` | C++ | 226 | 153 | 3,326 | 355 | 32.4 | 0.54 |
| `real_fft_256_cmsis_dsp` | C++ | 163 | 127 | 3,217 | 263 | 23.2 | 0.55 |
| `complex_fft_256_kissfft` | C++ | 316 | 212 | 5,640 | 508 | 48 | 1.04 |
| `complex_fft_256_cmsis_dsp` | C++ | 250 | 218 | 4,731 | 399 | 37.4 | 0.85 |

#### Fixed point

| Check | Language | Nucleo-F411RE | Pi Pico 2 | XIAO ESP32-C3 | nRF52840-DK | Nucleo-H753ZI | Largest error (LSB) |
|---|---|---:|---:|---:|---:|---:|---:|
| `empty_loop` | Rust | 0.0781 | 0.154 | 0.155 | 0.115 | 0.0112 | 0.00 |
| `multiply_fixed` | Rust | 0.126 | 0.109 | 0.112 | 0.187 | 0.0109 | 0.96 |
| `multiply_f32` | Rust | 0.0656 | 0.0356 | 0.42 | 0.129 | 0.00594 | 15.15 |
| `divide_fixed` | Rust | 2.36 | 1.68 | 1.38 | 3.71 | 0.402 | 1.00 |
| `divide_f32` | Rust | 0.186 | 0.139 | 0.739 | 0.303 | 0.0434 | 0.03 |
| `dot_product_16_fixed` | Rust | 1.97 | 1.1 | 1.5 | 3.06 | 0.151 | 10.88 |
| `dot_product_16_f32` | Rust | 0.942 | 0.708 | 15.8 | 1.48 | 0.179 | 1.38 |
| `sqrt_fixed` | Rust | 2.22 | 1.43 | 2 | 3.51 | 0.368 | 1.00 |
| `sqrt_f32` | Rust | 0.707 | 0.504 | 1.12 | 1.13 | 0.151 | 0.03 |
| `empty_loop` | C++ | 0.271 | 0.149 | 0.0291 | 0.612 | 0.0369 | 0.00 |
| `multiply_libfixmath` | C++ | 0.232 | 0.168 | 0.182 | 0.39 | 0.0453 | 0.47 |
| `multiply_f32` | C++ | 0.124 | 0.0822 | 0.795 | 0.198 | 0.0163 | 15.15 |
| `divide_libfixmath` | C++ | 1.23 | 0.817 | 1.33 | 1.97 | 0.221 | 0.49 |
| `divide_f32` | C++ | 0.248 | 0.154 | 1.22 | 0.384 | 0.0528 | 0.03 |
| `dot_product_16_libfixmath` | C++ | 4.43 | 2.79 | 3.39 | 6.92 | 0.99 | 2.42 |
| `dot_product_16_f32` | C++ | 1.17 | 0.958 | 21.2 | 1.83 | 0.212 | 1.50 |
| `sqrt_libfixmath` | C++ | 2.29 | 1.49 | 1.49 | 3.59 | 0.435 | 0.49 |
| `sqrt_f32` | C++ | 0.227 | 0.142 | 4.48 | 0.352 | 0.0453 | 0.03 |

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
- The C++ apps build with `-flto`, so the C libraries inline into the checks, as Rust's do with
  fat LTO.
- These are real boards, so the next run gives figures that are a little different.

## Build on your own machine

- Rust: install elf2tab 0.13.0 (`cargo install elf2tab --version 0.13.0 --locked`). From an app's
  folder, run `./build-tab.sh`. The TAB is `target/tab/<name>.tab`.
- C++: install `arm-none-eabi-gcc` and `riscv64-unknown-elf-gcc` (GCC 13, as on Ubuntu 24.04),
  `unzip` and elf2tab 0.13.0. From an app's folder, run `./fetch-dependencies.sh`, then
  `./build-tab.sh`. The TAB is `build/<name>.tab`.
- New inputs: `cargo run --release` in `generator/` writes every `inputs.rs` and `inputs.h`.

Each app is a copy of `board/` from [hilshare/template-rust](https://github.com/hilshare/template-rust)
or [hilshare/template-cpp](https://github.com/hilshare/template-cpp), and its README lists what
changed. Each app is a [Tock](https://github.com/tock/tock) app; Tock keeps each app in its own
memory, so a crash only stops the app.

## Licence

Apache License 2.0, in [LICENSE](LICENSE). The libraries keep their own licences.
