# Branch rift-webrtc-mac-framework

`WebRTC.framework` for flutter_webrtc on Apple Silicon Macs: webrtc-sdk's
150.7871.04 (the build Rift's flutter_webrtc otherwise downloads from
webrtc-sdk/Specs), macOS arm64 only, built from the same webrtc-sdk/webrtc
commit with the same GN arguments, plus one patch. It has nothing to do with
the Rust SDK; it sits on this fork beside `rift-webrtc-mac-lk` (below), whose
CI it borrows.

The patch, `webrtc-sys/libwebrtc/rift_framework/mac_mic_own_ioproc.patch`,
is to WebRTC's CoreAudio device module (`audio_device_mac.cc`), which Rift's
Mac call uses. With the mic and the speakers on one device (a headset), the
module ran both through one IOProc on it, and an IOProc runs every stream of
its device. So muting, which stops recording, left the mic running and macOS's
mic indicator on while the speakers played; and an output device with a mic
of its own kept that mic running the same way. Patched, each side always has
its own IOProc, and each IOProc runs only its own side's streams
(`kAudioDevicePropertyIOProcStreamUsage`): stopping the mic's IOProc releases
the mic, and the speakers play on without a break.

`webrtc-sys/libwebrtc/rift_framework/build.sh` builds it, on a push to this
branch (`.github/workflows/rift-webrtc-framework.yml`); the zip is a workflow
artifact.

# Branch rift-webrtc-mac-lk

LiveKit's libwebrtc for Apple Silicon Macs, exactly as LiveKit's release
`webrtc-a545de4` (webrtc-sdk/webrtc at a545de45, this branch's base is the
rust-sdks commit that tag was cut from), with one change: its Objective-C
classes carry the prefix `LK` (`rtc_objc_prefix`), as in LiveKit's Swift SDK.

Why: Rift's Mac app holds two WebRTCs, this one (inside the Rust library, for
screen sharing) and Apple-platform `WebRTC.framework` (flutter_webrtc, for the
call). The Objective-C runtime has one class list for the whole process, so
the two registered the same 114 `RTC…` classes, and which one each name used
was undefined. With the prefix, this copy's are `LKRTC…`. The define
(`RTC_OBJC_TYPE_PREFIX=LK`) reaches webrtc.ninja, so webrtc-sys compiles its
own `.mm` files to match without a change.

The workflow builds only `mac-arm64-release`; the zip is a workflow artifact,
used through `LK_CUSTOM_WEBRTC` by Rift's Mac build (rift-app
`scripts/macos/build_rust.sh`). Linux, Windows and Android keep LiveKit's
prebuilt.
