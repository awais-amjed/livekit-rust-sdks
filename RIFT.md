# The `rift` branch

LiveKit's Rust SDKs at the commit that released `livekit` 0.10.1,
`libwebrtc` 0.4.0 and `webrtc-sys` 0.3.53 (`88705b15`), with the changes [Nightbarn](https://nightbarn.app)
needs. Everything else is upstream, unchanged. Nightbarn was called Rift until
December 2026; the branches and packages here keep the old name.

1. **`livekit`: a two-channel audio track is published in stereo.** The server
   writes `stereo=1` into its answer only when `AddTrackRequest` lists
   `TF_STEREO`, and this SDK never listed it, so every track published from
   Rust was mono on an encrypted connection (issue
   [#1018](https://github.com/livekit/rust-sdks/issues/1018); the same change
   as PR [#1023](https://github.com/livekit/rust-sdks/pull/1023)). Measured
   Oct 12 2026: a tone in one ear came out in both before, in one after.

2. **`libwebrtc`: a desktop capture can start from a choice the ScreenCast
   portal saved** (`DesktopCapturer::select_restore_token`). Under Wayland
   libwebrtc runs the portal's picker itself, and the portal tells an app
   nothing about the window picked. Nightbarn runs the picker first, keeping the
   pick, to read which app's window it was (GNOME saves the app id and title
   with it), then hands libwebrtc the pick's restore token, which it already
   knows how to use: `RestoreTokenManager`, the prebuilt library's own. No
   second picker. Verified Oct 14 2026 on GNOME 50: the window shared 0.07 s
   after the one pick.

3. **`libwebrtc`: a Windows screen can be captured without Windows Graphics
   Capture** (`DesktopCapturerOptions::set_wgc_screen_capturer`). Windows
   draws a yellow border round a screen captured that way, and only Windows
   11 lets an app turn it off, which libwebrtc does. Turned off, a screen is
   captured with DXGI desktop duplication (GDI where that fails), which draws
   none, and `webrtc-sys` puts the cursor into its frames with
   `DesktopAndCursorComposer`, since only Windows Graphics Capture draws it
   itself. Nightbarn turns it off where Windows cannot hide the border.

4. **`webrtc-sys` and `livekit`: a pre-encoded H264 track can be sent in
   High profile.** The pass-through encoder offered only constrained baseline
   (`42e01f`). Three changes, each needed (verified Oct 28 2026 against
   livekit-server 1.13.7, NVENC and VAAPI, encrypted and not):
   - The pass-through offers High as `640032`, the server's own; the server
     matches H264 on profile, not level. `TrackPublishOptions::h264_high`
     makes it the only H264 the transceiver offers: the server answers in its
     own order, constrained baseline first, so offered beside it High was
     never chosen. A server without High refuses such a track. Without the
     option, or on a track that is not pre-encoded, the server's choice does
     not change, though the offer lists High after baseline.
   - The decoder factory lists High too; its FFmpeg decoder plays it. The
     server settles a connection's codecs from its first video section, a
     receiving one the SDK adds up front, so without High there a High track
     published later was answered with constrained baseline's payload type.
   - The encoder factory's implementations list the pass-through's formats.
     WebRTC sends only a negotiated codec it finds there; baseline was there
     through the software encoder and High was not ("No video codecs in
     common", nothing sent). Since 0.10.1 upstream lists them for a codec no
     real encoder has (item 6); this adds High for H264 when a real encoder
     has H264, and nothing else, so a raw sender whose encoders fail still
     stops there. Its supported formats likewise list only one entry for such
     a codec, so High is added there as well; before 0.10.1 they listed every
     pass-through format of a listed codec.

5. **Pass-through decoding, taken from upstream before it is merged.** PR
   [#1515](https://github.com/livekit/rust-sdks/pull/1515) (open upstream,
   its ten commits as they were on Oct 27 2026, unchanged): a factory made
   with `VideoDecoderBackend::PassThrough` decodes nothing, and a remote video
   track's frames are read still encoded, already decrypted, through
   `NativeEncodedVideoStream`. Nightbarn decodes them itself on the GPU. On top of
   it, one change of our own: the shared runtime every `Room` uses can be made
   that way (`livekit::webrtc::set_video_decoder_backend`, before the first
   room, the way `enable_zero_playout_delay` is chosen), keeping its WARP
   options. A runtime is one factory with its own threads, so a second
   factory for one room would mix objects made on two sets of threads.
   Nightbarn's process holds two kinds of room on it: its share connections,
   which only send, and the one it watches shares on. And one fix to the PR:
   a pass-through factory turns pre-render smoothing off when it makes a
   connection, and libwebrtc refuses any later change to it, so the
   configuration LiveKit's Room sets again on joining was refused
   ("Modifying the configuration in an unsupported way") and no room
   joined. `set_configuration` now keeps the connection's smoothing when the
   configuration leaves it at its default. Verified Nov 2 2026 against
   livekit-server: encrypted VP8, VP9 and H264 shares read still encoded and
   decoded by Nightbarn on an Intel GPU, none lost. And a second fix to the PR,
   for Windows: its test helper `passthrough_decode_for_test` is compiled
   into every build, and returned a `rust::Vec` of a bridge struct whose
   Rust side only a test build has. MSVC's linker wants that side anyway
   (LNK2019, the PR's own Windows CI failure), where Linux's drops the unused
   helper. It now returns eight numbers per decode, which the test reads back
   into the same struct. Verified Nov 4 2026: Nightbarn's library linked for
   Windows (cargo-xwin, lld-link) where it failed before, and the decoder's
   tests pass on Linux.

   When the PR merges upstream, in whatever form, take upstream's version of
   its files and re-apply Nightbarn's commits on them, by subject: *Let the shared
   runtime decode received video in pass-through*, *Keep a pass-through
   connection's smoothing when it is configured again*, *webrtc-sys: let the
   pass-through decoder link on Windows*, and items 10, 11, 14 and 15 below,
   which change the PR's files too. Each of Nightbarn's lines there is marked
   `RIFT PATCH`, so a rebase that took the PR's side shows what went.

6. **Gone: a pre-encoded H265 track sent where no real encoder lists H265.**
   This branch carried it from Nov 7 2026; `livekit` 0.10.1 does the same
   ([#1451](https://github.com/livekit/rust-sdks/pull/1451)), listing a
   pass-through codec no real encoder has, and was taken in its place.

7. **`livekit`: a local participant can read the codecs the server takes**
   (`LocalParticipant::enabled_publish_codecs`), from the join response, which
   the SDK otherwise drops. A server with H265 off does not refuse a track
   published in H265: `publish_track` succeeds, the server lists the track as
   VP8, and viewers get no picture (seen Nov 7 2026 on livekit-server 1.13 with
   `room.enabled_codecs`). So a publisher has to ask first.

8. **`livekit`: an H265 track gets the start bitrate hint.** libwebrtc reads
   `x-google-start-bitrate` from the answer. The server repeats the offer's
   parameters for H264 but answers H265 with its own, so an H265 track started
   at libwebrtc's 300 kbps (livekit-server 1.13, seen Nov 8 2026). On a still
   screen its estimate then fell to the floor with nothing to climb back to, and
   a picture that moved took most of a minute to reach its rate. The hint now goes
   into the answer's H265 too, capped at 1 Mbps: from 3 Mbps up the first probes
   go out at 5 Mbps, which a slow upload loses. It can go when the server repeats
   H265's parameters as it does H264's.

9. **`livekit`: a closed room lets go of its remote participants**, taken
   from upstream before Nightbarn moves to its release: PR
   [#1654](https://github.com/livekit/rust-sdks/pull/1654) (`livekit` 0.11.0),
   cherry-picked unchanged. Each remote publication held callbacks that held
   its own participant and the room's engine, and `close` never cleared the
   participants, so a room closed while anyone else had a track published
   kept the shared runtime alive for the rest of the process: its network,
   signaling and worker threads, a frame cryptor's thread when encrypted, and
   the synthetic audio device ticking every 10 ms. Nightbarn on Windows woke about
   480 more times a second after every call it had watched a share in (seen
   Nov 17 2026). Verified Nov 18 2026 against livekit-server, by Nightbarn's
   `live_watch_leaves_nothing_running_after_the_call`: those threads were
   still there after the close before, and gone after.

10. **`webrtc-sys`: a pre-encoded frame waits for the one before it to be
    taken.** libwebrtc's encoder thread drops the older of two frames queued
    for it. A raw frame loses nothing by that, but a pre-encoded delta needs
    every frame before it, so the pass-through encoder holds the deltas after
    the gap and asks for a keyframe: a PC too busy to run that thread on time
    paid a keyframe each time (seen in a review of a game share, Nov 18 2026).
    The source now waits, at most 20 ms, for the pass-through encoder to take
    a frame before handing over the next, and only while the encoder is
    keeping up, so a paused encoder costs one wait. A wait that runs out rests
    the waiting for a second, since the congestion window drops a frame in
    every few (`EncodedHandover`). The times the chain broke before the
    encoder are counted (`NativeVideoSource::take_chain_breaks`).

11. **`webrtc-sys`: a keyframe to mend the chain is told apart from one a
    viewer asked for.** Both raised the same request, so a capture side that
    spaced out viewers' requests, to keep one viewer losing packets from
    making keyframes for everyone, would have held back the keyframe that
    every viewer was waiting for. The pass-through encoder now also raises
    `NativeVideoSource::take_chain_repair_request` while it holds deltas,
    which cannot wait (Nov 19 2026).

12. **`livekit`: a screen share's start bitrate hint is capped like a
    camera's**, at 1 Mbps and lower after a slow connection setup. Upstream
    leaves a screen share at 90% of its cap, so a 20 Mbps share opened at an
    18 Mbps estimate and probed above it, and an upload under that spent its
    first seconds losing packets (a review of a friend's game share, Nov 18
    2026). On a fast link it costs nothing: a 12 Mbps H264 share reached its
    cap in 14 s either way (local server, Nov 19 2026).

13. **`webrtc-sys` and `libwebrtc`: a connection can be made to probe while
    quiet, and given a ceiling.** `RtcConfiguration` gains
    `periodic_alr_bandwidth_probing` (libwebrtc's own media config, which it
    sets by itself only for screen content, and a pre-encoded track must be
    camera content) and `max_bitrate_bps`, applied with `SetBitrate` when the
    connection is made, so a full reconnect's new one has it too. Without a
    ceiling libwebrtc never probes above 5 Mbps. A 12 Mbps share's estimate
    then stood at 5 Mbps after its first probes, and a picture that moved after
    20 s still took 14 s to reach its cap; with both, within 2 s (local server,
    Nov 19 2026). Both are read at creation only, and a configuration set again
    keeps them.

14. **`webrtc-sys`: a new rate reaches the source without a frame.** The
    pass-through encoder handed WebRTC's rate over inside `Encode`, with the
    next frame. A capture side holding frames back to keep within a low rate
    sent none, so it heard a recovered estimate only when its encoder repeated
    a picture, up to a second later (a review of a game share, Nov 18 2026).
    The encoder now keeps the source's rate mailbox from the first frame and
    writes each rate to it as it is set, and hands the last rate to a source
    whose frames it starts to get (Nov 19 2026).

15. **`libwebrtc`: a reader can ask for the keyframe after a flushed backlog
    itself.** A reader that falls `max_pending_frames` behind loses the
    backlog, and the stream asked for a keyframe at once. A share is one
    stream, so that keyframe went to every viewer, and a viewer whose GPU
    could not keep up fell behind again and asked again, every few seconds
    (a review of a game share, Nov 18 2026). With
    `NativeEncodedVideoStreamOptions::reader_asks_after_flush` the stream
    leaves the asking to the reader, and marks the frame that flushed
    (`ReceivedEncodedFrame::after_flush`), so Nightbarn can ask less often while
    its decoder keeps falling behind. A gap in what arrives still asks at
    once (Nov 19 2026).
16. **`webrtc-sys`, `libwebrtc`: a captured frame says whether it changed,
    and which capturer made it** (`DesktopFrame::unchanged`,
    `DesktopFrame::capturer_id`, `CAPTURER_WIN_DXGI`). Windows 10's screen
    capturer (DXGI) hands over its last picture on every call whether or not
    the screen drew a new one, and Nightbarn converted and encoded each, 60 a
    second of a still desktop (a review of the Windows 10 share path, Nov 18
    2026). Nightbarn now leaves out the ones DXGI marks unchanged (Nov 19 2026).

17. **`livekit`: a room can ask its publishing connection to probe**
    (`Room::probe_publisher`). libwebrtc's first probes go out only with
    media, so a publisher whose first frames came late lost them and climbed
    from its start rate at about 8% a second: a 12 Mbps share sending nothing
    for 10 s reached its cap 8–10 s after its pictures began. libwebrtc probes
    when a connection's ceiling rises, up to twice what its tracks may send,
    so this lowers the ceiling (item 13) by one and puts it back; with no
    ceiling it does nothing. Called once pictures flow, the same share had its
    cap within 2 s (Nightbarn's `climb_live_test`, local server, Nov 19 2026), and
    a Windows 10 share its 17 Mbps cap a second after its first viewer came.
    Not on a paused track's lone picture: the probe is held to twice what the
    tracks send only while they send, and went to the 100 Mbps ceiling.

18. **`livekit`: a publisher offer cut off by the room's close is not an
    error.** `Room::close` unpublishes each local track, and each queues an
    offer; the connection then closes under it, and libwebrtc refuses the offer
    ("Called in wrong state: closed"). The session logged that as an error on
    most stops of a Nightbarn share: 3 of 4 on Linux, 5 of 8 on Windows. Once the
    session is closed such a failure is logged at debug level; before, it is
    still an error. Verified Nov 19 2026 with Nightbarn's
    `live_gpu_screen_share_rate_climb` on Linux: no error in 6 stops.

19. **`livekit`: a published video track offers RTX.** The codec list the
    session hands `set_codec_preferences` kept only the chosen codec, so the
    offer had no `rtx` and the track no resend stream. libwebrtc then sends
    its padding and bandwidth probes on the media stream itself, as
    padding-only packets. The server drops these when they arrive in order and
    forwards them, emptied, when they arrive late; a viewer's H265 packet
    buffer (`H26xPacketBuffer::InsertPadding`) takes enough late ones to lose
    track of the stream and assembles nothing until the next keyframe, about
    3 s. Seen as freezes every few seconds on a friend's H265 share over a
    line that reorders packets; JavaScript's SDK keeps every codec and was
    never affected. The list now ends with RTX, and libwebrtc keeps the RTX
    of the codec chosen. Verified Nov 24 2026 with Nightbarn's
    `live_gpu_watch_h265_recorded_stream` over a sender that delivers 30% of
    its packets up to 3 places late: 10 s with no picture in 60 before, none
    after, the padding on the resend stream and no emptied packets reaching
    the viewer. Upstream still drops RTX at the time of writing.

20. **`webrtc-sys`: on Apple, a frame buffer's calls into Objective-C drain
    what they autorelease.** `native_buffer_to_platform_image_buffer` (a
    decoded picture's pixel buffer) asks WebRTC's Objective-C side for the
    buffer's wrapper, which comes back autoreleased, and so do the wrappers
    `to_i420` makes converting a native buffer. A Rust thread has no pool of
    its own, and the one the runtime gives it drains only when the thread
    ends, which a thread reading a watched stream never does. Each decoded
    picture's wrapper stayed alive with its IOSurface, and after about 16,000
    pictures (six minutes at 45 a second) macOS made no more: the picture
    froze and the app crashed (Nightbarn on a Mac, Dec 4 2026). Both functions,
    and the one making a native buffer from a pixel buffer, now run in a pool
    of their own. Verified Dec 5 2026 on a Mac mini watching an H264 share
    with Nightbarn's own pool taken out: about 11,000 pictures in three
    minutes, and 13 or 14 IOSurfaces throughout. That is the pixel buffer
    path; `to_i420` on a native buffer was not driven.

21. **`libwebrtc`: a stats report that is not JSON fails that read, instead
    of aborting.** WebRTC writes a stats report's fractional values with
    `snprintf`, in the C library's number format, so where that has a
    decimal comma (Brazilian Portuguese, German, French) `1.25` comes out as
    `1,25` and the report is not JSON. The sender's, receiver's and
    connection's `get_stats` unwrapped the parse inside WebRTC's callback,
    where a panic cannot unwind, so the process aborted: a Nightbarn user on
    Linux with pt_BR numbers crashed on every screen share (reported Dec 11
    2026, reproduced Dec 12 with `LC_NUMERIC=pt_BR.UTF-8`). The parse is now
    `parse_stats_report`, which returns `RtcErrorType::Internal`. Nightbarn also
    keeps its number format in C on Linux, so the reports parse; this is
    for whatever else gets there.

The branch on 0.9.1 also changed `webrtc-sys` so WebRTC trusts the
pass-through encoder's rate control. 0.3.49 does that itself and more
([#1511](https://github.com/livekit/rust-sdks/pull/1511)), so that change was
dropped. The earlier branches are kept as the tags `rift-livekit-0.9.1` and
`rift-livekit-0.9.5`, so commits pinned before each move still resolve.

## The packaging branches

Two other branches build what is published, and neither is this one plus
packaging:

- **`rift-crates`** publishes `joinrift-livekit` to crates.io for the Rust bot
  SDK: `livekit` 0.10.1 with the stereo change alone, since a `livekit` built
  from this branch needs this branch's `libwebrtc` and `webrtc-sys`.
- **`rift-npm`** builds the Node bindings `@joinrift/rtc-ffi-bindings`, which
  `@nightbarn/rtc-node` depends on: `livekit-ffi` 0.12.83 (`livekit` 0.9.5) with
  the stereo change alone.

Each says why in its own `RIFT.md`. A published version's commit is tagged
(`rift-crates-<version>`, `rift-npm-<version>`), so its source outlives the
branch moving on. Never rebase either onto this branch: the bots would get
the app's screen-share patches, untested.

## Using it

```toml
[patch.crates-io]
livekit = { git = "https://github.com/awais-amjed/livekit-rust-sdks", rev = "<commit>" }
webrtc-sys = { git = "https://github.com/awais-amjed/livekit-rust-sdks", rev = "<commit>" }
```

Pin a commit of this branch rather than the branch itself. The sibling crates
(`libwebrtc`, `livekit-api`, `livekit-protocol` and the rest) then come from
the same commit, so they always match.

## When it goes

Each change goes when a LiveKit release has it, or an equivalent. Until then,
moving to a newer release means rebasing this branch onto its release commit.

The SDKs are LiveKit's, under the Apache-2.0 licence in `LICENSE`. This is
Nightbarn's fork, not an official LiveKit release, and LiveKit has not reviewed or
endorsed it. Each changed file marks what changed with `RIFT PATCH`.
