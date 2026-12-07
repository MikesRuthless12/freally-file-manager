//! A move deletes only what it moved, and answers a clash as the job says
//! (the RC review of the engine, 2026-11-18). Before: a move across drives
//! copied the tree and then deleted the whole source, so a file skipped at a
//! clash (the destination kept its old one) or a file that failed lost its
//! only copy; it also used the default clash policy, whatever the job's;
//! a folder moved into one that already existed failed instead of merging;
//! and a file moved or copied onto an existing one replaced it unasked.

use std::path::Path;

use freally_core::{
    CollisionPolicy, CopyControl, CopyEvent, CopyOptions, MoveOptions, TreeOptions,
    copy_file_resolving, move_file, move_tree,
};
use tempfile::tempdir;
use tokio::sync::mpsc;

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

fn moving(collision: CollisionPolicy) -> MoveOptions {
    MoveOptions {
        tree: Some(TreeOptions {
            collision,
            ..TreeOptions::default()
        }),
        ..MoveOptions::default()
    }
}

async fn drained<T: Send + 'static>(
    run: impl FnOnce(mpsc::Sender<CopyEvent>) -> tokio::task::JoinHandle<T>,
) -> T {
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let task = run(tx);
    while rx.recv().await.is_some() {}
    task.await.unwrap()
}

async fn run_move_tree(
    src: &Path,
    dst: &Path,
    opts: MoveOptions,
) -> Result<(), freally_core::CopyError> {
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    drained(move |tx| {
        tokio::spawn(async move {
            move_tree(&src, &dst, opts, CopyControl::new(), tx)
                .await
                .map(|_| ())
        })
    })
    .await
}

async fn run_move_file(
    src: &Path,
    dst: &Path,
    opts: MoveOptions,
) -> Result<(), freally_core::CopyError> {
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    drained(move |tx| {
        tokio::spawn(async move {
            move_file(&src, &dst, opts, CopyControl::new(), tx)
                .await
                .map(|_| ())
        })
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_folder_moved_into_an_existing_one_merges_and_a_skipped_clash_keeps_its_source() {
    let d = tempdir().unwrap();
    let src = d.path().join("src");
    let dst = d.path().join("dst");
    write(&src.join("a.txt"), "new a");
    write(&src.join("sub/b.txt"), "new b");
    write(&dst.join("sub/b.txt"), "old b");

    run_move_tree(&src, &dst, moving(CollisionPolicy::Skip))
        .await
        .expect("the move merges");

    assert_eq!(read(&dst.join("a.txt")), "new a", "the free file moved in");
    assert!(!src.join("a.txt").exists(), "and left its source");
    assert_eq!(
        read(&dst.join("sub/b.txt")),
        "old b",
        "the clash was skipped"
    );
    assert_eq!(
        read(&src.join("sub/b.txt")),
        "new b",
        "so its source is kept, never deleted"
    );
}

/// The events a move sent, with its result.
async fn move_tree_seen(
    src: &Path,
    dst: &Path,
    opts: MoveOptions,
) -> (Result<(), freally_core::CopyError>, Vec<CopyEvent>) {
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let task = tokio::spawn(async move {
        move_tree(&src, &dst, opts, CopyControl::new(), tx)
            .await
            .map(|_| ())
    });
    let mut seen = Vec::new();
    while let Some(event) = rx.recv().await {
        seen.push(event);
    }
    (task.await.unwrap(), seen)
}

fn kept_folders(seen: &[CopyEvent]) -> Vec<(std::path::PathBuf, u64)> {
    seen.iter()
        .filter_map(|e| match e {
            CopyEvent::SourceFoldersKept { root, folders } => Some((root.clone(), *folders)),
            _ => None,
        })
        .collect()
}

/// A merge never deletes the source folder its items left: Apple's
/// US 8,694,550 (*Merging file directories*, in force to about 2031-03-09)
/// claims a merge that ends by deleting the emptied source folder, so a
/// move into a folder already there moves every file and leaves the source
/// folders it emptied, the root and every nested one, and says so (the
/// owner's choice, 2026-12-07: `docs/legal/decisions-2026-12-06.md`,
/// record 2).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_that_overwrites_moves_every_file_and_leaves_the_emptied_folders() {
    let d = tempdir().unwrap();
    let src = d.path().join("src");
    let dst = d.path().join("dst");
    write(&src.join("a.txt"), "new a");
    write(&src.join("sub/b.txt"), "new b");
    write(&src.join("sub/deeper/c.txt"), "new c");
    write(&dst.join("sub/b.txt"), "old b");

    let (moved, seen) = move_tree_seen(&src, &dst, moving(CollisionPolicy::Overwrite)).await;
    moved.unwrap();

    assert_eq!(read(&dst.join("sub/b.txt")), "new b");
    assert_eq!(read(&dst.join("a.txt")), "new a");
    assert_eq!(read(&dst.join("sub/deeper/c.txt")), "new c");
    for folder in ["", "sub", "sub/deeper"] {
        assert!(
            src.join(folder).is_dir(),
            "the emptied source folder {folder:?} is left where it was"
        );
    }
    let files_left = walkdir::WalkDir::new(&src)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .count();
    assert_eq!(files_left, 0, "every file moved");
    assert_eq!(
        kept_folders(&seen),
        vec![(src.clone(), 3)],
        "and the move says it left three emptied folders"
    );
}

/// A move whose destination the job makes itself merges with nothing:
/// gone file by file (here because the job keeps a provenance manifest,
/// which a rename would skip, as across drives), it still removes the
/// source folders it emptied, and says nothing of kept folders.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_into_a_new_folder_file_by_file_removes_the_emptied_folders() {
    let d = tempdir().unwrap();
    let src = d.path().join("src");
    let dst = d.path().join("dst");
    write(&src.join("a.txt"), "a");
    write(&src.join("sub/b.txt"), "b");
    let mut opts = moving(CollisionPolicy::Overwrite);
    opts.copy.provenance = Some(freally_core::ProvenancePolicy {
        sink: std::sync::Arc::new(Manifest::default()),
    });

    let (moved, seen) = move_tree_seen(&src, &dst, opts).await;
    moved.unwrap();

    assert_eq!(read(&dst.join("sub/b.txt")), "b");
    assert!(!src.exists(), "not a merge: the emptied folders went");
    assert!(kept_folders(&seen).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_moved_onto_an_existing_one_follows_the_clash_policy() {
    let d = tempdir().unwrap();
    let src = d.path().join("x.txt");
    let dst = d.path().join("out/x.txt");

    write(&src, "new");
    write(&dst, "old");
    run_move_file(&src, &dst, moving(CollisionPolicy::Skip))
        .await
        .unwrap();
    assert_eq!(read(&dst), "old", "skipped: never replaced unasked");
    assert_eq!(read(&src), "new", "and the source stays");

    run_move_file(&src, &dst, moving(CollisionPolicy::KeepBoth))
        .await
        .unwrap();
    assert_eq!(read(&dst), "old");
    assert_eq!(
        read(&d.path().join("out/x_2.txt")),
        "new",
        "kept both: the new one beside it"
    );
    assert!(!src.exists(), "moved");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_single_file_copy_follows_the_clash_policy() {
    let d = tempdir().unwrap();
    let src = d.path().join("x.txt");
    let dst = d.path().join("out/x.txt");
    write(&src, "new");
    write(&dst, "old");

    let copy = |policy: CollisionPolicy| {
        let (src, dst) = (src.clone(), dst.clone());
        drained(move |tx| {
            tokio::spawn(async move {
                copy_file_resolving(
                    &src,
                    &dst,
                    &policy,
                    CopyOptions::default(),
                    CopyControl::new(),
                    tx,
                )
                .await
            })
        })
    };
    assert!(
        copy(CollisionPolicy::Skip).await.unwrap().is_none(),
        "skipped: nothing copied"
    );
    assert_eq!(read(&dst), "old");
    assert!(copy(CollisionPolicy::KeepBoth).await.unwrap().is_some());
    assert_eq!(read(&d.path().join("out/x_2.txt")), "new");
    assert_eq!(read(&dst), "old");
    assert!(copy(CollisionPolicy::Overwrite).await.unwrap().is_some());
    assert_eq!(read(&dst), "new");
}

/// A real move across filesystems (`/dev/shm` is tmpfs; the temp folder is
/// not): every file is copied, then its own source removed, and a skipped
/// clash keeps its source. Runs in `ci:linux`.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_across_filesystems_deletes_only_what_it_copied() {
    use std::os::unix::fs::MetadataExt;
    let shm = Path::new("/dev/shm");
    if !shm.is_dir() {
        eprintln!("SKIPPED: no /dev/shm");
        return;
    }
    let from = tempfile::tempdir_in(shm).unwrap();
    let to = tempdir().unwrap();
    if from.path().metadata().unwrap().dev() == to.path().metadata().unwrap().dev() {
        eprintln!("SKIPPED: /dev/shm and the temp folder are one filesystem here");
        return;
    }
    let src = from.path().join("Moved");
    let dst = to.path().join("Moved");
    write(&src.join("a.txt"), "new a");
    write(&src.join("b.txt"), "new b");
    write(&dst.join("b.txt"), "old b");

    run_move_tree(&src, &dst, moving(CollisionPolicy::Skip))
        .await
        .unwrap();

    assert_eq!(read(&dst.join("a.txt")), "new a");
    assert!(
        !src.join("a.txt").exists(),
        "copied, then its own source removed"
    );
    assert_eq!(read(&dst.join("b.txt")), "old b");
    assert_eq!(
        read(&src.join("b.txt")),
        "new b",
        "the skipped one keeps its only copy"
    );
}

/// B-88 (Gemini, 2026-12-01): a move file by file removed every empty
/// source folder before it looked at its own result, so a move that
/// failed or was cancelled deleted folders empty from the start, which it
/// never reached and never made at the destination.
#[tokio::test]
async fn a_move_that_stops_keeps_the_sources_empty_folders() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("src");
    let dst = dir.path().join("dst");
    write(&src.join("a.txt"), "a");
    std::fs::create_dir_all(src.join("empty")).unwrap();
    // A destination folder already there: the move goes file by file.
    std::fs::create_dir_all(&dst).unwrap();

    let ctrl = CopyControl::new();
    ctrl.cancel();
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let moving = tokio::spawn({
        let (src, dst) = (src.clone(), dst.clone());
        async move { move_tree(&src, &dst, MoveOptions::default(), ctrl, tx).await }
    });
    while rx.recv().await.is_some() {}
    assert!(moving.await.unwrap().is_err(), "a cancelled move fails");
    assert!(src.join("empty").is_dir(), "the empty folder stays");
    assert_eq!(read(&src.join("a.txt")), "a");
}

#[derive(Debug, Default)]
struct Versions(std::sync::Mutex<Vec<std::path::PathBuf>>);

impl freally_core::VersioningSink for Versions {
    fn snapshot_before_overwrite(&self, dst: &Path, _job: Option<i64>) -> Result<bool, String> {
        self.0.lock().unwrap().push(dst.to_path_buf());
        Ok(true)
    }
}

struct NoEncoder;

impl freally_core::OutboardEncoder for NoEncoder {
    fn update(&mut self, _bytes: &[u8]) {}
    fn finalize(self: Box<Self>) -> ([u8; 32], Vec<u8>) {
        ([0; 32], Vec::new())
    }
}

#[derive(Debug, Default)]
struct Manifest(std::sync::Mutex<Vec<std::path::PathBuf>>);

impl freally_core::ProvenanceSink for Manifest {
    fn make_encoder(&self) -> Box<dyn freally_core::OutboardEncoder> {
        Box::new(NoEncoder)
    }
    fn record_file(&self, _src: &Path, dst: &Path, _size: u64, _root: [u8; 32], _bao: Vec<u8>) {
        self.0.lock().unwrap().push(dst.to_path_buf());
    }
}

/// B-88 (Gemini, 2026-12-01): a move on one drive is a rename, and the
/// rename skipped what a copy does: the file it replaced was never
/// versioned, and the moved file never reached the job's provenance
/// manifest.
#[tokio::test]
async fn a_renamed_file_is_versioned_and_recorded_as_a_copied_one_is() {
    let d = tempdir().unwrap();
    let src = d.path().join("new.txt");
    let dst = d.path().join("old.txt");
    write(&src, "new");
    write(&dst, "old");
    let versions = std::sync::Arc::new(Versions::default());
    let manifest = std::sync::Arc::new(Manifest::default());
    let mut opts = moving(CollisionPolicy::Overwrite);
    opts.copy.versioning = freally_core::VersioningPolicy {
        enabled: true,
        ..Default::default()
    };
    opts.copy.versioning_sink = Some(versions.clone());
    opts.copy.provenance = Some(freally_core::ProvenancePolicy {
        sink: manifest.clone(),
    });
    run_move_file(&src, &dst, opts).await.expect("the move");
    assert_eq!(read(&dst), "new");
    assert!(!src.exists());
    assert_eq!(
        *versions.0.lock().unwrap(),
        vec![dst.clone()],
        "the replaced file versioned"
    );
    assert_eq!(
        *manifest.0.lock().unwrap(),
        vec![dst],
        "the moved file recorded"
    );
}
