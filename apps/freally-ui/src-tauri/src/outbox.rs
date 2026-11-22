//! What a running job tells the window, gathered before it is sent.
//!
//! The runner used to cross the webview boundary for every copied file:
//! a `file-activity` when it started, another when it finished, a
//! `job-progress` and a `globals-tick` (with a snapshot of every queue)
//! for the tree's new count. The copy engine waits on the runner's
//! event channel, so a folder of small files copied only as fast as the
//! window could be told about it, and the window's own thread was held
//! by thousands of messages a second.
//!
//! [`ActivityBatch`] holds the rows of one send. A second event about a
//! file whose row is still waiting is folded into that row by the same
//! rule the window applies when it receives them one after another
//! (`flushActivityQueue` in `src/lib/stores.ts`), so the window ends in
//! the same state it would have reached from the single events: a file
//! that starts and finishes between two sends is one row, not two.

use std::collections::HashMap;

use crate::ipc::FileActivityDto;

/// How often the runner sends what it has gathered: often enough that
/// the list and the ring move smoothly, seldom enough that a window is
/// told ten things a second, not ten thousand.
pub(crate) const SEND_EVERY: std::time::Duration = std::time::Duration::from_millis(100);

/// Rows (activity or history) the runner holds before it sends early,
/// so a burst of tiny files cannot grow one message without bound.
pub(crate) const SEND_AT_ROWS: usize = 512;

/// The activity rows of the next `file-activity-batch`, in order.
#[derive(Debug, Default)]
pub(crate) struct ActivityBatch {
    rows: Vec<FileActivityDto>,
    /// Where each file's newest waiting row sits in `rows`, by source.
    newest: HashMap<String, usize>,
}

impl ActivityBatch {
    /// Add an event: folded into the file's waiting row where the window
    /// would end in the same state, appended otherwise.
    pub(crate) fn push(&mut self, row: FileActivityDto) {
        if let Some(&at) = self.newest.get(&row.src)
            && fold(&mut self.rows[at], &row)
        {
            return;
        }
        self.newest.insert(row.src.clone(), self.rows.len());
        self.rows.push(row);
    }

    pub(crate) fn len(&self) -> usize {
        self.rows.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The rows to send now; the batch is empty afterwards.
    pub(crate) fn take(&mut self) -> Vec<FileActivityDto> {
        self.newest.clear();
        std::mem::take(&mut self.rows)
    }
}

/// One file the engine is copying: where it goes and, once its verify
/// pass has run, the source's digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileInFlight {
    pub(crate) dst: std::path::PathBuf,
    pub(crate) hash_hex: Option<String>,
}

/// The files a job has in flight, by source path.
///
/// ⛔ Keyed by file, never "the file that started last". A tree copies
/// several files at once on one event channel, so one file's events sit
/// between another's. The runner used to keep a single slot: every start
/// replaced it, so with four files in flight most files reached their
/// finish with the slot holding another file or nothing, and their
/// history rows were written against the wrong file or not at all
/// (10 000 files copied, 3 874 history rows, measured 2026-11-16); a
/// verify digest could land on another file's row and be printed on its
/// copy certificate; the activity list ticked the wrong row done.
#[derive(Debug, Default)]
pub(crate) struct InFlight {
    files: HashMap<std::path::PathBuf, FileInFlight>,
}

impl InFlight {
    /// A file started (again, for a re-copy: it starts afresh).
    pub(crate) fn started(&mut self, src: std::path::PathBuf, dst: std::path::PathBuf) {
        self.files.insert(
            src,
            FileInFlight {
                dst,
                hash_hex: None,
            },
        );
    }

    /// A file's verify pass matched: its source digest, kept for its row.
    pub(crate) fn verified(&mut self, src: &std::path::Path, hash_hex: String) {
        if let Some(file) = self.files.get_mut(src) {
            file.hash_hex = Some(hash_hex);
        }
    }

    /// A file is done (copied or failed): what was kept for it.
    pub(crate) fn finished(&mut self, src: &std::path::Path) -> Option<FileInFlight> {
        self.files.remove(src)
    }

    /// The one file in flight, if there is exactly one. The engine's
    /// per-file progress says how far, not which file: it can only be put
    /// on a row when no other file could have sent it.
    pub(crate) fn sole(&self) -> Option<&std::path::Path> {
        if self.files.len() == 1 {
            self.files.keys().next().map(|src| src.as_path())
        } else {
            None
        }
    }
}

/// Fold `new` into the waiting row `held`, as the window's reducer
/// would apply the two in turn. `false` means "keep both".
///
/// The window ignores a `progress` for a row it already shows as done or
/// failed (a late tick must not reopen a finished row), and it judges
/// that by the row **it holds**, which this side cannot see. So two
/// events are folded only where the window ends in the same state
/// whatever it holds:
///
/// - a tick after a finish is dropped, as the window would drop it;
/// - a tick after a tick replaces it (both are kept or both ignored);
/// - a tick after anything else (a start, a source that changed) is kept
///   apart: the first reopens the row, and only then does the tick apply;
/// - anything after a tick replaces it only where it leaves nothing of
///   the tick behind, because the window may have ignored that tick;
/// - any other pair is always applied in turn, so it folds.
fn fold(held: &mut FileActivityDto, new: &FileActivityDto) -> bool {
    if new.phase == "progress" {
        if matches!(held.phase, "done" | "error") {
            // The window would drop it.
            return true;
        }
        if held.phase != "progress" {
            return false;
        }
    } else if held.phase == "progress" {
        let leaves_nothing = (held.bytes_total == 0 || new.bytes_total > 0)
            && (held.dst.is_empty() || !new.dst.is_empty())
            && (!held.is_dir || new.is_dir)
            && (held.message.is_none() || new.message.is_some());
        if !leaves_nothing {
            return false;
        }
    }
    held.seq = new.seq;
    held.phase = new.phase;
    held.bytes_done = new.bytes_done;
    if new.bytes_total > 0 {
        held.bytes_total = new.bytes_total;
    }
    if !new.dst.is_empty() {
        held.dst.clone_from(&new.dst);
    }
    held.is_dir |= new.is_dir;
    if new.message.is_some() {
        held.message.clone_from(&new.message);
    }
    true
}

#[cfg(test)]
mod in_flight_tests {
    use std::path::{Path, PathBuf};

    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    /// The sequence four workers make of a tree: starts, digests and
    /// finishes of different files between one another. The single slot
    /// it replaces kept only the last start, so `a` and `b` finished
    /// with `d`'s paths or nothing, and `b`'s digest landed on `d`.
    #[test]
    fn files_copying_side_by_side_each_keep_their_own_paths_and_digest() {
        let mut in_flight = InFlight::default();
        for name in ["a", "b", "c", "d"] {
            in_flight.started(p(&format!("/s/{name}")), p(&format!("/d/{name}")));
        }
        in_flight.verified(Path::new("/s/b"), "b0b".into());
        in_flight.verified(Path::new("/s/a"), "a0a".into());

        let b = in_flight
            .finished(Path::new("/s/b"))
            .expect("b was in flight");
        assert_eq!(b.dst, p("/d/b"));
        assert_eq!(b.hash_hex.as_deref(), Some("b0b"));

        let a = in_flight
            .finished(Path::new("/s/a"))
            .expect("a was in flight");
        assert_eq!(a.dst, p("/d/a"));
        assert_eq!(a.hash_hex.as_deref(), Some("a0a"));

        let d = in_flight
            .finished(Path::new("/s/d"))
            .expect("d was in flight");
        assert_eq!(d.hash_hex, None, "no digest of another file's");
        assert!(in_flight.finished(Path::new("/s/c")).is_some());
        assert!(
            in_flight.finished(Path::new("/s/c")).is_none(),
            "finished once"
        );
    }

    #[test]
    fn a_failed_file_leaves_the_others_in_flight() {
        let mut in_flight = InFlight::default();
        in_flight.started(p("/s/a"), p("/d/a"));
        in_flight.started(p("/s/b"), p("/d/b"));
        // the old slot was cleared outright by any failure
        assert!(in_flight.finished(Path::new("/s/a")).is_some());
        assert_eq!(
            in_flight.finished(Path::new("/s/b")).map(|f| f.dst),
            Some(p("/d/b"))
        );
    }

    #[test]
    fn a_progress_tick_is_put_on_a_row_only_when_one_file_could_have_sent_it() {
        let mut in_flight = InFlight::default();
        assert_eq!(in_flight.sole(), None);
        in_flight.started(p("/s/big"), p("/d/big"));
        assert_eq!(in_flight.sole(), Some(Path::new("/s/big")));
        in_flight.started(p("/s/small"), p("/d/small"));
        assert_eq!(in_flight.sole(), None);
        in_flight.finished(Path::new("/s/small"));
        assert_eq!(in_flight.sole(), Some(Path::new("/s/big")));
    }

    #[test]
    fn a_re_copy_starts_its_file_afresh() {
        let mut in_flight = InFlight::default();
        in_flight.started(p("/s/a"), p("/d/a"));
        in_flight.verified(Path::new("/s/a"), "old".into());
        in_flight.started(p("/s/a"), p("/d/a"));
        assert_eq!(
            in_flight.finished(Path::new("/s/a")).unwrap().hash_hex,
            None
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(seq: u64, phase: &'static str, src: &str) -> FileActivityDto {
        FileActivityDto {
            job_id: 7,
            seq,
            phase,
            src: src.to_string(),
            dst: String::new(),
            bytes_done: 0,
            bytes_total: 0,
            is_dir: false,
            message: None,
        }
    }

    fn start(seq: u64, src: &str, total: u64) -> FileActivityDto {
        FileActivityDto {
            dst: format!("D:/out/{src}"),
            bytes_total: total,
            ..row(seq, "start", src)
        }
    }

    fn done(seq: u64, src: &str, bytes: u64) -> FileActivityDto {
        FileActivityDto {
            bytes_done: bytes,
            bytes_total: bytes,
            ..row(seq, "done", src)
        }
    }

    fn progress(seq: u64, src: &str, bytes: u64, total: u64) -> FileActivityDto {
        FileActivityDto {
            bytes_done: bytes,
            bytes_total: total,
            ..row(seq, "progress", src)
        }
    }

    /// The window's reducer, as `stores.ts` applies one event to the row
    /// it holds (`None`: it holds no row for the file yet).
    fn window_applies(held: Option<FileActivityDto>, p: &FileActivityDto) -> FileActivityDto {
        let Some(existing) = held else {
            return p.clone();
        };
        if matches!(existing.phase, "done" | "error") && p.phase == "progress" {
            return existing;
        }
        FileActivityDto {
            job_id: existing.job_id,
            seq: p.seq,
            phase: p.phase,
            src: existing.src.clone(),
            dst: if p.dst.is_empty() {
                existing.dst.clone()
            } else {
                p.dst.clone()
            },
            bytes_done: p.bytes_done,
            bytes_total: if p.bytes_total > 0 {
                p.bytes_total
            } else {
                existing.bytes_total
            },
            is_dir: p.is_dir || existing.is_dir,
            message: p.message.clone().or_else(|| existing.message.clone()),
        }
    }

    fn window_after(
        held: Option<FileActivityDto>,
        events: &[FileActivityDto],
    ) -> Option<FileActivityDto> {
        events
            .iter()
            .fold(held, |row, p| Some(window_applies(row, p)))
    }

    fn same(a: &Option<FileActivityDto>, b: &Option<FileActivityDto>) -> bool {
        match (a, b) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.seq == b.seq
                    && a.phase == b.phase
                    && a.src == b.src
                    && a.dst == b.dst
                    && a.bytes_done == b.bytes_done
                    && a.bytes_total == b.bytes_total
                    && a.is_dir == b.is_dir
                    && a.message == b.message
            }
            _ => false,
        }
    }

    #[test]
    fn a_small_file_that_starts_and_finishes_between_two_sends_is_one_row() {
        let mut batch = ActivityBatch::default();
        batch.push(start(1, "a.txt", 4096));
        batch.push(done(2, "a.txt", 4096));
        let rows = batch.take();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].phase, "done");
        assert_eq!(rows[0].seq, 2);
        assert_eq!(rows[0].bytes_done, 4096);
        assert_eq!(rows[0].bytes_total, 4096);
        // The finish says no destination; the start's is kept.
        assert_eq!(rows[0].dst, "D:/out/a.txt");
    }

    #[test]
    fn two_thousand_small_files_are_two_thousand_rows_not_four_thousand() {
        let mut batch = ActivityBatch::default();
        let mut seq = 0;
        for i in 0..2_000 {
            let name = format!("f{i}.bin");
            seq += 1;
            batch.push(start(seq, &name, 10));
            seq += 1;
            batch.push(done(seq, &name, 10));
        }
        assert_eq!(batch.len(), 2_000);
    }

    #[test]
    fn files_copying_side_by_side_keep_their_own_rows_and_their_order() {
        let mut batch = ActivityBatch::default();
        batch.push(start(1, "a", 10));
        batch.push(start(2, "b", 20));
        batch.push(done(3, "b", 20));
        batch.push(done(4, "a", 10));
        let rows = batch.take();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[0].src.as_str(), rows[0].phase, rows[0].bytes_done),
            ("a", "done", 10)
        );
        assert_eq!(
            (rows[1].src.as_str(), rows[1].phase, rows[1].bytes_done),
            ("b", "done", 20)
        );
    }

    #[test]
    fn a_failure_keeps_its_message() {
        let mut batch = ActivityBatch::default();
        batch.push(start(1, "a", 10));
        batch.push(FileActivityDto {
            message: Some("access denied".into()),
            ..row(2, "error", "a")
        });
        let rows = batch.take();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].phase, "error");
        assert_eq!(rows[0].message.as_deref(), Some("access denied"));
        assert_eq!(rows[0].bytes_total, 10);
    }

    #[test]
    fn a_late_tick_never_reopens_a_finished_row() {
        let mut batch = ActivityBatch::default();
        batch.push(done(1, "a", 10));
        batch.push(progress(2, "a", 5, 10));
        let rows = batch.take();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].phase, "done");
        assert_eq!(rows[0].seq, 1);
    }

    #[test]
    fn taking_the_rows_empties_the_batch() {
        let mut batch = ActivityBatch::default();
        batch.push(start(1, "a", 10));
        assert!(!batch.is_empty());
        assert_eq!(batch.take().len(), 1);
        assert!(batch.is_empty());
        // The same file again starts a new row: nothing is folded into a
        // row that was already sent.
        batch.push(done(2, "a", 10));
        assert_eq!(batch.take().len(), 1);
    }

    /// The promise the whole module rests on: whatever the window already
    /// shows for a file, and whatever the engine then says about it, the
    /// window ends in the same state from the folded rows as from the
    /// single events. Every sequence of up to four events, from every
    /// starting state.
    #[test]
    fn the_window_ends_where_the_single_events_would_have_left_it() {
        let alphabet: Vec<FileActivityDto> = vec![
            start(0, "a", 100),
            progress(0, "a", 40, 100),
            done(0, "a", 100),
            FileActivityDto {
                message: Some("gone".into()),
                ..row(0, "error", "a")
            },
            FileActivityDto {
                message: Some("size 1 → 2".into()),
                ..row(0, "source-changed", "a")
            },
        ];
        let holds: Vec<Option<FileActivityDto>> = vec![
            None,
            Some(FileActivityDto {
                dst: "D:/old/a".into(),
                bytes_total: 77,
                ..row(0, "pending", "a")
            }),
            Some(start(0, "a", 77)),
            Some(progress(0, "a", 7, 77)),
            Some(done(0, "a", 77)),
            Some(FileActivityDto {
                message: Some("before".into()),
                ..row(0, "error", "a")
            }),
        ];

        let mut checked = 0;
        for len in 1..=4usize {
            let mut picks = vec![0usize; len];
            loop {
                let events: Vec<FileActivityDto> = picks
                    .iter()
                    .enumerate()
                    .map(|(i, &p)| FileActivityDto {
                        seq: 10 + i as u64,
                        ..alphabet[p].clone()
                    })
                    .collect();
                let mut batch = ActivityBatch::default();
                for e in &events {
                    batch.push(e.clone());
                }
                let folded = batch.take();
                for held in &holds {
                    let one_by_one = window_after(held.clone(), &events);
                    let from_batch = window_after(held.clone(), &folded);
                    assert!(
                        same(&one_by_one, &from_batch),
                        "holding {:?}, events {:?}:\n one by one {:?}\n folded     {:?}",
                        held.as_ref().map(|h| h.phase),
                        events.iter().map(|e| e.phase).collect::<Vec<_>>(),
                        one_by_one,
                        from_batch,
                    );
                    checked += 1;
                }
                // Next combination.
                let mut i = 0;
                while i < len {
                    picks[i] += 1;
                    if picks[i] < alphabet.len() {
                        break;
                    }
                    picks[i] = 0;
                    i += 1;
                }
                if i == len {
                    break;
                }
            }
        }
        assert_eq!(checked, (5 + 25 + 125 + 625) * holds.len());
    }
}
