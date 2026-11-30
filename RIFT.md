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
