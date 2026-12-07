#!/usr/bin/env bash
# Build Encore for aarch64 (phones, default) or x86_64 and pack it as a single-file
# Flatpak bundle: dist/encore-<arch>.flatpak, with libmpv (the shared recipe
# ../nura-design/tools/build-mpv.sh, reading the modules from this repo's manifest).
# Copied from Backroom's scripts/build-bundle.sh.
# No emulation: Rust and the bundled C code
# (SQLite, aws-lc) compile natively with a cross linker against the GNOME 51 SDK of the
# target arch, which serves as the sysroot (same approach as Huddle's build-aarch64.sh).
#
#   scripts/build-bundle.sh            # aarch64
#   scripts/build-bundle.sh x86_64     # this PC, to test the bundle in the real runtime
#
# One-time setup:
#   sudo apt-get install -y --no-install-recommends gcc-aarch64-linux-gnu
#   rustup target add aarch64-unknown-linux-gnu
#   flatpak install --user flathub org.gnome.Sdk/aarch64/51 org.gnome.Platform/aarch64/51
set -euo pipefail
cd "$(dirname "$0")/.."
ARCH=${1:-aarch64}
APP=io.github.ballparkbanter.Encore
BRANCH=${BRANCH:-51}
case "$ARCH" in
  aarch64) TARGET=aarch64-unknown-linux-gnu; CC=aarch64-linux-gnu-gcc; STRIP=aarch64-linux-gnu-strip; AR=aarch64-linux-gnu-ar ;;
  x86_64) TARGET=x86_64-unknown-linux-gnu; CC=gcc; STRIP=strip; AR=ar ;;
  *) echo "unknown arch $ARCH"; exit 1 ;;
esac
TU=$(echo "$TARGET" | tr 'a-z-' 'A-Z_'); TL=$(echo "$TARGET" | tr '-' '_')

SDK=$(flatpak info --user -l org.gnome.Sdk/$ARCH/$BRANCH 2>/dev/null || flatpak info -l org.gnome.Sdk/$ARCH/$BRANCH)/files
SYSROOT=$PWD/build/sysroot-$ARCH
mkdir -p "$SYSROOT"
ln -sfn "$SDK" "$SYSROOT/usr"
ln -sfn usr/lib "$SYSROOT/lib"
# GNU ld only adds the sysroot to paths inside linker scripts (libc.so, libm.so) when the
# script really lies inside the sysroot; the symlink defeats that, so rewrite them.
LDS=$PWD/build/ldscripts-$ARCH
rm -rf "$LDS"; mkdir -p "$LDS"
for f in "$SDK"/lib/$ARCH-linux-gnu/*.so; do
  if [ -f "$f" ] && head -c 64 "$f" | grep -q 'GNU ld script'; then
    sed -e "s#/usr/lib/#$SDK/lib/#g" -e "s#\([ (]\)/lib/#\1$SDK/lib/#g" -e "s#\([ (]\)/lib64/#\1$SDK/lib64/#g" "$f" > "$LDS/$(basename "$f")"
  fi
done

export PATH=$HOME/.cargo/bin:$PATH
export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_SYSROOT_DIR=$SYSROOT
export PKG_CONFIG_LIBDIR=$SYSROOT/usr/lib/$ARCH-linux-gnu/pkgconfig:$SYSROOT/usr/share/pkgconfig
export CC_$TL=$CC
export CFLAGS_$TL="--sysroot=$SYSROOT"
export AR_$TL=$AR
export CARGO_TARGET_${TU}_LINKER=$CC
export CARGO_TARGET_${TU}_RUSTFLAGS="-L $LDS -C link-arg=--sysroot=$SYSROOT"
cargo build --release --locked --target $TARGET
# libmpv and the two libraries it needs, cross-built from the manifest's own module list.
# Encore (nura-player) opens libmpv.so.2 at run time.
../nura-design/tools/build-mpv.sh "$PWD" "$ARCH"

# Assemble the app without running any target code.
B=build/flatpak-$ARCH
rm -rf "$B" build/repo-$ARCH
flatpak build-init --arch=$ARCH "$B" $APP org.gnome.Sdk org.gnome.Platform $BRANCH
install -Dm755 target/$TARGET/release/encore "$B/files/bin/encore"
$STRIP "$B/files/bin/encore"
mkdir -p "$B/files/lib"
for f in build/mpv-$ARCH/app/lib/lib{mpv,ass,placebo}.so.*; do
  if [ -L "$f" ]; then cp -P "$f" "$B/files/lib/"; else install -Dm755 "$f" "$B/files/lib/$(basename "$f")"; $STRIP --strip-unneeded "$B/files/lib/$(basename "$f")"; fi
done
install -Dm644 data/$APP.desktop "$B/files/share/applications/$APP.desktop"
install -Dm644 data/$APP.metainfo.xml "$B/files/share/metainfo/$APP.metainfo.xml"
install -Dm644 data/icons/$APP.svg "$B/files/share/icons/hicolor/scalable/apps/$APP.svg"
for s in 16 24 32 48 64 128 256 512; do install -Dm644 data/icons/hicolor/${s}x${s}/apps/$APP.png "$B/files/share/icons/hicolor/${s}x${s}/apps/$APP.png"; done
install -Dm644 data/fonts/Figtree-Bold.ttf "$B/files/share/fonts/Figtree-Bold.ttf"
mapfile -t FINISH < <(awk '/^finish-args:/{f=1;next} f&&/^[^ #]/{f=0} f&&/^ *- --/{sub(/^ *- /,"");print}' $APP.yml)
flatpak build-finish "$B" --command=encore "${FINISH[@]}"
# The disk is nearly full: do not let ostree refuse the export for lack of headroom.
ostree --repo=build/repo-$ARCH init --mode=archive-z2 2>/dev/null || true
ostree --repo=build/repo-$ARCH config set core.min-free-space-percent 0 2>/dev/null || true
flatpak build-export --arch=$ARCH build/repo-$ARCH "$B" master
mkdir -p dist
flatpak build-bundle --arch=$ARCH build/repo-$ARCH dist/encore-$ARCH.flatpak $APP master \
  --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo
ls -l dist/encore-$ARCH.flatpak
# Versioned copy, build-info file and the version + hash line (../nura-design/docs/RELEASES.md;
# the script has cd-ed to the repo root, next to nura-design like the nura-ui path dep).
../nura-design/tools/bundle-version.sh "$APP" "$B/files/bin/encore" "dist/encore-$ARCH.flatpak"
