//! Phase 42 — perceptual-hash + visual-similarity dedup.
//!
//! Pure-Rust integration of the [`image-hasher`] crate so Freally File Manager
//! can warn the user before a copy clobbers a "visually identical"
//! file at the destination. The hash is a 64-bit fingerprint computed
//! over the image's perceptual content (not the byte stream); two
//! different JPEGs encoded from the same source picture, or a PNG and
//! a re-saved JPEG of the same scene, will hash to the same value
//! within a small Hamming-distance tolerance.
//!
//! # What's here today (Phase 42)
//!
//! - [`PerceptualKind`] — `Image` (default — works) and `Audio`
//!   (gated behind the `audio-perceptual` feature; returns
//!   [`PerceptualError::AudioNotImplemented`] in this revision until
//!   we settle the chromaprint / ffmpeg licensing question).
//! - [`perceptual_hash`] — opens the file, decodes via [`image`],
//!   runs the [`image_hasher::HasherConfig::new`] dHash pipeline, and
//!   returns the 64-bit hash as a `u64` (the upstream [`ImageHash`]
//!   `Vec<u8>` is folded into a `u64` for cheap storage in the chunk
//!   store + trivial wire-format).
//! - [`similarity`] — normalised Hamming distance between two hashes
//!   in the `[0.0, 1.0]` range. `0.0` = bit-identical;
//!   `0.5` = random; `1.0` = every bit flipped. The [`SIMILARITY_DEFAULT_THRESHOLD`]
//!   constant is the "warn on this or below" value the UI will use
//!   for the pre-copy "visually identical" prompt.
//!
//! # Threat model
//!
//! - The crate decodes user-supplied image files via the `image`
//!   crate. Decoder-side parsing bugs (`image` is broadly memory-safe
//!   Rust but bundles `weezl` / `gif` / `png` / `jpeg-decoder` etc.)
//!   surface as [`PerceptualError::DecodeFailed`] rather than panics
//!   so a malformed input doesn't take down the copy queue.
//! - Hash output is not a security primitive. It's perceptual — two
//!   different files SHOULD hash to the same value when they're
//!   visually similar. **Never use these hashes as a content-integrity
//!   check** — that's what `freally-hash`'s BLAKE3 verifier is for.
//!
//! # Audio (deferred)
//!
//! `chromaprint-rs` (the obvious pick for audio fingerprinting) wraps
//! the GPL-incompatible Chromaprint C library; until we either find a
//! permissive pure-Rust alternative or ship a separate chromaprint-
//! linked helper binary, the audio path returns
//! [`PerceptualError::AudioNotImplemented`]. The feature gate keeps
//! the default `cargo build` light.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What kind of perceptual fingerprint the caller wants. Today only
/// [`PerceptualKind::Image`] is wired; [`PerceptualKind::Audio`] is
/// reserved for a future revision (see the module-level docstring).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerceptualKind {
    /// JPEG / PNG / WebP / BMP / GIF — handled via the `image` crate
    /// + `image-hasher`'s dHash pipeline.
    Image,
    /// MP3 / FLAC / OGG / WAV — gated behind the `audio-perceptual`
    /// feature; returns [`PerceptualError::AudioNotImplemented`]
    /// until the chromaprint-vs-permissive question is resolved.
    Audio,
}

/// Failure modes for [`perceptual_hash`]. Every variant maps to a
/// stable Fluent message key the UI can render verbatim.
#[derive(Debug, Error)]
pub enum PerceptualError {
    /// Couldn't open the file at the given path.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// `image` couldn't decode the file (corrupt, unsupported format,
    /// not actually an image, etc.).
    #[error("image decode failed: {0}")]
    DecodeFailed(String),
    /// Caller passed [`PerceptualKind::Audio`]; deferred per the
    /// module-level note.
    #[error("audio perceptual hashing is not yet implemented")]
    AudioNotImplemented,
}

/// Default warn-threshold for the UI's "visually identical" prompt.
/// Hashes whose [`similarity`] returns `<= 0.10` are surfaced as
/// "looks identical" — that's roughly 6-bit-flip Hamming distance
/// across a 64-bit dHash, which empirically matches re-encodes of
/// the same source image. Tuneable later.
pub const SIMILARITY_DEFAULT_THRESHOLD: f32 = 0.10;

/// Compute a 64-bit perceptual fingerprint of the file at `path`.
///
/// `kind` selects the pipeline. For [`PerceptualKind::Image`] the
/// function decodes the file via the `image` crate (PNG / JPEG / BMP
/// / WebP / GIF — see this crate's `Cargo.toml` for the enabled
/// decoder set), runs the [`image_hasher::HasherConfig::new`] dHash
/// pipeline at the upstream default 8×8 resolution, and folds the
/// resulting `Vec<u8>` into a `u64`. Returns
/// [`PerceptualError::AudioNotImplemented`] for
/// [`PerceptualKind::Audio`] in this revision.
pub fn perceptual_hash(path: &Path, kind: PerceptualKind) -> Result<u64, PerceptualError> {
    match kind {
        PerceptualKind::Image => image_hash(path),
        PerceptualKind::Audio => Err(PerceptualError::AudioNotImplemented),
    }
}

/// The bits an image hash carries: the default 8x8 DoubleGradient makes
/// 5 bytes. [`similarity`] measures distance over these, and a test holds
/// this figure to what [`hasher`] really produces.
pub const HASH_BITS: u32 = 40;

/// The image hasher every fingerprint is made with.
fn hasher() -> image_hasher::Hasher {
    image_hasher::HasherConfig::new()
        .hash_alg(image_hasher::HashAlg::DoubleGradient)
        .to_hasher()
}

fn image_hash(path: &Path) -> Result<u64, PerceptualError> {
    // Within limits (Gemini's review, S-42): a crafted header asked for
    // gigabytes before a pixel was read.
    let mut reader = image::ImageReader::open(path)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| PerceptualError::DecodeFailed(e.to_string()))?;
    reader.limits(decode_limits());
    let img = reader
        .decode()
        .map_err(|e| PerceptualError::DecodeFailed(e.to_string()))?;
    let hash = hasher().hash_image(&img);
    let bytes = hash.as_bytes();
    // Phase 42 post-review (M1) — defend the discrimination floor.
    // `fold_to_u64` gives each byte its own lane in the `u64`, so the
    // fold is loss-free for any output up to 8 bytes (the default 8×8
    // DoubleGradient lands at 5 bytes / 40 bits). Only a larger config
    // — e.g. a future `hash_size(16, 16)` bump — would exceed 8 bytes
    // and start XOR-collapsing lanes, silently halving discriminating
    // power without any compile-time signal. Assert the ≤8-byte bound
    // so such a misconfig fails loudly at the caller's first hash, not
    // silently in user data.
    debug_assert!(
        bytes.len() <= 8,
        "freally-perceptual: hash output is {} bytes; fold_to_u64 is only \
         loss-free up to 8 bytes — a hash_size(16,16)-style bump needs a real \
         mix function in fold_to_u64",
        bytes.len()
    );
    Ok(fold_to_u64(bytes))
}

/// Fold the `ImageHash` byte buffer into a `u64`. The upstream
/// `ImageHash` for the default DoubleGradient `8×8` config lands at
/// 5 bytes (40 bits), which fits in a `u64`; the byte-aligned XOR fold
/// below gives each byte its own lane and is loss-free for any output
/// up to 8 bytes. For configs that exceed 8 bytes the fold is lossy by
/// construction — see the `debug_assert!` in `image_hash` above for the
/// loud-failure signal a misconfigured hash size triggers in dev
/// builds.
fn fold_to_u64(bytes: &[u8]) -> u64 {
    let mut acc: u64 = 0;
    for (i, b) in bytes.iter().enumerate() {
        acc ^= (*b as u64) << ((i % 8) * 8);
    }
    acc
}

/// Normalised Hamming distance between two perceptual hashes, over the
/// [`HASH_BITS`] a hash carries. Returns a `f32` in `[0.0, 1.0]`:
///
/// - `0.0` — bit-identical
/// - `0.5` — random (half the bits flipped on average)
/// - `1.0` — every bit inverted (extremely rare in practice)
///
/// Divided by 64, a hash's 40 bits could only reach 0.625, a random pair
/// scored about 0.31, and the 0.10 threshold let 15% of the bits differ
/// (Gemini's review, B-63).
///
/// The UI compares this against [`SIMILARITY_DEFAULT_THRESHOLD`] when
/// rendering the "looks visually identical" warning.
pub fn similarity(a: u64, b: u64) -> f32 {
    let differing_bits = (a ^ b).count_ones() as f32;
    (differing_bits / HASH_BITS as f32).min(1.0)
}

/// The largest picture hashed: 16384 pixels a side and 512 MiB decoded
/// (Gemini's review, S-42).
fn decode_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(512 * 1024 * 1024);
    limits
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-63 (Gemini, 2026-12-01): the image hash carries 40 bits, but
    /// the distance was divided by 64, so two hashes differing in every bit
    /// scored 0.625, a random pair about 0.31 instead of 0.5, and the 0.10
    /// threshold let 15% of the bits differ.
    #[test]
    fn similarity_is_measured_over_the_hashs_own_bits() {
        let all_forty = (1u64 << 40) - 1;
        assert_eq!(similarity(0, all_forty), 1.0);
        assert!((similarity(0, 1) - 1.0 / 40.0).abs() < f32::EPSILON);
    }

    /// [`HASH_BITS`] is what the hasher really makes.
    #[test]
    fn hash_bits_match_the_hasher() {
        let img = image::DynamicImage::new_rgb8(32, 32);
        let made = hasher().hash_image(&img).as_bytes().len() as u32 * 8;
        assert_eq!(made, HASH_BITS);
    }

    #[test]
    fn similarity_of_identical_hashes_is_zero() {
        assert_eq!(similarity(0xDEADBEEF, 0xDEADBEEF), 0.0);
        assert_eq!(similarity(0, 0), 0.0);
        assert_eq!(similarity(u64::MAX, u64::MAX), 0.0);
    }

    #[test]
    fn similarity_of_inverse_is_one() {
        assert_eq!(similarity(0, u64::MAX), 1.0);
        assert_eq!(similarity(0xFF, !0xFFu64), 1.0);
    }

    /// One bit of the hash's 40 (it pinned 1/64, the divisor B-63 fixed).
    #[test]
    fn similarity_one_bit_difference_is_one_over_the_hash_bits() {
        let s = similarity(0, 1);
        assert!((s - (1.0 / HASH_BITS as f32)).abs() < f32::EPSILON);
    }

    #[test]
    fn similarity_is_symmetric() {
        let a = 0x123456789ABCDEF0;
        let b = 0xFEDCBA9876543210;
        assert_eq!(similarity(a, b), similarity(b, a));
    }

    #[test]
    fn audio_kind_returns_not_implemented() {
        let path = std::path::Path::new("dummy.mp3");
        let err = perceptual_hash(path, PerceptualKind::Audio).unwrap_err();
        assert!(matches!(err, PerceptualError::AudioNotImplemented));
    }

    #[test]
    fn nonexistent_file_yields_decode_failed_or_io_error() {
        let path = std::path::Path::new("nope-this-doesnt-exist-anywhere-12345.png");
        let err = perceptual_hash(path, PerceptualKind::Image).unwrap_err();
        // `image::open` returns its own error for missing files, so
        // the path here is `DecodeFailed`. Either is acceptable —
        // both are caught + classified rather than panicking.
        assert!(matches!(
            err,
            PerceptualError::DecodeFailed(_) | PerceptualError::Io(_)
        ));
    }

    #[test]
    fn perceptual_kind_serde_round_trip() {
        for &kind in &[PerceptualKind::Image, PerceptualKind::Audio] {
            let json = serde_json::to_string(&kind).unwrap();
            let back: PerceptualKind = serde_json::from_str(&json).unwrap();
            assert_eq!(kind, back);
        }
    }

    #[test]
    fn fold_to_u64_handles_short_and_long_buffers() {
        // 8-byte buffer (the dHash 8x8 default) round-trips verbatim.
        let bytes_8 = [0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE, 0xBA, 0xBE];
        let folded = fold_to_u64(&bytes_8);
        // Bytes are LE-shifted into the u64.
        let expected = 0xBEBAFECAEFBEADDE_u64;
        assert_eq!(folded, expected);

        // 1-byte buffer doesn't underflow.
        assert_eq!(fold_to_u64(&[0x42]), 0x42);

        // Empty buffer is zero.
        assert_eq!(fold_to_u64(&[]), 0);
    }

    #[test]
    fn default_threshold_is_in_range() {
        // Belt-and-suspenders gate against a future tweak that nudges
        // the constant outside the (0, 0.5) sane range. Clippy
        // auto-fires `assertions-on-constants` on raw `assert!(K > 0)`,
        // so we channel through a non-const helper to keep the lint
        // happy while still surfacing the invariant in a unit test.
        fn in_range(t: f32) -> bool {
            t > 0.0 && t < 0.5
        }
        assert!(in_range(SIMILARITY_DEFAULT_THRESHOLD));
    }
}
