# fft-rust

The FFT checks with [`microfft`](https://crates.io/crates/microfft): a real and a complex FFT of 256
points, 4 calls each. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-rust](https://github.com/hilshare/template-rust)
with these changes:

1. The package name `fft-rust`, in `Cargo.toml`.
2. One line in `[dependencies]` of `Cargo.toml`:

   ```toml
   microfft = { version = "=0.6.0", default-features = false, features = ["size-256"] }
   ```

3. The shared accuracy code: `#[path = "../../../common/accuracy.rs"] mod accuracy;` in
   `src/main.rs`.
4. `src/inputs.rs`, which [`generator/`](../../generator) writes.
5. The checks in `src/main.rs`.
