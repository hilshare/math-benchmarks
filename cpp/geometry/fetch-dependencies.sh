#!/bin/sh
# Gets each dependency at a pinned commit into third-party/. An existing checkout at that
# commit stays, with its tracked files reset to the commit, so a tree from an older cache keeps
# no edits.
set -eu
cd "$(dirname "$0")"

fetch() { # <directory> <repository> <commit>
    if [ "$(git -C "third-party/$1" rev-parse HEAD 2> /dev/null || true)" = "$3" ]; then
        git -C "third-party/$1" reset -q --hard
        return
    fi
    rm -rf "third-party/$1"
    git init -q "third-party/$1"
    git -C "third-party/$1" fetch -q --depth 1 "$2" "$3"
    git -C "third-party/$1" checkout -q FETCH_HEAD
}

# A pinned commit of the master branch.
fetch libtock-c https://github.com/tock/libtock-c 8dad482b65b37ce5eb2c79f9fd6894bca771de71
# The crt0 of libtock-c 658273f8 and of tock/libtock-c#606: a NULL entry of the GOT or of
# .rel.data stays NULL, so a weak undefined symbol reads NULL. crt0 calls each .init_array entry
# before main, and each .fini_array entry at exit. fetch leaves the checkout clean, so the patch
# always applies.
git -C third-party/libtock-c apply "$PWD/libtock-c-init-array.patch"
# The check code of the app: hilshare/run.h.
fetch run https://github.com/hilshare/run 1176876874b5042c86e491fd9aaffb6cf5cbeaab
# CMSIS-DSP v1.18.0.
fetch cmsis-dsp https://github.com/ARM-software/CMSIS-DSP 4b6f26593e9d3b24a9bc93b3646a3a859238eae2
# CMSIS-Core of CMSIS 6 v6.4.0, for the Arm builds of CMSIS-DSP.
fetch cmsis-core https://github.com/ARM-software/CMSIS_6 af1b110e46a1720349f6f125e386e126767699bd
# Eigen 5.0.1.
fetch eigen https://gitlab.com/libeigen/eigen bc3b39870ecb690a623a3f49149a358b95c5781d
# glm 1.0.3.
fetch glm https://github.com/g-truc/glm 8d1fd52e5ab5590e2c81768ace50c72bae28f2ed
# cglm v0.9.7.
fetch cglm https://github.com/recp/cglm 888aca08d5bdf38e873ec23d6cac42d7f23a669c

# newlib 4.3.0.20230120, the version of the libtock-c newlib, as source: common/newlib.mk
# builds its math functions, memcpy and memset with the flags of this app. The SHA-256 pins
# the tarball. The version file is written last, so a failed download runs again next time.
NEWLIB_VERSION=4.3.0.20230120
NEWLIB_SHA256=83a62a99af59e38eb9b0c58ed092ee24d700fff43a22c03e433955113ef35150
if [ "$(cat third-party/newlib/version 2> /dev/null || true)" != "$NEWLIB_VERSION" ]; then
    rm -rf third-party/newlib
    mkdir -p third-party/newlib
    curl -fsSL --retry 3 -o third-party/newlib.tar.gz \
        "https://sourceware.org/pub/newlib/newlib-$NEWLIB_VERSION.tar.gz"
    if command -v sha256sum > /dev/null; then
        echo "$NEWLIB_SHA256  third-party/newlib.tar.gz" | sha256sum -c -
    else
        echo "$NEWLIB_SHA256  third-party/newlib.tar.gz" | shasum -a 256 -c -
    fi
    tar -xzf third-party/newlib.tar.gz -C third-party/newlib --strip-components=1 \
        "newlib-$NEWLIB_VERSION/newlib/libm" "newlib-$NEWLIB_VERSION/newlib/libc"
    rm third-party/newlib.tar.gz
    echo "$NEWLIB_VERSION" > third-party/newlib/version
fi
