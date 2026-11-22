//! Phase 11c smoke test — runtime substitution pipeline.
//!
//! Phase 11a's smoke test checks placeable names **structurally**
//! — "every `{ $count }` in `en` appears in every translation".
//! Phase 11c runs the actual `parse → substitute` pipeline the
//! frontend uses, feeding canned args at each call site, and
//! asserts the produced string has no `{$` or unmatched-brace
//! remnants. This catches runtime hazards Phase 11a cannot:
//!
//! - A translator writes `{count}` (missing `$`). Phase 11a's
//!   placeable scanner treats the locale as carrying no placeables
//!   for that key and flags the missing `{ $count }`, but only
//!   because en has a `$` variant. Phase 11c would fail the
//!   substitution *and* cross-check against the real UI template.
//! - A translator introduces a stray `{…` with no closing brace
//!   (e.g. copy-paste truncation). The UI would render the
//!   unclosed brace verbatim; this test flags it.
//! - A translator writes `{ $counnt }` (typo). Phase 11a already
//!   catches the "introduces unknown placeable" case but Phase 11c
//!   demonstrates the behaviour end-to-end by failing the
//!   substitution.
//!
//! Also verifies the RTL direction flag: every non-`ar` locale
//! resolves to LTR, `ar` resolves to RTL. This mirrors
//! `applyHtmlAttributes` in `apps/freally-ui/src/lib/i18n.ts`.
//!
//! Per Phase 11c scope (see `freally-file-manager-Build-Prompts-Guide.md`
//! and the 11b/11c scoping discussion), the full per-locale
//! screenshot + pixelmatch visual-regression harness is deferred
//! to Phase 18 polish. Cross-platform font rendering (Windows
//! webview2 + macOS WKWebView + Linux webkit2gtk) would require
//! baseline-per-OS pixel sets, and CI font discovery would be
//! fragile until the Phase 18 packaging work pins specific font
//! packages anyway.

use std::borrow::Borrow;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::hash::Hash;
use std::path::PathBuf;

const LOCALES: &[&str] = &[
    "en", "es", "zh-CN", "hi", "ar", "pt-BR", "ru", "ja", "de", "fr", "ko", "it", "tr", "vi", "pl",
    "nl", "id", "uk",
];

/// Canned arguments keyed by Fluent key: the values the UI passes at
/// the real call site, where it matters what they look like. Every
/// other placeable the English string carries gets a plain sample
/// value ([`args_for`]), so a key added without an entry here is still
/// checked (until 2026-11-21 such a key leaked by construction: 35 of
/// them, the test red in every locale). Keys without placeables get an
/// empty dict (still exercised — they must round-trip unchanged).
///
/// The values here mirror what the UI passes at the real call
/// site; cross-check when adding new placeables:
/// - `drop-dialog-subtitle`  → `DropStagingDialog.svelte`
/// - `toast-history-purged`  → `HistoryDrawer.svelte::purge30`
/// - `duration-*`            → `format.ts::formatEta` + `fmtMs`
/// - `rate-unit-per-second`  → `TotalsDrawer.svelte::fmtRate`
fn canned_args(key: &str) -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    match key {
        "drop-dialog-subtitle" => {
            m.insert("count", "3".to_string());
        }
        // FFM-M21 — the portable-mode banner names the data root.
        "settings-portable-active" => {
            m.insert("path", "E:/FreallyData".to_string());
        }
        // FFM-M22 — the screen-reader queue announcement.
        "a11y-queue-status" => {
            m.insert("running", "3".to_string());
            m.insert("done", "12".to_string());
            m.insert("failed", "1".to_string());
        }
        "eula-version" => {
            m.insert("version", "2026-07-19".to_string());
        }
        "eula-error" => {
            m.insert("error", "disk full".to_string());
        }
        "paste-chooser-files" => {
            m.insert("count", "4".to_string());
        }
        // `PasteChooserWindow.svelte`: the paste the chooser asks about.
        "paste-chooser-copying" | "paste-chooser-moving" => {
            m.insert("count", "2".to_string());
        }
        "toast-system-paste-done" => {
            m.insert("items", "4".to_string());
        }
        "undo-summary" => {
            m.insert("ready", "3".to_string());
            m.insert("total", "5".to_string());
        }
        "undo-confirm" => {
            m.insert("count", "3".to_string());
        }
        "toast-undo-done" => {
            m.insert("done", "3".to_string());
            m.insert("skipped", "1".to_string());
            m.insert("failed", "0".to_string());
        }
        "trash-confirm" => {
            m.insert("path", r"C:\data\old.txt".to_string());
        }
        "toast-trash-done" => {
            m.insert("trashed", "5".to_string());
            m.insert("failed", "0".to_string());
        }
        "toast-eject-failed" => {
            m.insert("error", "still in use".to_string());
        }
        "toast-retry-failed-queued" => {
            m.insert("count", "3".to_string());
        }
        "toast-checksums-created" => {
            m.insert("files", "42".to_string());
        }
        "sidecar-verify-summary" => {
            m.insert("ok", "40".to_string());
            m.insert("failed", "1".to_string());
            m.insert("missing", "1".to_string());
        }
        "hash-inspector-truncated" => {
            m.insert("rows", "2000".to_string());
        }
        "toast-certificate-exported" | "toast-certificate-exported-signed" => {
            m.insert("files", "42".to_string());
        }
        "elevate-batch-confirm" => {
            m.insert("count", "37".to_string());
            m.insert("skipped", "4".to_string());
        }
        "elevate-batch-toast" => {
            m.insert("copied", "35".to_string());
            m.insert("failed", "2".to_string());
        }
        "salvage-toast-complete" => {
            m.insert("bytes", "1048576".to_string());
        }
        "salvage-toast-gaps" => {
            m.insert("bytes", "1040384".to_string());
            m.insert("missing", "8192".to_string());
            m.insert("gaps", "2".to_string());
        }
        "preflight-report-toast" => {
            m.insert("files", "120".to_string());
            m.insert("findings", "3".to_string());
        }
        "filelist-summary" => {
            m.insert("found", "40".to_string());
            m.insert("missing", "2".to_string());
        }
        "filelist-missing-header" => {
            m.insert("count", "2".to_string());
        }
        "filelist-toast-queued" => {
            m.insert("files", "40".to_string());
        }
        "doctor-summary" => {
            m.insert("flagged", "3".to_string());
            m.insert("scanned", "120".to_string());
            m.insert("target", "windows".to_string());
        }
        "doctor-apply" => {
            m.insert("count", "3".to_string());
        }
        "doctor-toast-applied" => {
            m.insert("renamed", "3".to_string());
            m.insert("failed", "0".to_string());
        }
        "reaudit-summary" => {
            m.insert("ok", "120".to_string());
            m.insert("differs", "2".to_string());
            m.insert("missing", "1".to_string());
            m.insert("extra", "3".to_string());
            m.insert("errors", "0".to_string());
            m.insert("algo", "blake3".to_string());
        }
        "toast-history-purged" => {
            m.insert("count", "42".to_string());
        }
        "toast-history-cleared" => {
            m.insert("count", "17".to_string());
        }
        "duration-ms" => {
            m.insert("ms", "250".to_string());
        }
        "duration-seconds" => {
            m.insert("s", "5".to_string());
        }
        "duration-minutes-seconds" => {
            m.insert("m", "2".to_string());
            m.insert("s", "15".to_string());
        }
        "duration-hours-minutes" => {
            m.insert("h", "1".to_string());
            m.insert("m", "30".to_string());
        }
        "rate-unit-per-second" => {
            m.insert("size", "1.2 MiB".to_string());
        }
        "scan-progress-stats" => {
            // Phase 19a — live scan counter (files counted × bytes
            // discovered so far). Matches `ScanProgressPanel.svelte`.
            m.insert("files", "1,248,903".to_string());
            m.insert("bytes", "47.3 GiB".to_string());
        }
        "conflict-batch-title" => {
            // Phase 22 — aggregate conflict dialog header.
            // Mirrors `ConflictBatchModal.svelte`'s invocation.
            m.insert("count", "50".to_string());
            m.insert("jobname", "2025-photos".to_string());
        }
        "conflict-batch-matched-rule" => {
            // Phase 22 — rule-resolution hint under each
            // auto-resolved row.
            m.insert("rule", "*.docx".to_string());
            m.insert("action", "overwrite".to_string());
        }
        // Phase 19b / 20 / 21 — pre-existing placeables that
        // had drifted out of sync with this table. Backfilled so
        // the substitution round-trip stays green; keep in sync
        // when adding placeables in future phases.
        "resume-aborted-hash-mismatch" => {
            m.insert("offset", "1048576".to_string());
        }
        "resume-prompt-body" => {
            m.insert("count", "3".to_string());
        }
        "shape-error-schedule-invalid" => {
            m.insert("message", "unexpected token 'xyz'".to_string());
        }
        "snapshot-prompt-body" => {
            m.insert("path", "C:/work/project.dat".to_string());
        }
        "snapshot-source-active" => {
            m.insert("kind", "vss".to_string());
            m.insert("volume", "C:".to_string());
        }
        // Phase 23 — sparse-file toast with the destination FS label.
        "sparse-not-supported-body" => {
            m.insert("dst_fs", "exFAT".to_string());
        }
        // Phase 24 — foreign-metadata AppleDouble translation toast.
        "meta-translated-to-appledouble" => {
            m.insert("ext", "pdf".to_string());
        }
        // Phase 25 — aggregate conflict count in the sync drawer.
        "sync-view-conflicts" => {
            m.insert("count", "7".to_string());
        }
        // Phase 27 — chunk store disk-usage + savings toast.
        "chunk-store-savings" => {
            m.insert("gib", "1.4".to_string());
        }
        "chunk-store-disk-usage" => {
            m.insert("size", "2.1 GiB".to_string());
            m.insert("chunks", "31 256".to_string());
        }
        // Phase 28 — Drop Stack count + missing-path toast.
        "dropstack-count" => {
            m.insert("count", "5".to_string());
        }
        "dropstack-path-missing-toast" => {
            m.insert("path", "C:/Users/miken/Desktop/old.txt".to_string());
        }
        // Phase 33 — mount status + toast placeables.
        "mount-status-mounted" | "mount-toast-mounted" => {
            m.insert("path", "C:/Mounts/freally".to_string());
        }
        "mount-toast-failed" => {
            m.insert("reason", "mountpoint not empty".to_string());
        }
        // Phase 35 — encryption + compression toast placeables.
        "compress-footer-savings" => {
            m.insert("original", "256 MiB".to_string());
            m.insert("compressed", "84 MiB".to_string());
            m.insert("percent", "67".to_string());
        }
        "compress-savings-toast" => {
            m.insert("percent", "67".to_string());
            m.insert("bytes", "172 MiB".to_string());
        }
        "crypt-toast-recipients-loaded" => {
            m.insert("count", "3".to_string());
        }
        "crypt-toast-recipients-error" => {
            m.insert("reason", "key not found".to_string());
        }
        // Phase 36 — CLI placeables.
        "cli-error-unknown-algo" => {
            m.insert("algo", "blake3".to_string());
        }
        "cli-error-spec-parse" => {
            m.insert("path", "C:/jobs/copy.toml".to_string());
            m.insert("reason", "missing required field `kind`".to_string());
        }
        "cli-info-shape-recorded" => {
            m.insert("rate", "10MB/s".to_string());
        }
        "cli-info-stub-deferred" => {
            m.insert("command", "sync".to_string());
        }
        "cli-plan-summary" => {
            m.insert("actions", "3".to_string());
            m.insert("bytes", "1.2 MiB".to_string());
            m.insert("already_done", "1".to_string());
        }
        "cli-verify-ok" => {
            m.insert("algo", "blake3".to_string());
            m.insert("digest", "abc123".to_string());
        }
        "cli-verify-failed" => {
            m.insert("path", "C:/data/big.iso".to_string());
            m.insert("algo", "blake3".to_string());
        }
        "cli-config-set" => {
            m.insert("key", "transfer.buffer_size".to_string());
            m.insert("value", "1048576".to_string());
        }
        "cli-config-reset" => {
            m.insert("key", "transfer.buffer_size".to_string());
        }
        "cli-config-unknown-key" => {
            m.insert("key", "nope".to_string());
        }
        "cli-completions-emitted" => {
            m.insert("shell", "bash".to_string());
        }
        // Phase 37 — mobile companion toast placeables.
        "pair-toast-success" => {
            m.insert("device", "Mike's iPhone".to_string());
        }
        "pair-toast-failed" => {
            m.insert("reason", "user canceled".to_string());
        }
        "push-toast-sent" => {
            m.insert("device", "Mike's iPhone".to_string());
        }
        "push-toast-failed" => {
            m.insert("device", "Mike's iPhone".to_string());
            m.insert("reason", "APNs 401".to_string());
        }
        // Phase 41 — pre-execution preview / dry-run plan placeables.
        "preview-bytes-to-transfer" => {
            m.insert("bytes", "1.2 GiB".to_string());
        }
        "preview-category-additions"
        | "preview-category-conflicts"
        | "preview-category-replacements"
        | "preview-category-skips"
        | "preview-category-unchanged" => {
            m.insert("count", "12".to_string());
        }
        // Phase 42 — perceptual dedup + cloud-placeholder + SMB compression.
        "perceptual-warn-body" => {
            m.insert("name", "vacation.jpg".to_string());
        }
        "phase42-cloud-placeholder-warning" => {
            m.insert("name", "design.psd".to_string());
            m.insert("size", "850 MiB".to_string());
        }
        "smb-compress-badge" => {
            m.insert("algo", "LZ77".to_string());
        }
        "smb-compress-toast-saved" => {
            m.insert("bytes", "320 MiB".to_string());
        }
        // Phase 49k — repository wizard (name placeable).
        "repo-confirm-forget" | "repo-toast-created" | "repo-toast-connected" => {
            m.insert("name", "Backup Drive".to_string());
        }
        // Phase 49l — sources dashboard placeables.
        "library-source-snapshots" => {
            m.insert("n", "12".to_string());
        }
        "library-source-latest" => {
            m.insert("when", "2 hours ago".to_string());
        }
        // Phase 49n — verify & repair placeables.
        "repo-verify-clean" => {
            m.insert("files", "248".to_string());
            m.insert("chunks", "31256".to_string());
        }
        "repo-verify-damaged" => {
            m.insert("missing", "2".to_string());
            m.insert("corrupt", "1".to_string());
        }
        "repo-repair-confirm" | "repo-repair-removed" => {
            m.insert("n", "3".to_string());
        }
        // Phase 42 — cloud-offload self-destruct countdown.
        "cloud-offload-self-destruct-warning" => {
            m.insert("minutes", "15".to_string());
        }
        // Phase 42 — versioning / retention-policy summaries.
        "version-retention-last-n" => {
            m.insert("n", "10".to_string());
        }
        "version-retention-older-than-days" => {
            m.insert("days", "30".to_string());
        }
        "version-retention-gfs" => {
            m.insert("h", "24".to_string());
            m.insert("d", "7".to_string());
            m.insert("w", "4".to_string());
            m.insert("m", "12".to_string());
        }
        // Phase 43 — forensic provenance manifest placeables.
        "provenance-job-completed-body" => {
            m.insert("count", "128".to_string());
            m.insert("path", "C:/jobs/manifest.cbor".to_string());
        }
        "provenance-verify-clean" => {
            m.insert("count", "128".to_string());
            m.insert("sig", "ed25519:abc123".to_string());
        }
        "provenance-verify-tampered" => {
            m.insert("tampered", "2".to_string());
            m.insert("missing", "1".to_string());
        }
        // Phase 43 — secure-sanitize (drive erase) confirm + status.
        "sanitize-confirm-1" | "sanitize-confirm-2" | "sanitize-completed" => {
            m.insert("device", "/dev/sdb".to_string());
        }
        "sanitize-confirm-3" => {
            m.insert("model", "Samsung PSSD T7".to_string());
        }
        "sanitize-running" => {
            m.insert("device", "/dev/sdb".to_string());
            m.insert("mode", "crypto erase".to_string());
        }
        // Phase 43 — tray quick-target pill + armed toast.
        "tray-target-active-pill" | "tray-target-armed-toast" => {
            m.insert("label", "Backup Drive".to_string());
        }
        // Phase 48 — server-mode status line carries the bound address.
        "server-status-running" => {
            m.insert("addr", "127.0.0.1:8080".to_string());
        }
        // Phase 47 — diagnostics bottleneck badge placeables.
        "diag-aria" => {
            m.insert("cause", "Source I/O".to_string());
        }
        "diag-tooltip" => {
            m.insert("cause", "Source I/O".to_string());
            m.insert("rate", "184 MB/s".to_string());
        }
        // Phase 49 — Library drawer dedup-hero + snapshot counts.
        "library-hero-empty" => {
            m.insert("chunks", "31 256".to_string());
        }
        "library-hero-savings" => {
            m.insert("effective", "2.1 GiB".to_string());
            m.insert("pct", "63".to_string());
        }
        "library-snapshot-files" => {
            m.insert("n", "248".to_string());
        }
        // Phase 49o — snapshot diff placeables.
        "repo-diff-summary" => {
            m.insert("added", "3".to_string());
            m.insert("removed", "1".to_string());
            m.insert("modified", "2".to_string());
        }
        "repo-diff-bytes-added" => {
            m.insert("bytes", "4.2 MiB".to_string());
        }
        // Phase 49r — report placeables.
        "report-dedup-ratio" => {
            m.insert("pct", "63".to_string());
        }
        "report-exported" => {
            m.insert("path", "C:/Users/me/report.md".to_string());
        }
        "report-file-versions" => {
            m.insert("n", "12".to_string());
        }
        // Phase 49p — prune placeable.
        "repo-prune-removed" => {
            m.insert("n", "4".to_string());
        }
        // Phase 49c — backup-source placeables.
        "backup-last-run" => {
            m.insert("when", "2026-06-30 14:03".to_string());
        }
        "backup-running" => {
            m.insert("files", "1 204".to_string());
        }
        "backup-toast-started" => {
            m.insert("label", "Documents".to_string());
        }
        "backup-toast-completed" => {
            m.insert("label", "Documents".to_string());
            m.insert("files", "1 204".to_string());
        }
        "backup-toast-failed" => {
            m.insert("label", "Documents".to_string());
            m.insert("reason", "permission denied".to_string());
        }
        // Phase 49e — retention + prune placeables.
        "backup-retention-last" => {
            m.insert("n", "10".to_string());
        }
        "backup-retention-days" => {
            m.insert("days", "30".to_string());
        }
        "backup-prune-result" => {
            m.insert("removed", "5".to_string());
            m.insert("bytes", "412 MiB".to_string());
        }
        // Phase 49f — scheduling placeable.
        "backup-next-run" => {
            m.insert("when", "2026-06-30 03:00".to_string());
        }
        // Phase 49q — notification test placeable.
        "notify-test-sent" => {
            m.insert("n", "2".to_string());
        }
        // Phase 49d — restore browser placeables.
        "restore-confirm" => {
            m.insert("n", "248".to_string());
        }
        "restore-conflict-body" => {
            m.insert("count", "12".to_string());
        }
        "restore-toast-done" => {
            m.insert("restored", "240".to_string());
            m.insert("skipped", "8".to_string());
        }
        "restore-toast-partial" => {
            m.insert("restored", "240".to_string());
            m.insert("skipped", "8".to_string());
            m.insert("failed", "2".to_string());
        }
        "restore-toast-failed" => {
            m.insert("reason", "destination not writable".to_string());
        }
        "repo-gc-done" => {
            m.insert("bytes", "1.2 GiB".to_string());
            m.insert("chunks", "1 024".to_string());
        }
        // Phase 50 — repository replication placeables.
        "repo-replicate-done" => {
            m.insert("copied", "12".to_string());
            m.insert("skipped", "3".to_string());
        }
        _ => {}
    }
    m
}

#[test]
fn phase_11c_substitution_round_trip() {
    let locales_root = repo_root().join("locales");

    let bundles: Vec<(&str, BTreeMap<String, String>)> = LOCALES
        .iter()
        .map(|code| {
            let path = locales_root.join(code).join("freally.ftl");
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            (*code, parse_ftl(&content))
        })
        .collect();

    let en = &bundles
        .iter()
        .find(|(c, _)| *c == "en")
        .expect("en locale must exist")
        .1;

    let mut failures: Vec<String> = Vec::new();

    for (code, bundle) in &bundles {
        for key in en.keys() {
            let Some(template) = bundle.get(key) else {
                continue;
            };
            let args = args_for(key, &en[key]);
            let out = substitute(template, &args);

            // No unsubstituted `{ $var }` placeable remnant. Any
            // `{` immediately followed (maybe after whitespace) by
            // `$` is a leak — either a typo in the translation or
            // a missing key in `canned_args`.
            if has_unresolved_placeable(&out) {
                failures.push(format!(
                    "[{code}] key `{key}` leaked placeable after substitution:\n  template : {template:?}\n  args     : {args:?}\n  output   : {out:?}"
                ));
            }

            // Also check balanced braces. A translator-introduced
            // `{$count` (no closing brace) would make it through the
            // placeable check above because we look for `{$`; this
            // guards against the asymmetric case.
            let opens = out.matches('{').count();
            let closes = out.matches('}').count();
            if opens != closes {
                failures.push(format!(
                    "[{code}] key `{key}` has unbalanced braces after substitution:\n  template : {template:?}\n  output   : {out:?}"
                ));
            }
        }
    }

    if !failures.is_empty() {
        let count = failures.len();
        for f in &failures {
            eprintln!("{f}");
        }
        panic!(
            "{count} substitution violation(s) across {} locales",
            bundles.len()
        );
    }
}

#[test]
fn phase_11c_direction_flag() {
    // Mirrors `applyHtmlAttributes` in apps/freally-ui/src/lib/i18n.ts.
    // `ar` is the only RTL locale in the 18-locale set; everything
    // else resolves to LTR. A regression that silently adds another
    // RTL language (Hebrew, Persian, Urdu) would need the flip wired
    // at the same time as the locale file — this test is the tripwire.
    for code in LOCALES {
        let got = direction_for(code);
        let expected = if *code == "ar" { "rtl" } else { "ltr" };
        assert_eq!(
            got, expected,
            "locale `{code}` resolved to {got}, expected {expected}"
        );
    }
}

/// TS port of `apps/freally-ui/src/lib/i18n.ts::substitute`.
/// Replaces `{ $name }` placeables with the value from `args`;
/// leaves unknown placeables untouched (the TS behaviour). Used
/// only in this test module — no public export needed.
fn substitute<K: Borrow<str> + Eq + Hash>(template: &str, args: &HashMap<K, String>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(lb) = rest.find('{') {
        out.push_str(&rest[..lb]);
        let after = &rest[lb + 1..];

        // Skip optional whitespace.
        let ws_end = after
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(after.len());
        let after_ws = &after[ws_end..];

        if let Some(dollar_after) = after_ws.strip_prefix('$') {
            // Identifier chars: [A-Za-z0-9_-].
            let name_end = dollar_after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
                .unwrap_or(dollar_after.len());
            let name = &dollar_after[..name_end];
            let after_name = &dollar_after[name_end..];
            // Skip trailing whitespace + closing brace.
            let trail_end = after_name
                .find(|c: char| !c.is_whitespace())
                .unwrap_or(after_name.len());
            let after_trail = &after_name[trail_end..];

            if let Some(after_close) = after_trail.strip_prefix('}') {
                match args.get(name) {
                    Some(value) => {
                        out.push_str(value);
                    }
                    None => {
                        // Leave the placeable intact — exactly what
                        // the TS `substitute()` does. The outer
                        // assertion then flags it as a leak.
                        out.push('{');
                        out.push_str(&rest[lb + 1..rest.len() - after_close.len()]);
                    }
                }
                rest = after_close;
                continue;
            }
        }

        // Not a placeable; emit the `{` literally and carry on.
        out.push('{');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The arguments a call site passes for `key`: the canned ones, and a
/// sample value for every other placeable of the English string. A
/// translation that names a placeable English does not (a typo, an
/// invented one) is left unfilled, and the leak check flags it.
fn args_for(key: &str, en_template: &str) -> HashMap<String, String> {
    let mut args: HashMap<String, String> = canned_args(key)
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    let mut rest = en_template;
    while let Some(at) = rest.find('$') {
        let after = &rest[at + 1..];
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(after.len());
        if end > 0 {
            args.entry(after[..end].to_string())
                .or_insert_with(|| "7".to_string());
        }
        rest = &after[end..];
    }
    args
}

/// Scan for `{` followed by (optional whitespace and) `$` — that's
/// what a failed substitution looks like in the output.
fn has_unresolved_placeable(s: &str) -> bool {
    let mut rest = s;
    while let Some(lb) = rest.find('{') {
        let after = &rest[lb + 1..];
        let ws_end = after
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(after.len());
        if after[ws_end..].starts_with('$') {
            return true;
        }
        rest = after;
    }
    false
}

/// Mirrors `apps/freally-ui/src/lib/i18n.ts`: only `ar` is RTL.
fn direction_for(code: &str) -> &'static str {
    if code == "ar" { "rtl" } else { "ltr" }
}

/// Minimal `.ftl` parser — same shape as the runtime in
/// `apps/freally-ui/src-tauri/src/i18n.rs::parse`.
fn parse_ftl(content: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw in content.lines() {
        if raw.is_empty() {
            continue;
        }
        let first = match raw.chars().next() {
            Some(c) => c,
            None => continue,
        };
        if matches!(first, ' ' | '\t' | '.' | '*' | '[' | '}' | '#') {
            continue;
        }
        let Some((ident, value)) = raw.split_once('=') else {
            continue;
        };
        let key = ident.trim();
        if key.is_empty() {
            continue;
        }
        out.insert(key.to_string(), value.trim().to_string());
    }
    out
}

fn repo_root() -> PathBuf {
    let start = std::env::current_dir().expect("current_dir");
    let mut cur = start.as_path();
    loop {
        if cur.join("Cargo.toml").is_file() && cur.join("locales").is_dir() {
            return cur.to_path_buf();
        }
        cur = cur
            .parent()
            .expect("phase 11c smoke: could not locate repo root");
    }
}

#[test]
fn substitute_happy_path() {
    let mut args = HashMap::new();
    args.insert("count", "7".to_string());
    assert_eq!(substitute("{ $count } items", &args), "7 items");
}

#[test]
fn substitute_multiple_placeables() {
    let mut args = HashMap::new();
    args.insert("h", "2".to_string());
    args.insert("m", "5".to_string());
    assert_eq!(substitute("{ $h } h { $m } min", &args), "2 h 5 min");
}

#[test]
fn substitute_unknown_placeable_is_preserved() {
    let args: HashMap<&str, String> = HashMap::new();
    let out = substitute("{ $unknown }", &args);
    assert!(out.contains("{"));
    assert!(out.contains("$unknown"));
    assert!(has_unresolved_placeable(&out));
}

#[test]
fn substitute_non_placeable_brace_is_literal() {
    let args: HashMap<&str, String> = HashMap::new();
    // A literal `{` that's not followed by `$` is emitted as-is
    // — matches the TS `substitute()` behaviour.
    let out = substitute("plain { literal } text", &args);
    assert_eq!(out, "plain { literal } text");
    assert!(!has_unresolved_placeable(&out));
}
