//! RFC 3161 timestamping (behind the `tsa` feature).
//!
//! Until 2026-11-18 this was a stub that failed every request, so a TSA
//! URL in Settings → Forensic cost the job its whole manifest (roadmap
//! 17.5t). Now the request is real, and small enough to read whole:
//!
//! - **the request** (`TimeStampReq`, §2.4.1): version 1, the SHA-256 of
//!   the manifest's signing bytes ([`manifest_signing_bytes`]: the
//!   manifest with its signature and timestamp cleared, the same bytes
//!   the ed25519 signature covers), a random 64-bit nonce, and `certReq`
//!   so the token carries the TSA's certificate. DER, written here: the
//!   shape never varies;
//! - **the answer** (`TimeStampResp`, §2.4.2): its status must be
//!   *granted* (0) or *granted with mods* (1); its token's `TSTInfo` must
//!   carry our hash and our nonce, else it is refused; its `genTime` is
//!   the [`Rfc3161Token::stamped_at`];
//! - **the check** ([`verify`]): the token's `TSTInfo` hash against the
//!   manifest as it stands. A changed manifest no longer matches.
//!
//! ⚠ What is not checked here: the TSA's own CMS signature over the
//! token and its certificate chain. That proves *who* stamped it, and is
//! checked with the TSA's published certificate (for example
//! `openssl ts -verify -data … -in token.der -CAfile tsa.pem`); the
//! token is kept whole (`token_der`) for exactly that.

use chrono::{DateTime, NaiveDateTime, Utc};
use sha2::{Digest, Sha256};

use crate::error::{ProvenanceError, ProvenanceErrorKind};
use crate::manifest::{ProvenanceManifest, Rfc3161Token, manifest_signing_bytes};

/// The SHA-256 OID, 2.16.840.1.101.3.4.2.1, its DER content bytes.
const SHA256_OID: [u8; 9] = [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];
/// How long a TSA is given to answer.
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
/// A TSA's answer is a few KiB; anything far larger is refused unread.
const ANSWER_LIMIT: u64 = 256 * 1024;

fn failed(detail: impl Into<String>) -> ProvenanceError {
    ProvenanceError::classify(ProvenanceErrorKind::TsaRequestFailed, detail)
}

/// The hash a TSA is asked to stamp for `manifest`.
fn imprint_of(manifest: &ProvenanceManifest) -> Result<[u8; 32], ProvenanceError> {
    Ok(Sha256::digest(manifest_signing_bytes(manifest)?).into())
}

/// Ask the TSA at `tsa_url` to timestamp `manifest`.
pub(crate) fn request(
    tsa_url: &str,
    manifest: &ProvenanceManifest,
) -> Result<Rfc3161Token, ProvenanceError> {
    if !(tsa_url.starts_with("https://") || tsa_url.starts_with("http://")) {
        return Err(failed(format!("not an http(s) URL: {tsa_url}")));
    }
    let imprint = imprint_of(manifest)?;
    let nonce: u64 = rand::random::<u64>() >> 1; // positive in a signed INTEGER
    let body = encode_request(&imprint, nonce);
    // No redirect is followed (S-30): the TSA named in Settings answers, or
    // nothing does.
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| failed(format!("HTTP client: {e}")))?;
    let reply = client
        .post(tsa_url)
        .header("Content-Type", "application/timestamp-query")
        .header("Accept", "application/timestamp-reply")
        .body(body)
        .send()
        .map_err(|e| failed(format!("{tsa_url}: {e}")))?;
    if !reply.status().is_success() {
        return Err(failed(format!("{tsa_url}: HTTP {}", reply.status())));
    }
    if reply.content_length().is_some_and(|n| n > ANSWER_LIMIT) {
        return Err(failed(format!(
            "{tsa_url}: an answer too large to be a timestamp"
        )));
    }
    // Read through the limit: a chunked answer has no length to check
    // first, and must never be held whole past it.
    let bytes = read_bounded(reply, ANSWER_LIMIT)?;
    let (token_der, info) = parse_response(&bytes)?;
    if info.imprint != imprint {
        return Err(failed("the TSA stamped another hash than the manifest's"));
    }
    if info.nonce != Some(nonce) {
        return Err(failed("the TSA's answer does not carry our nonce"));
    }
    Ok(Rfc3161Token {
        tsa_url: tsa_url.to_string(),
        token_der,
        stamped_at: info.gen_time,
    })
}

/// Check that `token` stamps `manifest` as it stands: its hash is the
/// manifest's (see the module's note on the TSA's own signature).
pub(crate) fn verify(
    token: &Rfc3161Token,
    manifest: &ProvenanceManifest,
) -> Result<(), ProvenanceError> {
    let info = parse_token(&token.token_der)?;
    if info.imprint != imprint_of(manifest)? {
        return Err(failed("the timestamp stamps another manifest"));
    }
    // The time kept beside the token is the token's own (Gemini's review,
    // S-30: it was never compared, so it could be backdated).
    if info.gen_time != token.stamped_at {
        return Err(failed("the recorded stamp time is not the token's own"));
    }
    Ok(())
}

/// A TSA's answer, read to at most `limit` bytes.
fn read_bounded(reader: impl std::io::Read, limit: u64) -> Result<Vec<u8>, ProvenanceError> {
    use std::io::Read as _;
    let mut out = Vec::new();
    reader
        .take(limit + 1)
        .read_to_end(&mut out)
        .map_err(|e| failed(format!("reading the answer: {e}")))?;
    if out.len() as u64 > limit {
        return Err(failed("an answer too large to be a timestamp"));
    }
    Ok(out)
}

// --- DER, written --------------------------------------------------------

fn tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    let n = content.len();
    if n < 0x80 {
        out.push(n as u8);
    } else {
        let len = n.to_be_bytes();
        let skip = len.iter().take_while(|b| **b == 0).count();
        out.push(0x80 | (len.len() - skip) as u8);
        out.extend_from_slice(&len[skip..]);
    }
    out.extend_from_slice(content);
    out
}

/// A non-negative INTEGER in its fewest bytes.
fn integer(value: u64) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    let skip = bytes.iter().take_while(|b| **b == 0).count().min(7);
    let mut content = bytes[skip..].to_vec();
    if content[0] & 0x80 != 0 {
        content.insert(0, 0);
    }
    tlv(0x02, &content)
}

/// `TimeStampReq` for a SHA-256 imprint, with a nonce and `certReq`.
fn encode_request(imprint: &[u8; 32], nonce: u64) -> Vec<u8> {
    let algorithm = tlv(0x30, &[tlv(0x06, &SHA256_OID), vec![0x05, 0x00]].concat());
    let message_imprint = tlv(0x30, &[algorithm, tlv(0x04, imprint)].concat());
    tlv(
        0x30,
        &[
            integer(1),
            message_imprint,
            integer(nonce),
            vec![0x01, 0x01, 0xff],
        ]
        .concat(),
    )
}

// --- DER, read -----------------------------------------------------------

/// One element: its tag, its content, and what follows it.
fn element(input: &[u8]) -> Result<(u8, &[u8], &[u8]), ProvenanceError> {
    let bad = || failed("the TSA's answer is not DER");
    let (&tag, rest) = input.split_first().ok_or_else(bad)?;
    let (&first, rest) = rest.split_first().ok_or_else(bad)?;
    let (len, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 || count > 4 || rest.len() < count {
            return Err(bad());
        }
        let len = rest[..count]
            .iter()
            .fold(0usize, |n, b| (n << 8) | usize::from(*b));
        (len, &rest[count..])
    };
    if rest.len() < len {
        return Err(bad());
    }
    Ok((tag, &rest[..len], &rest[len..]))
}

/// The element with `tag`, or an error naming what was wanted.
fn expect<'a>(
    input: &'a [u8],
    tag: u8,
    what: &str,
) -> Result<(&'a [u8], &'a [u8]), ProvenanceError> {
    let (got, content, rest) = element(input)?;
    if got == tag {
        Ok((content, rest))
    } else {
        Err(failed(format!("the TSA's answer: {what} expected")))
    }
}

fn read_u64(content: &[u8]) -> Result<u64, ProvenanceError> {
    let digits = match content {
        [0, rest @ ..] => rest,
        all => all,
    };
    if digits.len() > 8 {
        return Err(failed("the TSA's answer: an INTEGER too large"));
    }
    Ok(digits.iter().fold(0u64, |n, b| (n << 8) | u64::from(*b)))
}

/// What a token says.
#[derive(Debug, PartialEq, Eq)]
struct TstInfo {
    imprint: [u8; 32],
    gen_time: DateTime<Utc>,
    nonce: Option<u64>,
}

/// A `TimeStampResp`: granted, and its token (the whole `ContentInfo`).
fn parse_response(bytes: &[u8]) -> Result<(Vec<u8>, TstInfo), ProvenanceError> {
    let (resp, _) = expect(bytes, 0x30, "TimeStampResp")?;
    let (status_info, rest) = expect(resp, 0x30, "PKIStatusInfo")?;
    let (status, _) = expect(status_info, 0x02, "PKIStatus")?;
    let status = read_u64(status)?;
    if status > 1 {
        return Err(failed(format!(
            "the TSA refused the request (status {status})"
        )));
    }
    let (tag, content, _) = element(rest)?;
    if tag != 0x30 {
        return Err(failed("the TSA granted no token"));
    }
    // The token whole, its own tag and length included.
    let token_len = rest.len() - element(rest)?.2.len();
    let token = rest[..token_len].to_vec();
    let _ = content;
    let info = parse_token(&token)?;
    Ok((token, info))
}

/// `ContentInfo` → `SignedData` → `encapContentInfo` → `TSTInfo`.
fn parse_token(token: &[u8]) -> Result<TstInfo, ProvenanceError> {
    let (content_info, _) = expect(token, 0x30, "ContentInfo")?;
    let (_, rest) = expect(content_info, 0x06, "contentType")?;
    let (explicit, _) = expect(rest, 0xa0, "[0] content")?;
    let (signed_data, _) = expect(explicit, 0x30, "SignedData")?;
    let (_, rest) = expect(signed_data, 0x02, "version")?;
    let (_, rest) = expect(rest, 0x31, "digestAlgorithms")?;
    let (encap, _) = expect(rest, 0x30, "encapContentInfo")?;
    let (_, rest) = expect(encap, 0x06, "eContentType")?;
    let (explicit, _) = expect(rest, 0xa0, "[0] eContent")?;
    let (octets, _) = expect(explicit, 0x04, "eContent")?;
    parse_tst_info(octets)
}

fn parse_tst_info(bytes: &[u8]) -> Result<TstInfo, ProvenanceError> {
    let (info, _) = expect(bytes, 0x30, "TSTInfo")?;
    let (_, rest) = expect(info, 0x02, "version")?;
    let (_, rest) = expect(rest, 0x06, "policy")?;
    let (imprint, rest) = expect(rest, 0x30, "messageImprint")?;
    let (algorithm, hashed) = expect(imprint, 0x30, "hashAlgorithm")?;
    let (oid, _) = expect(algorithm, 0x06, "hashAlgorithm's OID")?;
    if oid != SHA256_OID {
        return Err(failed("the TSA stamped with another hash than SHA-256"));
    }
    let (hashed, _) = expect(hashed, 0x04, "hashedMessage")?;
    let imprint: [u8; 32] = hashed
        .try_into()
        .map_err(|_| failed("the TSA's hash is not 32 bytes"))?;
    let (_, rest) = expect(rest, 0x02, "serialNumber")?;
    let (gen_time, mut rest) = expect(rest, 0x18, "genTime")?;
    let gen_time = parse_generalized_time(gen_time)?;
    // accuracy SEQUENCE OPTIONAL, ordering BOOLEAN DEFAULT FALSE, nonce INTEGER OPTIONAL.
    let mut nonce = None;
    while !rest.is_empty() {
        let (tag, content, next) = element(rest)?;
        match tag {
            0x30 | 0x01 => {}
            0x02 => {
                nonce = Some(read_u64(content)?);
                break;
            }
            _ => break,
        }
        rest = next;
    }
    Ok(TstInfo {
        imprint,
        gen_time,
        nonce,
    })
}

/// `YYYYMMDDHHMMSS[.f…]Z`.
fn parse_generalized_time(raw: &[u8]) -> Result<DateTime<Utc>, ProvenanceError> {
    let text = std::str::from_utf8(raw).map_err(|_| failed("the TSA's time is not text"))?;
    let text = text
        .strip_suffix('Z')
        .ok_or_else(|| failed("the TSA's time is not UTC"))?;
    let whole = text.split('.').next().unwrap_or(text);
    let at = NaiveDateTime::parse_from_str(whole, "%Y%m%d%H%M%S")
        .map_err(|e| failed(format!("the TSA's time: {e}")))?;
    Ok(at.and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A TSA's answer, built the way one is laid out: what the parser
    /// must read, with the hash, nonce and time given.
    fn answer(status: u64, imprint: &[u8; 32], nonce: Option<u64>, time: &str) -> Vec<u8> {
        let algorithm = tlv(0x30, &[tlv(0x06, &SHA256_OID), vec![0x05, 0x00]].concat());
        let message_imprint = tlv(0x30, &[algorithm.clone(), tlv(0x04, imprint)].concat());
        let mut info = vec![
            integer(1),
            tlv(0x06, &[0x2b, 0x06, 0x01, 0x04, 0x01]),
            message_imprint,
            integer(42),
            tlv(0x18, time.as_bytes()),
            tlv(0x30, &integer(1)), // accuracy
            vec![0x01, 0x01, 0x00], // ordering
        ];
        if let Some(n) = nonce {
            info.push(integer(n));
        }
        let tst_info = tlv(0x30, &info.concat());
        let encap = tlv(
            0x30,
            &[
                tlv(
                    0x06,
                    &[
                        0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x01, 0x04,
                    ],
                ),
                tlv(0xa0, &tlv(0x04, &tst_info)),
            ]
            .concat(),
        );
        let signed_data = tlv(
            0x30,
            &[integer(3), tlv(0x31, &algorithm), encap, tlv(0x31, &[])].concat(),
        );
        let token = tlv(
            0x30,
            &[
                tlv(
                    0x06,
                    &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x02],
                ),
                tlv(0xa0, &signed_data),
            ]
            .concat(),
        );
        tlv(0x30, &[tlv(0x30, &integer(status)), token].concat())
    }

    #[test]
    fn the_request_is_the_der_rfc_3161_asks_for() {
        let req = encode_request(&[0xab; 32], 0x0102);
        // SEQUENCE { INTEGER 1, SEQUENCE { SEQUENCE { OID, NULL }, OCTET STRING[32] }, INTEGER, BOOLEAN TRUE }
        // 3 (version) + 51 (imprint: 2 + algorithm 15 + hash 34) + 4 (nonce) + 3 (certReq) = 61
        assert_eq!(&req[..5], &[0x30, 0x3d, 0x02, 0x01, 0x01]);
        assert_eq!(&req[5..9], &[0x30, 0x31, 0x30, 0x0d]);
        assert_eq!(
            &req[9..20],
            &[
                0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01
            ]
        );
        assert_eq!(&req[20..24], &[0x05, 0x00, 0x04, 0x20]);
        assert_eq!(
            &req[req.len() - 7..],
            &[0x02, 0x02, 0x01, 0x02, 0x01, 0x01, 0xff]
        );
        assert_eq!(req.len(), 2 + 0x3d);
    }

    /// A TSA that answers without end (chunked, no length) is read only to
    /// the limit, then refused: never held in memory whole.
    #[test]
    fn an_answer_without_end_is_refused_past_its_limit() {
        let err = read_bounded(std::io::repeat(0x30), ANSWER_LIMIT).unwrap_err();
        assert!(err.to_string().contains("too large"), "{err}");
        let small = read_bounded(&[0x30u8, 0x00][..], ANSWER_LIMIT).unwrap();
        assert_eq!(small, vec![0x30, 0x00]);
    }

    #[test]
    fn an_integer_keeps_its_sign_bit_clear() {
        assert_eq!(integer(1), vec![0x02, 0x01, 0x01]);
        assert_eq!(integer(0x80), vec![0x02, 0x02, 0x00, 0x80]);
        assert_eq!(integer(0), vec![0x02, 0x01, 0x00]);
    }

    #[test]
    fn a_granted_answer_gives_its_hash_nonce_time_and_whole_token() {
        let bytes = answer(0, &[7; 32], Some(99), "20261118153012.25Z");
        let (token, info) = parse_response(&bytes).unwrap();
        assert_eq!(info.imprint, [7; 32]);
        assert_eq!(info.nonce, Some(99));
        assert_eq!(info.gen_time.to_rfc3339(), "2026-11-18T15:30:12+00:00");
        assert_eq!(token[0], 0x30, "the token is the whole ContentInfo");
        assert_eq!(parse_token(&token).unwrap(), info);
    }

    #[test]
    fn a_refused_or_broken_answer_is_an_error() {
        let refused = answer(2, &[7; 32], Some(1), "20261118153012Z");
        assert!(
            parse_response(&refused)
                .unwrap_err()
                .to_string()
                .contains("refused")
        );
        let mut cut = answer(0, &[7; 32], Some(1), "20261118153012Z");
        cut.truncate(cut.len() - 10);
        assert!(parse_response(&cut).is_err());
        assert!(parse_response(b"<html>").is_err());
        assert!(parse_response(&[]).is_err());
    }

    #[test]
    fn a_token_stamps_only_the_manifest_it_was_made_for() {
        let manifest = crate::manifest::tests::sample_manifest();
        let imprint = imprint_of(&manifest).unwrap();
        let bytes = answer(0, &imprint, Some(5), "20261118153012Z");
        let (token_der, info) = parse_response(&bytes).unwrap();
        let token = Rfc3161Token {
            tsa_url: "https://tsa.example/tsr".into(),
            token_der,
            stamped_at: info.gen_time,
        };
        verify(&token, &manifest).expect("it stamps this manifest");
        let mut changed = manifest.clone();
        changed.user = "someone else".into();
        assert!(
            verify(&token, &changed).is_err(),
            "a changed manifest no longer matches"
        );
    }

    /// S-30 (Gemini, 2026-12-01): the time kept beside a token was never
    /// compared with the token's own genTime, so it could be backdated.
    #[test]
    fn a_token_whose_recorded_time_is_not_its_own_is_refused() {
        let manifest = crate::manifest::tests::sample_manifest();
        let imprint = imprint_of(&manifest).unwrap();
        let bytes = answer(0, &imprint, Some(5), "20261118153012Z");
        let (token_der, info) = parse_response(&bytes).unwrap();
        let backdated = Rfc3161Token {
            tsa_url: "https://tsa.example/tsr".into(),
            token_der,
            stamped_at: info.gen_time - chrono::Duration::days(365),
        };
        assert!(verify(&backdated, &manifest).is_err());
    }

    /// The real thing, once, by hand: `cargo test -p freally-provenance
    /// --features tsa -- --ignored a_public_tsa`. Sends one SHA-256 of a
    /// test manifest to freetsa.org.
    #[test]
    #[ignore = "reaches a public TSA over the network"]
    fn a_public_tsa_stamps_a_manifest() {
        let manifest = crate::manifest::tests::sample_manifest();
        let token = request(crate::DEFAULT_TSA_URL, &manifest).expect("freetsa.org answers");
        verify(&token, &manifest).expect("its token stamps the manifest");
        assert!(token.stamped_at.timestamp() > 1_700_000_000);
    }
}
