# scalar-rust

The scalar checks with [`libm`](https://crates.io/crates/libm) and
[`micromath`](https://crates.io/crates/micromath): sqrt, sin, cos, atan2, exp and ln, 32 calls each.
The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with these changes:

1. The package name `scalar-rust`, in `Cargo.toml`.
2. Two lines in `[dependencies]` of `Cargo.toml`:

   ```toml
   libm = "=0.2.16"
   micromath = "=2.2.0"
   ```

3. The shared accuracy code: `#[path = "../../../common/accuracy.rs"] mod accuracy;` in
   `src/main.rs`.
4. `src/inputs.rs`, which [`generator/`](../../generator) writes.
5. The checks in `src/main.rs`.
