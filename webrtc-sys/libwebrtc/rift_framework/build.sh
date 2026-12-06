#!/bin/bash
# Rift: WebRTC.framework for flutter_webrtc on Apple Silicon Macs (RIFT.md).
#
# webrtc-sdk's own build of 150.7871.04, for the macOS arm64 slice only: the
# same webrtc-sdk/webrtc commit (webrtc-build's VERSION for that release) and
# the same GN arguments (webrtc-build's apple/xcframework.sh), with one patch,
# mac_mic_own_ioproc.patch.
#
# Usage: build.sh WORK_DIR. Leaves WORK_DIR/WebRTC.xcframework.zip.
set -euo pipefail

COMMIT=a545de45259b47dfac5f3635863e47cb601f1bb2
HERE="$(cd "$(dirname "$0")" && pwd)"
WORK="$(mkdir -p "$1" && cd "$1" && pwd)"
OUT="$WORK/out/macOS-arm64"

cd "$WORK"
if [ ! -d depot_tools ]; then
  git clone --depth 1 https://chromium.googlesource.com/chromium/tools/depot_tools.git
fi
export PATH="$WORK/depot_tools:$PATH"

cat > .gclient <<GCLIENT
solutions = [
  {
    "name": "src",
    "url": "https://github.com/webrtc-sdk/webrtc.git@$COMMIT",
    "deps_file": "DEPS",
    "managed": False,
    "custom_deps": {},
  },
]
target_os = ["mac"]
GCLIENT
gclient sync -D --no-history --jobs=8

cd src
git apply --check "$HERE/mac_mic_own_ioproc.patch"
git apply "$HERE/mac_mic_own_ioproc.patch"
git diff --stat

ARGS='
  enable_dsyms = true
  enable_libaom = true
  enable_stripping = true
  ios_enable_code_signing = false
  is_component_build = false
  is_debug = false
  rtc_build_examples = false
  rtc_enable_protobuf = false
  rtc_enable_symbol_export = true
  rtc_include_dav1d_in_internal_decoder_factory = true
  rtc_include_tests = false
  rtc_libvpx_build_vp9 = true
  rtc_use_h264 = false
  strip_absolute_paths_from_debug_symbols = true
  treat_warnings_as_errors = true
  use_rtti = true
  target_os = "mac"
  target_cpu = "arm64"
  mac_deployment_target = "10.15"'
gn gen "$OUT" --args="$ARGS" --ide=xcode
ninja -C "$OUT" mac_framework_bundle

cd "$WORK"
rm -rf WebRTC.xcframework WebRTC.xcframework.zip
# Xcode names a dSYM <Framework>.framework.dSYM; Chromium writes <Framework>.dSYM.
rm -rf "$OUT/WebRTC.framework.dSYM"
mv "$OUT/WebRTC.dSYM" "$OUT/WebRTC.framework.dSYM"
xcodebuild -create-xcframework \
  -framework "$OUT/WebRTC.framework" \
  -debug-symbols "$OUT/WebRTC.framework.dSYM" \
  -output WebRTC.xcframework
cp src/LICENSE WebRTC.xcframework/
zip --symlinks -9 -r -q WebRTC.xcframework.zip WebRTC.xcframework

echo "Slices:"; ls WebRTC.xcframework
lipo -info WebRTC.xcframework/macos-arm64/WebRTC.framework/WebRTC
shasum -a 256 WebRTC.xcframework.zip
