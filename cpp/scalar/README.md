# scalar-cpp

The scalar checks with newlib (the C library of libtock-c) and
[CMSIS-DSP](https://github.com/ARM-software/CMSIS-DSP): sqrt, sin, cos, atan2, exp and ln, 32 calls
each. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with these changes:

1. The package name `scalar-cpp`, in `Makefile`.
2. CMSIS-DSP and CMSIS-Core: two `fetch` lines in `fetch-dependencies.sh`, and in `Makefile` the
   CMSIS-DSP block (its include paths, `-D__GNUC_PYTHON__` on the XIAO, and its C sources), the
   `-isystem` block that puts the libstdc++ headers before newlib's, so `<math.h>` builds on the
   XIAO, and link-time optimization for the objects of this app:

   ```make
   $(BUILDDIR)/%.o: private override CPPFLAGS += -flto
   override WLFLAGS += -flto
   ```

3. The shared accuracy code: `override CPPFLAGS += -I../../common` in `Makefile`.
4. Faster builds: the newlib block at the end of `fetch-dependencies.sh`, and in `Makefile`
   `include ../../common/newlib.mk` (newlib's math functions, `memcpy` and `memset` built from
   source with this app's flags, in place of the `-Os` build of libtock-c),
   `-fno-trapping-math`, `-funroll-loops -falign-loops=16`, and `-DARM_MATH_LOOPUNROLL` for
   CMSIS-DSP.
5. `inputs.h`, which [`generator/`](../../generator) writes.
6. The checks in `main.cc`.
