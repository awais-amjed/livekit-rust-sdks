# The `rift-npm` branch

LiveKit's Rust SDKs at the commit that released `livekit` 0.9.5,
`webrtc-sys` 0.3.49 and `livekit-ffi` 0.12.83 (`49b3ebe9`), with the one
change the [Nightbarn](https://nightbarn.app) bot SDK needs, built as Node
bindings. Everything else is upstream, unchanged. Nightbarn was called Rift until
December 2026; the branches and packages here keep the old name.

1. **`livekit`: a two-channel audio track is published in stereo.** The server
   writes `stereo=1` into its answer only when `AddTrackRequest` lists
   `TF_STEREO`, and this SDK never listed it, so every track published from
   Rust was mono on an encrypted connection (issue
   [#1018](https://github.com/livekit/rust-sdks/issues/1018); the same change
   as PR [#1023](https://github.com/livekit/rust-sdks/pull/1023)). Measured
   Oct 12 2026: a tone in one ear came out in both before, in one after.

The Node bindings are renamed `@joinrift/rtc-ffi-bindings`, with its five
platform packages, which `@nightbarn/rtc-node` (Nightbarn's fork of LiveKit's Node
SDK) depends on. Each package says it is an unofficial fork.

## Why not all of `rift`

The `rift` branch carries this change too, and others the Nightbarn app needs for
screen sharing, on a newer release. A bot only publishes and hears audio, and
`@nightbarn/rtc-node` speaks the FFI protocol of `livekit-ffi` 0.12.83, so this
branch is that release commit plus the stereo change alone. Rebasing it onto
`rift` would ship the app's screen-share patches, untested, in every bot.

## Building

A push to this branch runs `.github/workflows/rift-npm.yml`, which builds each
platform's binary and uploads the packed tarballs as the `npm-tarballs`
artifact. It publishes nothing, so no npm token is kept here: the tarballs are
published by hand, the platform packages before the main one. Each published
version's commit is tagged `rift-npm-<version>`.

## Moving to a newer release

Start a branch at LiveKit's release commit for the `livekit-ffi` version
`@nightbarn/rtc-node` needs, cherry-pick the stereo change and the commit that
renames the packages, keep the version the release's, and build from it. Tag
the commit the tarballs were built from before moving the branch, so the
source of each published version stays reachable.

The SDKs are LiveKit's, under the Apache-2.0 licence in `LICENSE`, with
LiveKit's `NOTICE`; both go into every package. This is Nightbarn's fork, not an
official LiveKit release, and LiveKit has not reviewed or endorsed it. Each
changed file marks what changed with `RIFT PATCH`.
