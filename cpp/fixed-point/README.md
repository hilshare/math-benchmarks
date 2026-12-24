# fixed-point-cpp

The fixed-point checks with [libfixmath](https://github.com/PetteriAimonen/libfixmath) and plain
`f32` on the same inputs: Q16.16 multiply, divide, a 16-term dot product and sqrt, 32 calls each.
The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with these changes:

1. The package name `fixed-point-cpp`, in `Makefile`.
2. libfixmath: a `fetch` line in `fetch-dependencies.sh`, and in `Makefile` its include path and
   its C sources (`fix16.c`, `fix16_sqrt.c`, with the library defaults: rounding and overflow
   checks on), the `-isystem` block that puts the libstdc++ headers before newlib's, so
   `<math.h>` builds on the XIAO, and link-time optimization for the objects of this app:

   ```make
   $(BUILDDIR)/%.o: private override CPPFLAGS += -flto
   override WLFLAGS += -flto
   ```

3. The shared accuracy code: `override CPPFLAGS += -I../../common` in `Makefile`.
4. Faster builds: the newlib block at the end of `fetch-dependencies.sh`, and in `Makefile`
   `include ../../common/newlib.mk` (newlib's math functions, `memcpy` and `memset` built from
   source with this app's flags, in place of the `-Os` build of libtock-c), `-fno-trapping-math`
   and `-funroll-loops -falign-loops=16`.
5. `inputs.h`, which [`generator/`](../../generator) writes.
6. The checks in `main.cc`.
