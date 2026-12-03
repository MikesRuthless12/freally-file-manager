//! Phase 53 — video comparison, structural.
//!
//! **`mp4` is a demuxer, not a decoder.** It returns the box tree,
//! track parameters and the sample tables — never pixels. A decoded
//! thumbnail strip therefore needs ffmpeg, which is LGPL and a native
//! dependency this project has not taken on.
//!
//! What the demuxer can answer is still worth showing: duration,
//! dimensions, track layout, frame count, and the per-track byte
//! profile. A re-encode, a trim, a resolution change and an added
//! audio track all show up here — and nothing is presented as a frame
//! that is not one.

use serde::Serialize;

use crate::{MergeError, Result};

/// One track's parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInfo {
    pub id: u32,
    pub kind: String,
    pub width: u16,
    pub height: u16,
    pub frame_count: u32,
}

/// Container-level summary.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub duration_secs: f64,
    pub timescale: u32,
    pub tracks: Vec<TrackInfo>,
    /// Total sample bytes per track, in track order — the shape a
    /// re-encode changes even when duration and dimensions do not.
    pub track_bytes: Vec<u64>,
}

/// How two clips differ, structurally.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoDiff {
    pub duration_delta_secs: f64,
    pub dimensions_changed: bool,
    pub track_count_changed: bool,
    /// Same duration and dimensions, different bytes — a re-encode.
    pub likely_reencode: bool,
}

/// Read a clip's structure.
pub fn info(bytes: &[u8]) -> Result<VideoInfo> {
    let size = bytes.len() as u64;
    let cursor = std::io::Cursor::new(bytes);
    let mut mp4 =
        mp4::Mp4Reader::read_header(cursor, size).map_err(|e| MergeError::WrongFormat {
            expected: "MP4",
            detail: e.to_string(),
        })?;

    // In id order before anything is read: the map's order is random, and
    // sorting only `tracks` afterwards left `track_bytes` paired with the
    // wrong tracks, so identical clips could compare as re-encoded
    // (Gemini's review, B-62).
    let mut ids: Vec<u32> = mp4.tracks().keys().copied().collect();
    ids.sort_unstable();
    let mut tracks: Vec<TrackInfo> = Vec::new();
    let mut track_bytes: Vec<u64> = Vec::new();

    for id in ids {
        let (kind, width, height, count) = {
            let t = &mp4.tracks()[&id];
            (
                t.track_type()
                    .map(|k| format!("{k:?}"))
                    .unwrap_or_else(|_| "unknown".to_string()),
                t.width(),
                t.height(),
                t.sample_count(),
            )
        };
        tracks.push(TrackInfo {
            id,
            kind,
            width,
            height,
            frame_count: count,
        });
        // Sum the sample sizes: the byte profile that reveals a
        // re-encode at identical duration and dimensions.
        // `count` is `stsz.sample_count` read verbatim out of the
        // header — a corrupt or hostile clip can declare billions of
        // samples that the sample table does not actually describe.
        // Stop at the first sample the demuxer cannot produce rather
        // than spinning through the declared count: this runs on the
        // command thread, so a 4-billion-iteration loop is a hang.
        //
        // And a declared count of empty samples reads "successfully" every
        // time, so the stop above never comes: a clip cannot hold more
        // non-empty samples than its file has bytes, so the count is held
        // to that too (Gemini's review, S-42).
        let readable = u32::try_from(size).unwrap_or(u32::MAX);
        let mut total = 0u64;
        for i in 1..=count.min(readable) {
            match mp4.read_sample(id, i) {
                Ok(Some(s)) => total += s.bytes.len() as u64,
                _ => break,
            }
        }
        track_bytes.push(total);
    }

    Ok(VideoInfo {
        duration_secs: mp4.duration().as_secs_f64(),
        timescale: mp4.timescale(),
        tracks,
        track_bytes,
    })
}

/// Compare two clips structurally.
pub fn diff(a: &[u8], b: &[u8]) -> Result<VideoDiff> {
    Ok(diff_info(&info(a)?, &info(b)?))
}

/// Two clips compared from their infos, already read: the app has them for
/// its panels, and the diff parsed both clips again (Gemini's review, O-20).
pub fn diff_info(ia: &VideoInfo, ib: &VideoInfo) -> VideoDiff {
    let dims_a: Vec<(u16, u16)> = ia.tracks.iter().map(|t| (t.width, t.height)).collect();
    let dims_b: Vec<(u16, u16)> = ib.tracks.iter().map(|t| (t.width, t.height)).collect();
    let duration_delta = (ia.duration_secs - ib.duration_secs).abs();
    let dims_changed = dims_a != dims_b;
    let tracks_changed = ia.tracks.len() != ib.tracks.len();

    VideoDiff {
        duration_delta_secs: duration_delta,
        dimensions_changed: dims_changed,
        track_count_changed: tracks_changed,
        likely_reencode: duration_delta < 0.05
            && !dims_changed
            && !tracks_changed
            && ia.track_bytes != ib.track_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A clip with one audio track per entry of `sizes`, each holding one
    /// sample of that many bytes.
    fn clip_with_tracks(sizes: &[usize]) -> Vec<u8> {
        let config = mp4::Mp4Config {
            major_brand: mp4::FourCC::from(*b"isom"),
            minor_version: 512,
            compatible_brands: vec![mp4::FourCC::from(*b"isom")],
            timescale: 1000,
        };
        let mut writer =
            mp4::Mp4Writer::write_start(std::io::Cursor::new(Vec::new()), &config).unwrap();
        for (i, &size) in sizes.iter().enumerate() {
            let track =
                mp4::TrackConfig::from(mp4::MediaConfig::AacConfig(mp4::AacConfig::default()));
            writer.add_track(&track).unwrap();
            let sample = mp4::Mp4Sample {
                start_time: 0,
                duration: 1024,
                rendering_offset: 0,
                is_sync: true,
                bytes: vec![7u8; size].into(),
            };
            writer.write_sample(i as u32 + 1, &sample).unwrap();
        }
        writer.write_end().unwrap();
        writer.into_writer().into_inner()
    }

    /// B-62 (Gemini, 2026-12-01): tracks were read in a HashMap's random
    /// order and then sorted, but their byte totals were not: the totals
    /// came out paired with the wrong tracks, and two identical clips could
    /// compare as re-encoded.
    #[test]
    fn each_tracks_bytes_stay_with_its_track() {
        let sizes = [10, 20, 30, 40, 50, 60];
        let info = info(&clip_with_tracks(&sizes)).unwrap();
        let ids: Vec<u32> = info.tracks.iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(info.track_bytes, vec![10, 20, 30, 40, 50, 60]);
    }

    #[test]
    fn a_non_mp4_is_rejected_with_the_format_named() {
        match info(b"not an mp4 file at all").unwrap_err() {
            MergeError::WrongFormat { expected, .. } => assert_eq!(expected, "MP4"),
            other => panic!("expected WrongFormat, got {other:?}"),
        }
    }

    #[test]
    fn diff_on_undecodable_input_errors_rather_than_claiming_equality() {
        assert!(diff(b"nope", b"nope").is_err());
    }

    /// O-20 (Gemini, 2026-12-01): the app's compares parsed each clip
    /// twice (its info, then the diff parsing both again) and decoded each
    /// recording twice; they use what they have already read.
    #[test]
    fn the_compare_commands_read_each_file_once() {
        let app = include_str!("../../../apps/freally-ui/src-tauri/src/mergeview_commands.rs");
        assert!(app.contains("video::diff_info(") && !app.contains("video::diff(&ba"));
        assert!(app.contains("audio::compare(") && !app.contains("audio::diff(&ba"));
        let (a, b) = (clip_with_tracks(&[4]), clip_with_tracks(&[4, 9]));
        assert_eq!(
            diff(&a, &b).unwrap(),
            diff_info(&info(&a).unwrap(), &info(&b).unwrap())
        );
    }

    #[test]
    fn video_diff_serialises_with_the_camel_case_the_frontend_expects() {
        let d = VideoDiff {
            duration_delta_secs: 0.0,
            dimensions_changed: false,
            track_count_changed: false,
            likely_reencode: true,
        };
        let json = serde_json::to_string(&d).unwrap();
        assert!(json.contains("\"likelyReencode\":true"), "{json}");
        assert!(json.contains("\"durationDeltaSecs\""), "{json}");
    }
}
