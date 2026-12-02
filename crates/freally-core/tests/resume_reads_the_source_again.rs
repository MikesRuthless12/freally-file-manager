//! A resume never trusts that the source stood still (the RC review of the
//! journal, 2026-11-18). After a crash the app offers to resume at its next
//! start, which may be days later. The resume checked only the
//! destination's bytes against the hash the source had at the checkpoint,
//! so a source edited in the meantime was missed both ways: a finished
//! copy of the old file was kept as "already complete", and a half-made
//! one got the old beginning joined to the new end. Both reported success.
//! Now the source is read again too, and a source that changed is copied
//! afresh from its first byte.

use std::path::Path;

use freally_core::{CopyControl, CopyEvent, CopyOptions, JournalSink, ResumePlan, copy_file};
use std::sync::Arc;
use tokio::sync::mpsc;

/// A journal that serves one plan, as the real one would after a crash.
#[derive(Debug)]
struct Journal(ResumePlan);

impl JournalSink for Journal {
    fn checkpoint(&self, _: u64, _: &Path, _: u64, _: u64, _: [u8; 32]) {}
    fn finish_file(&self, _: u64, _: &Path, _: u64, _: [u8; 32]) {}
    fn resume_plan(&self, _: u64) -> ResumePlan {
        self.0.clone()
    }
    fn finish_job_succeeded(&self) {}
    fn finish_job_failed(&self) {}
    fn finish_job_cancelled(&self) {}
}

async fn copy_with(src: &Path, dst: &Path, plan: ResumePlan) -> Vec<CopyEvent> {
    let opts = CopyOptions {
        journal: Some(Arc::new(Journal(plan))),
        ..CopyOptions::default()
    };
    let (tx, mut rx) = mpsc::channel(1024);
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    let task =
        tokio::spawn(async move { copy_file(&src, &dst, opts, CopyControl::new(), tx).await });
    let mut events = Vec::new();
    while let Some(ev) = rx.recv().await {
        events.push(ev);
    }
    task.await.unwrap().expect("the copy succeeds");
    events
}

fn aborted_for_the_source(events: &[CopyEvent]) -> bool {
    events.iter().any(|e| {
        matches!(e, CopyEvent::ResumeAborted { reason, .. } if reason.as_str() == "source-changed")
    })
}

#[tokio::test]
async fn a_finished_copy_of_a_source_edited_since_is_copied_again() {
    let dir = tempfile::tempdir().unwrap();
    let (src, dst) = (dir.path().join("notes.txt"), dir.path().join("copy.txt"));
    let old = b"the first draft".to_vec();
    std::fs::write(&dst, &old).unwrap(); // the crashed run finished this file
    std::fs::write(&src, b"the final draft").unwrap(); // same length, edited since
    let plan = ResumePlan::AlreadyComplete {
        final_hash: *blake3::hash(&old).as_bytes(),
    };
    let events = copy_with(&src, &dst, plan).await;
    assert_eq!(
        std::fs::read(&dst).unwrap(),
        b"the final draft",
        "the source as it is now"
    );
    assert!(aborted_for_the_source(&events), "says why it started over");
}

#[tokio::test]
async fn a_half_made_copy_of_a_source_whose_start_changed_is_copied_from_its_first_byte() {
    let dir = tempfile::tempdir().unwrap();
    let (src, dst) = (dir.path().join("video.bin"), dir.path().join("copy.bin"));
    let half = 512 * 1024;
    let old = vec![b'a'; 2 * half];
    std::fs::write(&dst, &old[..half]).unwrap(); // the crashed run's first half
    let mut new = vec![b'b'; half]; // the beginning rewritten since
    new.extend_from_slice(&old[half..]);
    std::fs::write(&src, &new).unwrap();
    let plan = ResumePlan::Resume {
        offset: half as u64,
        src_hash_at_offset: *blake3::hash(&old[..half]).as_bytes(),
    };
    let events = copy_with(&src, &dst, plan).await;
    assert!(
        std::fs::read(&dst).unwrap() == new,
        "never the old start joined to the new end"
    );
    assert!(aborted_for_the_source(&events), "says why it started over");
}

#[tokio::test]
async fn an_unchanged_source_still_resumes_where_it_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let (src, dst) = (dir.path().join("video.bin"), dir.path().join("copy.bin"));
    let half = 512 * 1024;
    let mut whole = vec![b'a'; half];
    whole.extend(std::iter::repeat_n(b'z', half));
    std::fs::write(&src, &whole).unwrap();
    std::fs::write(&dst, &whole[..half]).unwrap();
    let plan = ResumePlan::Resume {
        offset: half as u64,
        src_hash_at_offset: *blake3::hash(&whole[..half]).as_bytes(),
    };
    let events = copy_with(&src, &dst, plan).await;
    assert_eq!(std::fs::read(&dst).unwrap(), whole);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CopyEvent::ResumeAborted { .. })),
        "nothing aborted: the copy went on from half way"
    );
}
