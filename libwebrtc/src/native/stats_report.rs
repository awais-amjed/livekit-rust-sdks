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

// RIFT PATCH: the whole file. A stats report that is not JSON fails that one
// read instead of aborting the process.

use crate::{stats::RtcStats, RtcError, RtcErrorType};

/// Reads the JSON WebRTC hands back for a stats request.
///
/// WebRTC writes a fractional value with `snprintf("%.16g")`, which follows
/// the C library's numeric locale. Where that locale has a decimal comma
/// (pt_BR, de_DE, fr_FR, which GTK sets on Linux from the user's settings),
/// `1.25` comes out as `1,25` and the report is not JSON. The parse runs
/// inside the FFI callback, where a panic aborts the process, so it must
/// never panic: an error fails only that read.
pub(crate) fn parse_stats_report(json: &str) -> Result<Vec<RtcStats>, RtcError> {
    if json.is_empty() {
        return Ok(vec![]);
    }
    serde_json::from_str(json).map_err(|e| RtcError {
        error_type: RtcErrorType::Internal,
        message: format!("malformed stats report: {e}"),
    })
}

#[cfg(test)]
mod tests {
    use super::parse_stats_report;
    use crate::{stats::RtcStats, RtcErrorType};

    #[test]
    fn a_decimal_comma_fails_the_read_without_panicking() {
        let report = r#"[{"type":"outbound-rtp","id":"OT01","timestamp":1,"targetBitrate":1,25}]"#;
        let err = parse_stats_report(report).unwrap_err();
        assert_eq!(err.error_type, RtcErrorType::Internal);
        assert!(err.message.contains("stats report"), "{}", err.message);
    }

    #[test]
    fn a_report_in_the_c_locale_reads() {
        let report = r#"[{"type":"outbound-rtp","id":"OT01","timestamp":1,"targetBitrate":1.25}]"#;
        let stats = parse_stats_report(report).unwrap();
        assert_eq!(stats.len(), 1);
        match &stats[0] {
            RtcStats::OutboundRtp(s) => assert_eq!(s.outbound.target_bitrate, 1.25),
            other => panic!("expected outbound-rtp, got {other:?}"),
        }
    }

    #[test]
    fn an_empty_report_is_no_stats() {
        assert!(parse_stats_report("").unwrap().is_empty());
    }
}
