# HILShare math benchmarks

[![Tested on HILShare](https://img.shields.io/badge/tested_on-HILShare-2457c5)](https://hilshare.dev)
[![Board](https://github.com/hilshare/math-benchmarks/actions/workflows/board.yml/badge.svg)](https://github.com/hilshare/math-benchmarks/actions/workflows/board.yml)

How fast, and how accurate, are the math libraries people actually use on microcontrollers? I run
14 of them, Rust and C/C++, on the five dev boards on my desk: a Nucleo-F411RE, a Raspberry Pi
Pico 2, a XIAO ESP32-C3, an nRF52840-DK and a Nucleo-H753ZI. That's Arm Cortex-M4, Cortex-M33 and
Cortex-M7, plus the RISC-V core of the XIAO, which has no FPU at all.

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

From [one run on <date>](<run link>). Times are in microseconds for one call.

<the five tables of Block T>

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
- CMSIS-DSP's exp and ln are vector functions: one call does all 32 inputs.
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
