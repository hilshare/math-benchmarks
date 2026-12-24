# geometry-cpp

The geometry checks with [glm](https://github.com/g-truc/glm), [cglm](https://github.com/recp/cglm),
[Eigen](https://gitlab.com/libeigen/eigen) and [CMSIS-DSP](https://github.com/ARM-software/CMSIS-DSP):
cross product, normalize, quaternion product, vector rotation, quaternion to matrix, 3×3 product
and inverse, and slerp, 32 calls each. The times are in [the figures](../../README.md#the-figures).

## What changed from the template

This folder is `board/` of [hilshare/template-cpp](https://github.com/hilshare/template-cpp)
with these changes:

1. The package name `geometry-cpp`, in `Makefile`.
2. The libraries: five `fetch` lines in `fetch-dependencies.sh` (CMSIS-DSP, CMSIS-Core, Eigen, glm
   and cglm), and in `Makefile`:
   - the CMSIS-DSP block (its include paths, `-D__GNUC_PYTHON__` on the XIAO, and its C sources);
   - `-Ithird-party/eigen -DEIGEN_NO_MALLOC -DEIGEN_MAX_STATIC_ALIGN_BYTES=0 -DNDEBUG`,
     `-Ithird-party/glm`, and `-Ithird-party/cglm/include -DCGLM_ALL_UNALIGNED`;
   - `-D_GLIBCXX_USE_C99_MATH_TR1=1`, so the libstdc++ of libtock-c has the `std::log2`,
     `std::fma` and `std::round` that Eigen and glm call, and `-D_LDBL_EQ_DBL` on the XIAO, so
     newlib declares the `long double` math functions;
   - the `-isystem` block that puts the libstdc++ headers before newlib's, so `<math.h>` builds on
     the XIAO;
   - link-time optimization for the objects of this app:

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

The TAB of all five boards is over the 1 MiB limit of the service, so
[board.yml](../../.github/workflows/board.yml) builds two with `make tab HILSHARE_BOARDS="…"`: the
F411, the Pico 2 and the XIAO in one, the nRF52840-DK and the H753 in the other.
