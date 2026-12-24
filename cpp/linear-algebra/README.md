# linear-algebra-cpp

The linear algebra checks with [Eigen](https://gitlab.com/libeigen/eigen) and
[CMSIS-DSP](https://github.com/ARM-software/CMSIS-DSP): a 9×9 product, inverse and Cholesky solve,
and a 64-element dot product, 8 calls each. The times are in
[the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with these changes:

1. The package name `linear-algebra-cpp`, in `Makefile`.
2. Eigen, CMSIS-DSP and CMSIS-Core: three `fetch` lines in `fetch-dependencies.sh`, and in
   `Makefile` the Eigen line (its include path, `-DEIGEN_NO_MALLOC`,
   `-DEIGEN_MAX_STATIC_ALIGN_BYTES=0` and `-DNDEBUG`), the CMSIS-DSP block (its include paths,
   `-D__GNUC_PYTHON__` on the XIAO, and its C sources), the `-isystem` block that puts the
   libstdc++ headers before newlib's, so `<math.h>` builds on the XIAO, the two defines that
   Eigen's `<cmath>` needs from the libstdc++ and newlib of libtock-c
   (`-D_GLIBCXX_USE_C99_MATH_TR1=1`, and `-D_LDBL_EQ_DBL` on the XIAO), and link-time
   optimization for the objects of this app:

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
