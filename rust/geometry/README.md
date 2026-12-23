# geometry-rust

The geometry checks with [`glam`](https://crates.io/crates/glam),
[`nalgebra`](https://crates.io/crates/nalgebra) and [`micromath`](https://crates.io/crates/micromath):
cross, normalize, quaternion product, rotate a vector, quaternion to matrix, 3×3 product, 3×3
inverse and slerp, 32 calls each. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with these changes:

1. The package name `geometry-rust`, in `Cargo.toml`.
2. Three lines in `[dependencies]` of `Cargo.toml`:

   ```toml
   glam = { version = "=0.34.4", default-features = false, features = ["libm"] }
   nalgebra = { version = "=0.35.0", default-features = false, features = ["libm"] }
   micromath = { version = "=2.2.0", features = ["vector", "quaternion"] }
   ```

3. The shared accuracy code: `#[path = "../../../common/accuracy.rs"] mod accuracy;` in
   `src/main.rs`.
4. `src/inputs.rs`, which [`generator/`](../../generator) writes.
5. The checks in `src/main.rs`.
