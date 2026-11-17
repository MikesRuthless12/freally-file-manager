//! Phase 17.5 smoke test — the Freally family look, held from Rust.
//!
//! - every file of the shared hardware set and of the interface sounds is
//!   the set's, byte for byte, by its manifest, and nothing else is there
//!   (roadmap 17.5b; `scripts/family-art.mjs --check` is the same gate in
//!   Node);
//! - `src/fx/motion.json` is the timing table the sounds were made from;
//! - every sound lasts as long as its move, within 5 ms (17.5e).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// `apps/freally-ui`.
fn ui() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every file a manifest lists, checked; returns the paths it listed.
fn check_listed(root: &Path, files: &serde_json::Value) -> BTreeSet<String> {
    let mut listed = BTreeSet::new();
    for f in files.as_array().expect("a manifest lists its files") {
        let path = f["path"].as_str().expect("each file has a path");
        let bytes = fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(
            bytes.len() as u64,
            f["bytes"].as_u64().unwrap(),
            "{path}: its size"
        );
        assert_eq!(
            sha256_hex(&bytes),
            f["sha256"].as_str().unwrap(),
            "{path}: its bytes"
        );
        listed.insert(path.replace('\\', "/"));
    }
    listed
}

#[test]
fn the_hardware_set_is_the_playbooks_byte_for_byte() {
    let root = ui().join("public").join("ui").join("fader");
    let manifest = json(&root.join("manifest.json"));
    let listed = check_listed(&root, &manifest["files"]);
    assert!(
        listed.len() > 20,
        "the set was read ({} files)",
        listed.len()
    );
    let mut present = BTreeSet::new();
    for variant in ["dark", "light"] {
        for entry in fs::read_dir(root.join(variant)).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                present.insert(format!("{variant}/{}", entry.file_name().to_string_lossy()));
            }
        }
    }
    let extra: Vec<_> = present.difference(&listed).collect();
    assert!(extra.is_empty(), "files that are not the set's: {extra:?}");
}

#[test]
fn the_sounds_and_their_timing_table_are_the_playbooks() {
    let root = ui().join("public").join("ui").join("sfx").join("ui");
    let manifest = json(&root.join("manifest.json"));
    let listed = check_listed(&root, &manifest["files"]);
    let present: BTreeSet<String> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n != "manifest.json")
        .collect();
    assert_eq!(present, listed, "the sounds folder holds exactly the set");

    let table = fs::read(ui().join("src").join("fx").join("motion.json")).unwrap();
    assert_eq!(
        table.len() as u64,
        manifest["motion"]["bytes"].as_u64().unwrap()
    );
    assert_eq!(
        sha256_hex(&table),
        manifest["motion"]["sha256"].as_str().unwrap()
    );
}

/// A WAV's length in milliseconds, from its `fmt ` and `data` chunks.
fn wav_ms(bytes: &[u8]) -> f64 {
    assert_eq!(&bytes[0..4], b"RIFF");
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let u16_at = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let (mut rate, mut align) = (0u32, 0u16);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32_at(at + 4) as usize;
        if id == b"fmt " {
            rate = u32_at(at + 12);
            align = u16_at(at + 20);
        }
        if id == b"data" {
            return size as f64 / f64::from(align) / f64::from(rate) * 1000.0;
        }
        at += 8 + size + (size % 2);
    }
    panic!("a WAV with no data");
}

#[test]
fn every_sound_lasts_as_long_as_its_move() {
    let table = json(&ui().join("src").join("fx").join("motion.json"));
    let sounds = ui().join("public").join("ui").join("sfx").join("ui");
    let mut moves: Vec<(String, f64, String)> = table["moves"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, m)| {
            (
                name.clone(),
                m["ms"].as_f64().unwrap(),
                m["sound"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    moves.push((
        "still".into(),
        table["still"]["ms"].as_f64().unwrap(),
        table["still"]["sound"].as_str().unwrap().to_owned(),
    ));
    assert!(moves.len() >= 5, "the table was read");
    for (name, ms, sound) in moves {
        let length = wav_ms(&fs::read(sounds.join(&sound)).unwrap());
        assert!(
            (length - ms).abs() <= 5.0,
            "{name}: {sound} is {length:.1} ms, its move {ms} ms"
        );
    }
}
