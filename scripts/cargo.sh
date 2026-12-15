#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
victor_sysroot="$PWD/.tools/sysroot/usr/lib/x86_64-linux-gnu"
if [[ -d "$victor_sysroot/pkgconfig" ]]; then
  export PKG_CONFIG_PATH="$victor_sysroot/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
  export LIBRARY_PATH="$victor_sysroot${LIBRARY_PATH:+:$LIBRARY_PATH}"
fi
exec cargo "$@"
