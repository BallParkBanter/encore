#!/usr/bin/env bash
# Build and run Encore in the GNOME 51 runtime with the libmpv that the Flatpak bundles
# (the dev env ~/build/encore-dev: a flatpak build dir with libmpv, libass, libplacebo and
# Figtree in /app). Same libraries as the phone's runtime, so screenshots match.
#   scripts/dev.sh build [--release]
#   scripts/dev.sh run [ENV=VALUE ...] -- [file]      (fresh XDG dirs unless KEEP_HOME=dir)
set -euo pipefail
cd "$(dirname "$0")/.."
D=${ENCORE_DEV_ENV:-$HOME/build/encore-dev}
T=${CARGO_TARGET_DIR:-$HOME/build/target-encore-sdk}
case ${1:-} in
build)
  shift
  flatpak build --share=network --filesystem=home "$D" sh -c \
    ". /usr/lib/sdk/rust-stable/enable.sh && cd '$PWD' && CARGO_HOME='$HOME/.cargo' CARGO_TARGET_DIR='$T' cargo build --locked $*" ;;
run)
  shift
  PROFILE=${PROFILE:-debug}
  ENVS=(--env=GTK_A11Y=none --env=GSK_RENDERER=${GSK_RENDERER:-gl})
  if [ -n "${KEEP_HOME:-}" ]; then H=$KEEP_HOME; else H=$(mktemp -d /tmp/encore-run.XXXX); fi
  mkdir -p "$H"
  ENVS+=(--env=XDG_DATA_HOME=$H/d --env=XDG_CACHE_HOME=$H/c --env=XDG_CONFIG_HOME=$H/f)
  while [ $# -gt 0 ] && [ "$1" != "--" ]; do ENVS+=("--env=$1"); shift; done
  [ "${1:-}" = "--" ] && shift
  timeout ${TIMEOUT:-90} flatpak build --socket=wayland --socket=fallback-x11 --share=ipc --device=dri --socket=pulseaudio \
    --share=network --filesystem=home --filesystem=/tmp --talk-name=org.gnome.ScreenSaver \
    --system-talk-name=org.freedesktop.login1 --system-talk-name=net.hadess.SensorProxy \
    "${ENVS[@]}" "$D" "$T/$PROFILE/encore" "$@" ;;
*) echo "usage: $0 build|run"; exit 1 ;;
esac
