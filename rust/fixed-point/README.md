# fixed-point-rust

The fixed-point checks with [`fixed`](https://crates.io/crates/fixed): Q16.16 multiply, divide, a
16-term dot product and sqrt, 32 calls each, against plain `f32` (with
[`libm`](https://crates.io/crates/libm) for sqrt). The times are in
[the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with these changes:

1. The package name `fixed-point-rust`, in `Cargo.toml`.
2. Two lines in `[dependencies]` of `Cargo.toml`:

   ```toml
   fixed = { version = "=1.30.0", default-features = false }
   libm = "=0.2.16"
   ```

3. The shared accuracy code: `#[path = "../../../common/accuracy.rs"] mod accuracy;` in
   `src/main.rs`.
4. `src/inputs.rs`, which [`generator/`](../../generator) writes.
5. The checks in `src/main.rs`.
