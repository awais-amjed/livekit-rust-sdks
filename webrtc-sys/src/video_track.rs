// Copyright 2025 LiveKit, Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::sync::Arc;

use cxx::UniquePtr;

use crate::{impl_thread_safety, video_frame::ffi::VideoFrame};

#[cxx::bridge(namespace = "livekit_ffi")]
pub mod ffi {
    #[repr(i32)]
    pub enum ContentHint {
        None,
        Fluid,
        Detailed,
        Text,
    }

    #[derive(Debug)]
    pub struct VideoTrackSourceConstraints {
        pub has_min_fps: bool,
        pub min_fps: f64,
        pub has_max_fps: bool,
        pub max_fps: f64,
    }

    #[derive(Debug)]
    pub struct VideoResolution {
        pub width: u32,
        pub height: u32,
    }

    #[derive(Debug)]
    pub struct FrameMetadata {
        pub has_packet_trailer: bool,
        pub user_timestamp: u64,
        pub frame_id: u32,
        pub user_data: Vec<u8>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum EncodedVideoCodec {
        H264,
        H265,
        VP8,
        VP9,
        AV1,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum EncodedFrameType {
        Key,
        Delta,
    }

    #[derive(Debug)]
    pub struct EncodedVideoFrameData {
        pub codec: EncodedVideoCodec,
        pub frame_type: EncodedFrameType,
        pub timestamp_us: i64,
    }

    #[derive(Debug)]
    pub struct EncodedRateControlRequest {
        pub has_request: bool,
        pub target_bitrate_bps: u64,
        pub framerate_fps: f64,
    }

    extern "C++" {
        include!("livekit/video_frame.h");
        include!("livekit/media_stream_track.h");

        type VideoFrame = crate::video_frame::ffi::VideoFrame;
        type MediaStreamTrack = crate::media_stream_track::ffi::MediaStreamTrack;
    }

    extern "C++" {
        include!("livekit/packet_trailer.h");
        include!("livekit/video_track.h");

        type PacketTrailerHandler = crate::packet_trailer::ffi::PacketTrailerHandler;
    }

    unsafe extern "C++" {

        type VideoTrack;
        type NativeVideoSink;
        type VideoTrackSource;

        fn add_sink(self: &VideoTrack, sink: &SharedPtr<NativeVideoSink>);
        fn remove_sink(self: &VideoTrack, sink: &SharedPtr<NativeVideoSink>);
        fn set_should_receive(self: &VideoTrack, should_receive: bool);
        fn should_receive(self: &VideoTrack) -> bool;
        /// Asks the sender of a remote track for a keyframe; no-op for local tracks.
        fn request_keyframe(self: &VideoTrack);
        fn content_hint(self: &VideoTrack) -> ContentHint;
        fn set_content_hint(self: &VideoTrack, hint: ContentHint);
        fn new_native_video_sink(observer: Box<VideoSinkWrapper>) -> SharedPtr<NativeVideoSink>;

        fn video_resolution(self: &VideoTrackSource) -> VideoResolution;
        fn on_captured_frame(
            self: &VideoTrackSource,
            frame: &UniquePtr<VideoFrame>,
            frame_metadata: &FrameMetadata,
        ) -> bool;
        fn capture_encoded_frame(
            self: &VideoTrackSource,
            width: i32,
            height: i32,
            frame: &EncodedVideoFrameData,
            payload: &[u8],
            frame_metadata: &FrameMetadata,
        ) -> bool;
        fn take_keyframe_request(self: &VideoTrackSource) -> bool;
        fn take_rate_control_request(self: &VideoTrackSource) -> EncodedRateControlRequest;
        // RIFT PATCH: a dropped frame and a keyframe that mends the chain, told
        // apart from a keyframe a viewer asked for.
        fn take_chain_breaks(self: &VideoTrackSource) -> u32;
        fn take_chain_repair_request(self: &VideoTrackSource) -> bool;
        fn set_packet_trailer_handler(
            self: &VideoTrackSource,
            handler: SharedPtr<PacketTrailerHandler>,
        );
        fn new_video_track_source(
            resolution: &VideoResolution,
            is_screencast: bool,
        ) -> SharedPtr<VideoTrackSource>;
        fn video_to_media(track: SharedPtr<VideoTrack>) -> SharedPtr<MediaStreamTrack>;
        unsafe fn media_to_video(track: SharedPtr<MediaStreamTrack>) -> SharedPtr<VideoTrack>;
        fn _shared_video_track() -> SharedPtr<VideoTrack>;
    }

    extern "Rust" {
        type VideoSinkWrapper;

        fn on_frame(self: &VideoSinkWrapper, frame: UniquePtr<VideoFrame>);
        fn on_discarded_frame(self: &VideoSinkWrapper);
        fn on_constraints_changed(
            self: &VideoSinkWrapper,
            constraints: VideoTrackSourceConstraints,
        );
    }
}

impl_thread_safety!(ffi::VideoTrack, Send + Sync);
impl_thread_safety!(ffi::NativeVideoSink, Send + Sync);
impl_thread_safety!(ffi::VideoTrackSource, Send + Sync);

pub trait VideoSink: Send {
    fn on_frame(&self, frame: UniquePtr<VideoFrame>);
    fn on_discarded_frame(&self);
    fn on_constraints_changed(&self, constraints: ffi::VideoTrackSourceConstraints);
}

pub struct VideoSinkWrapper {
    observer: Arc<dyn VideoSink>,
}

impl VideoSinkWrapper {
    pub fn new(observer: Arc<dyn VideoSink>) -> Self {
        Self { observer }
    }

    fn on_frame(&self, frame: UniquePtr<VideoFrame>) {
        self.observer.on_frame(frame);
    }

    fn on_discarded_frame(&self) {
        self.observer.on_discarded_frame();
    }

    fn on_constraints_changed(&self, constraints: ffi::VideoTrackSourceConstraints) {
        self.observer.on_constraints_changed(constraints);
    }
}

#[cfg(test)]
mod tests {
    #[cxx::bridge(namespace = "livekit_ffi")]
    pub mod ffi_tests {
        unsafe extern "C++" {
            include!("livekit/passthrough_video_encoder.h");

            fn passthrough_chain_guard_for_test(frames: &[u8]) -> Vec<u8>;

            fn passthrough_rates_for_test() -> Vec<u64>;

            include!("livekit/video_track.h");

            fn encoded_capture_order_for_test(threads: u32, frames_per_thread: u32) -> Vec<u64>;

            fn encoded_handover_for_test() -> Vec<u32>;
        }
    }

    // Frame kinds and result bits, mirrored from passthrough_video_encoder.h.
    const KEY: u8 = 0;
    const DELTA: u8 = 1;
    const DROPPED: u8 = 2;
    const DELTA_KEY_ASKED: u8 = 3;
    const SENT: u8 = 1;
    const KEY_REQUESTED: u8 = 2;
    const BROKEN: u8 = 4;
    const REPAIR: u8 = 8;

    /// Delta frames after a frame dropped before the encoder are held, with a
    /// keyframe request, until the next keyframe restores the chain.
    #[test]
    fn passthrough_holds_deltas_after_gap() {
        let results = ffi_tests::passthrough_chain_guard_for_test(&[
            KEY, DELTA, DROPPED, DELTA, DELTA, KEY, DELTA,
        ]);
        assert_eq!(
            results,
            [
                SENT,
                SENT,
                KEY_REQUESTED | BROKEN | REPAIR,
                KEY_REQUESTED | REPAIR,
                SENT,
                SENT
            ],
        );
    }

    /// A keyframe WebRTC wants for a viewer is asked for, but is not a repair:
    /// the frame is sent, and the capture side may space such requests out.
    #[test]
    fn a_viewers_keyframe_request_is_not_a_repair() {
        let results =
            ffi_tests::passthrough_chain_guard_for_test(&[KEY, DELTA_KEY_ASKED, DELTA]);
        assert_eq!(results, [SENT, SENT | KEY_REQUESTED, SENT]);
    }

    /// A rate set before any frame waits for the first, which says whose it
    /// is; one set between frames reaches the source at once, without one;
    /// and frames from another source bring it the last rate.
    #[test]
    fn a_rate_set_between_frames_reaches_the_source() {
        assert_eq!(
            ffi_tests::passthrough_rates_for_test(),
            [0, 1_000_000, 3_000_000, 0, 3_000_000]
        );
    }

    /// Delta frames before the first keyframe cannot be decoded and are held.
    #[test]
    fn passthrough_waits_for_first_keyframe() {
        let results = ffi_tests::passthrough_chain_guard_for_test(&[DELTA, KEY, DELTA]);
        assert_eq!(results, [KEY_REQUESTED | REPAIR, SENT, SENT]);
    }

    /// A source waits for the encoder to take the frame before, only while the
    /// encoder keeps up, no longer than it is told, and not again for a while
    /// after a wait runs out.
    #[test]
    fn encoded_handover_waits_for_the_frame_before() {
        let results = ffi_tests::encoded_handover_for_test();
        let [none, taken, woken, queued, behind, resting, breaks, again] = results[..] else {
            panic!("{results:?}");
        };
        assert!(none < 10 && taken < 10 && behind < 10 && resting < 10, "{results:?}");
        assert!((20..500).contains(&woken), "{results:?}");
        assert!((30..500).contains(&queued), "{results:?}");
        assert_eq!((breaks, again), (2, 0));
    }

    /// Concurrent captures are numbered in the order they are delivered, so
    /// the pass-through encoder never sees a false gap.
    #[test]
    fn concurrent_encoded_captures_are_numbered_in_delivery_order() {
        let order = ffi_tests::encoded_capture_order_for_test(8, 500);
        assert_eq!(order, (0..4000).collect::<Vec<u64>>());
    }
}
