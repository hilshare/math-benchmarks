# newlib from source, built with the flags of the app that includes this file. libtock-c links
# a newlib built with -Os, whose memcpy and memset copy one byte at a time. This is the same
# newlib version and the same code: each libm file picks its fdlibm or its optimized-routines
# path from __ARM_FP, as in the libtock-c build, so the H753 (double-precision FPU) gets the
# optimized-routines sinf, cosf, expf and logf, and the other boards get fdlibm. The app's
# objects come before libm.a and libc.a on the link line, so the linker takes these
# definitions and pulls no archive member for them. fetch-dependencies.sh downloads the source.
NEWLIB_SOURCE := third-party/newlib/newlib
override CPPFLAGS += -I$(NEWLIB_SOURCE)/libm/common
NEWLIB_LIBM_SOURCES := \
  math/sf_sin.c math/sf_cos.c math/kf_sin.c math/kf_cos.c math/ef_rem_pio2.c math/kf_rem_pio2.c \
  common/sinf.c common/cosf.c common/sincosf_data.c \
  math/wf_exp.c math/ef_exp.c common/sf_exp.c common/sf_exp2_data.c \
  math/wf_log.c math/ef_log.c common/sf_log.c common/sf_log_data.c \
  math/wf_atan2.c math/ef_atan2.c math/sf_atan.c \
  math/wf_sqrt.c math/ef_sqrt.c math/wf_acos.c math/ef_acos.c \
  common/math_errf.c
C_SRCS += $(addprefix $(NEWLIB_SOURCE)/libm/,$(NEWLIB_LIBM_SOURCES))
C_SRCS += $(NEWLIB_SOURCE)/libc/string/memcpy.c $(NEWLIB_SOURCE)/libc/string/memset.c
# GCC can turn the copy loop inside memcpy into a call to memcpy, and LTO can drop a memcpy
# that a late pass calls. So these two build without LTO and without builtins.
$(BUILDDIR)/%/memcpy.o $(BUILDDIR)/%/memset.o: private override CPPFLAGS += -fno-lto -fno-builtin -fno-tree-loop-distribute-patterns -I$(NEWLIB_SOURCE)/libc/string
