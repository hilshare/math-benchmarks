# Contribute

Pull requests are welcome. For a new library or a new task, open an issue first so we can talk it
over: every library here has to be widely used, still maintained, and fit in 60 KB of RAM.

Before you open a pull request, build the TAB of each app you changed. If you change the inputs,
run `cargo run --release` in `generator/` and commit the files it writes. A pull request from a
fork gets its build right away, and its board run happens after the merge.

Each app is `board/` of a template plus its checks. Keep the build files the same as the
template's, so every app stays a plain copy of it.
