# linear-algebra-rust

The linear algebra checks with [`nalgebra`](https://crates.io/crates/nalgebra) and
[`faer`](https://crates.io/crates/faer): 9×9 product, 9×9 inverse, 9×9 Cholesky solve and the
64-element dot product, 8 calls each. faer doesn't build for the XIAO ESP32-C3, so that board runs
the nalgebra checks only. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with these changes:

1. The package name `linear-algebra-rust`, in `Cargo.toml`.
2. One line in `[dependencies]` and a new target table for the Arm boards in `Cargo.toml`:

   ```toml
   nalgebra = { version = "=0.35.0", default-features = false, features = ["libm"] }

   # faer doesn't build for the XIAO: its sparse module needs pointer atomics, which RV32IMC lacks.
   [target.'cfg(not(target_arch = "riscv32"))'.dependencies]
   faer = { version = "=0.24.4", default-features = false, features = ["linalg"] }
   dyn-stack = { version = "=0.13.2", default-features = false }
   ```

3. The shared accuracy code: `#[path = "../../../common/accuracy.rs"] mod accuracy;` in
   `src/main.rs`.
4. `src/inputs.rs`, which [`generator/`](../../generator) writes.
5. The checks in `src/main.rs`.
6. `build-tab.sh` takes its board list from `HILSHARE_BOARDS` if you set it. faer makes each Arm
   TBF 256 KB, so a TAB of all five boards is over the 1 MiB limit of the service, and
   [board.yml](../../.github/workflows/board.yml) builds two TABs: the F411, the Pico 2 and the
   XIAO in one, the nRF52840-DK and the H753 in the other.
