// TypeScript mirrors of the Rust IPC DTOs in `src-tauri/src/ipc.rs`.
//
// We don't auto-generate these from Rust (no ts-rs dep yet — Phase 7
// can revisit). Keep them in sync by hand: any change to `ipc.rs`
// must land here in the same commit.

export type JobKind = "copy" | "move" | "delete" | "secure-delete" | "verify";
export type JobState =
  | "pending"
  | "running"
  | "paused"
  | "cancelled"
  | "succeeded"
  | "failed";

export type GlobalState = "idle" | "copying" | "paused" | "verifying" | "error";

export interface JobDto {
  id: number;
  /** A job of several items: them. `src` is then only the folder they came from. */
  items?: string[];
  /// Phase 45.3 — id of the queue this job belongs to. The legacy
  /// single-queue surface emits 0 (the default queue); registry-
  /// routed jobs carry the id `start_copy` / `start_move` routed them to.
  queueId: number;
  kind: JobKind;
  state: JobState;
  src: string;
  dst: string | null;
  name: string;
  subpath: string | null;
  bytesDone: number;
  bytesTotal: number;
  filesDone: number;
  filesTotal: number;
  /// Bytes verified so far when the job verifies its copies, else null:
  /// its progress is then the copy and the verify, two halves of one bar.
  bytesVerified?: number | null;
  rateBps: number;
  etaSeconds: number | null;
  startedAtMs: number | null;
  finishedAtMs: number | null;
  lastError: string | null;
}

export interface JobProgressDto {
  id: number;
  bytesDone: number;
  bytesTotal: number;
  filesDone: number;
  filesTotal: number;
  /// See `JobDto.bytesVerified`; `etaSeconds` then counts both passes.
  bytesVerified?: number | null;
  rateBps: number;
  etaSeconds: number | null;
}

export interface JobIdDto {
  id: number;
}

export interface JobFailedDto {
  id: number;
  message: string;
}

export interface GlobalsDto {
  state: GlobalState;
  activeJobs: number;
  queuedJobs: number;
  pausedJobs: number;
  failedJobs: number;
  succeededJobs: number;
  bytesDone: number;
  bytesTotal: number;
  rateBps: number;
  etaSeconds: number | null;
  errors: number;
}

export interface DropReceivedDto {
  paths: string[];
}

export interface FileIconDto {
  kind:
    | "folder"
    | "symlink"
    | "file"
    | "image"
    | "audio"
    | "video"
    | "archive"
    | "text"
    | "code"
    | "pdf"
    | "binary";
  extension: string | null;
}

export type CollisionPolicyWire =
  | "skip"
  | "overwrite"
  | "overwrite-if-newer"
  | "keep-both"
  | "prompt"
  | "skip-identical-else-overwrite"
  | "skip-identical-else-prompt";

export type ErrorPolicyDto =
  | { kind: "ask" }
  | { kind: "skip" }
  | { kind: "abort" }
  | { kind: "retryN"; maxAttempts: number; backoffMs: number };

export interface CopyOptionsDto {
  verify?: string;
  preserveTimes?: boolean;
  preservePermissions?: boolean;
  fsyncOnClose?: boolean;
  followSymlinks?: boolean;
  // Phase 8
  onError?: ErrorPolicyDto;
  collision?: CollisionPolicyWire;
  // The Options tab's other choices, for this job only (Gemini's review,
  // B-68). Absent: Settings decide.
  preserveSparseness?: boolean;
  preserveMotw?: boolean;
  preserveResourceForks?: boolean;
  preserveAcls?: boolean;
  preserveSecurityMetadata?: boolean;
  preservePosixAcls?: boolean;
  preserveSelinuxContexts?: boolean;
  bufferSizeBytes?: number;
  /** `"auto"` or `"manual-N"`; sent only when changed from Settings, so a drive's own count still applies. */
  concurrency?: string;
  onLocked?: string;
  /** Crash-resume: the interrupted job's start (ms); its own half-made
   *  files are recopied whatever the collision rule. */
  resumeSinceMs?: number | null;
}

export const EVENTS = {
  jobAdded: "job-added",
  jobStarted: "job-started",
  jobProgress: "job-progress",
  jobPaused: "job-paused",
  jobResumed: "job-resumed",
  jobCancelled: "job-cancelled",
  jobCompleted: "job-completed",
  jobFailed: "job-failed",
  // Roadmap 17.5t — a job's forensic manifest, written.
  provenanceManifest: "provenance-manifest",
  // A move into a folder already there left the source folders it emptied
  // (the owner's choice, 2026-12-07: Apple's US 8,694,550).
  sourceFoldersKept: "source-folders-kept",
  jobRemoved: "job-removed",
  globalsTick: "globals-tick",
  dropReceived: "drop-received",
  shellEnqueue: "shell-enqueue",
  // FFM-M09 — Explorer's "Hash with Freally File Manager" verb (or
  // `freally --hash`) handed us paths to inspect.
  hashInspect: "hash-inspect",
  // Phase 8
  errorRaised: "error-raised",
  errorResolved: "error-resolved",
  collisionRaised: "collision-raised",
  collisionResolved: "collision-resolved",
  // Phase 22 — aggregate conflict dialog: auto-resolved by rule.
  collisionAutoResolved: "collision-auto-resolved",
  // Phase 13d
  fileActivity: "file-activity",
  // The same rows, gathered: the runner sends the files of the last
  // moment in one message instead of two per copied file.
  fileActivityBatch: "file-activity-batch",
  // Post-Phase-12 paste hotkey + clipboard watcher
  clipboardFilesDetected: "clipboard-files-detected",
  // Phase 45 — named-queue registry events.
  queueAdded: "queue-added",
  queueRemoved: "queue-removed",
  queueMerged: "queue-merged",
  queueJobRouted: "queue-job-routed",
  // Phase 45.6 — emitted when the user picks a pinned destination
  // from the OS tray menu. The frontend uses it as the active drop
  // target for the next file drop.
  trayTargetClicked: "tray-target-clicked",
} as const;

/// Phase 45.3 — wire shape of `queue_list()`.
export interface QueueSnapshotDto {
  /// Stable u64 id (`QueueId::as_u64()`). 0 is reserved for the
  /// legacy default queue; registry queues start at 1.
  id: number;
  /// Tab label — drive-derived (`"D: queue"`) or `"queue N"` when
  /// no probe label is available.
  name: string;
  /// Pending + Running jobs in this queue.
  badgeCount: number;
  /// `true` when at least one job in the queue is `Running`.
  /// Phase 45.5 uses this to render the F2-mode pulse.
  running: boolean;
}

/// Phase 45.3 — `queue-added` event payload.
export interface QueueAddedEvent {
  id: number;
  name: string;
}

/// Phase 45.3 — `queue-removed` event payload.
export interface QueueIdEvent {
  id: number;
}

/// Phase 45.3 — `queue-merged` event payload.
export interface QueueMergedEvent {
  src: number;
  dst: number;
}

/// Phase 45.3 — `queue-job-routed` event payload.
export interface QueueJobRoutedEvent {
  queueId: number;
  jobId: number;
}

/// Phase 45.6 — wire shape of one tray-pinned destination. Mirrors
/// `Settings::queue::pinned_destinations`; same shape on the wire
/// regardless of whether `path` is local or a Phase 32 backend URI.
export interface PinnedDestinationDto {
  label: string;
  path: string;
}

export type FileActivityPhase =
  | "start"
  | "progress"
  | "done"
  | "error"
  // FFM-M23 — the file copied, but its source was rewritten while it
  // was being read, so the bytes that landed are not a faithful copy.
  // Distinct from "error": the copy did not fail.
  | "source-changed"
  | "dir";

export interface FileActivityDto {
  jobId: number;
  seq: number;
  phase: FileActivityPhase;
  src: string;
  dst: string;
  bytesDone: number;
  bytesTotal: number;
  isDir: boolean;
  message: string | null;
}

// Phase 8 DTOs
export type ErrorKind =
  | "not-found"
  | "permission-denied"
  | "disk-full"
  | "interrupted"
  | "verify-failed"
  | "path-too-long"
  | "io-other";

export type ErrorAction = "retry" | "skip" | "abort";

export type CollisionAction = "skip" | "overwrite" | "rename" | "abort";

export interface ErrorPromptDto {
  id: number;
  jobId: number;
  src: string;
  dst: string;
  kind: ErrorKind;
  localizedKey: string;
  message: string;
  rawOsError: number | null;
  createdAtMs: number;
}

export interface CollisionPromptDto {
  id: number;
  jobId: number;
  src: string;
  dst: string;
  srcSize: number | null;
  srcModifiedMs: number | null;
  dstSize: number | null;
  dstModifiedMs: number | null;
}

export interface ErrorResolvedDto {
  id: number;
  jobId: number;
  action: ErrorAction;
}

export interface CollisionResolvedDto {
  id: number;
  jobId: number;
  resolution: CollisionAction;
}

// ---- Phase 22 — aggregate conflict dialog v2 ----

/// Wire-level rule resolutions — a superset of `CollisionAction`.
/// The runner translates `overwrite-if-newer` / `overwrite-if-larger`
/// / `keep-both` into one of the engine's four variants by peeking
/// source + destination metadata before calling the engine's
/// oneshot.
export type ConflictRuleResolution =
  | "skip"
  | "overwrite"
  | "overwrite-if-newer"
  | "overwrite-if-larger"
  | "keep-both";

export interface ConflictRuleDto {
  pattern: string;
  resolution: ConflictRuleResolution;
}

export interface ConflictProfileDto {
  rules: ConflictRuleDto[];
  fallback: ConflictRuleResolution | null;
}

/// `collision-auto-resolved` payload — the runner silently
/// resolved a collision against the job's rule set and the UI
/// should render a "✓ via rule '*.docx → newer'" row in the
/// aggregate dialog without having surfaced a prompt.
export interface CollisionAutoResolvedDto {
  jobId: number;
  src: string;
  dst: string;
  /// `"skip"` / `"overwrite"` / `"rename"` — what the engine did.
  resolution: CollisionAction;
  /// `"skip"` / `"overwrite"` / `"overwrite-if-newer"` /
  /// `"overwrite-if-larger"` / `"keep-both"` — the user's intent.
  ruleResolution: ConflictRuleResolution;
  matchedRulePattern: string;
}

/// `thumbnail_for` return shape — image data URL OR a file-kind
/// icon descriptor. Frontend renders `<img>` for `kind="image"`
/// and hands to the existing FileKindIcon component otherwise.
export interface ThumbnailDto {
  kind: "image" | "icon";
  dataUrl: string | null;
  iconKind: string | null;
  extension: string | null;
}

export interface LoggedErrorDto {
  id: number;
  jobId: number;
  timestampMs: number;
  src: string;
  dst: string;
  kind: ErrorKind;
  localizedKey: string;
  message: string;
  rawOsError: number | null;
  resolution: "retry" | "skip" | "abort" | "auto-skip" | null;
}

export type ToastKind = "info" | "success" | "error";

export interface ToastMessage {
  id: number;
  kind: ToastKind;
  message: string;
  timeoutMs: number;
}

export interface ContextMenuItem {
  id: string;
  label: string;
  icon?:
    | "pause"
    | "play"
    | "x"
    | "trash"
    | "refresh"
    | "external-link"
    | "info"
    | "upload"
    | "file-text";
  tone?: "default" | "danger";
  disabled?: boolean;
  onClick: () => void;
}

// Phase 9 — History DTOs (mirror the Rust `HistoryJobDto`,
// `HistoryItemDto`, `HistoryFilterDto` in `src-tauri/src/ipc.rs`).

export interface HistoryJobDto {
  rowId: number;
  kind: string;
  status: "running" | "succeeded" | "failed" | "cancelled" | string;
  startedAtMs: number;
  finishedAtMs: number | null;
  srcRoot: string;
  dstRoot: string;
  totalBytes: number;
  filesOk: number;
  filesFailed: number;
  verifyAlgo: string | null;
  optionsJson: string | null;
}

export interface HistoryItemDto {
  jobRowId: number;
  src: string;
  dst: string;
  size: number;
  status: "ok" | "failed" | "skipped" | "cancelled" | "source-changed" | string;
  hashHex: string | null;
  errorCode: string | null;
  errorMsg: string | null;
  timestampMs: number;
}

export interface HistoryFilterDto {
  startedSinceMs?: number;
  startedUntilMs?: number;
  kind?: string;
  status?: string;
  text?: string;
  limit?: number;
}

// Phase 10 — lifetime aggregates (mirror the Rust `TotalsDto`,
// `KindBreakdownDto`, `DayTotalDto`).

export interface KindBreakdownDto {
  kind: string;
  bytes: number;
  files: number;
  jobs: number;
}

export interface TotalsDto {
  bytes: number;
  files: number;
  jobs: number;
  errors: number;
  durationMs: number;
  byKind: KindBreakdownDto[];
}

export interface DayTotalDto {
  dateMs: number;
  bytes: number;
  files: number;
  jobs: number;
}

// Phase 12 — Settings DTOs. Mirror the Rust `SettingsDto` at
// apps/freally-ui/src-tauri/src/ipc.rs. Enum-shaped fields are
// kebab-case lowercase strings on the wire; the UI formats them.

export type ErrorDisplayModeWire = "modal" | "drawer";

export interface GeneralSettingsDto {
  language: string;
  theme: "auto" | "light" | "dark";
  startWithOs: boolean;
  singleInstance: boolean;
  minimizeToTray: boolean;
  errorDisplayMode: ErrorDisplayModeWire;
  pasteShortcutEnabled: boolean;
  /** Tauri global-shortcut combo (e.g. "CmdOrCtrl+Shift+V"). */
  pasteShortcut: string;
  clipboardWatcherEnabled: boolean;
  /** Phase 20 — silent re-enqueue of unfinished jobs at startup. */
  autoResumeInterrupted: boolean;
  mobileOnboardingDismissed?: boolean;
  /** Roadmap 17.5e — the interface sounds' switch and volume (0–100). */
  interfaceSounds?: boolean;
  interfaceSoundsVolume?: number;
  /** Jobs at once (0: no limit); the others wait, queued, in order. */
  jobsAtOnce?: number;
}

/** Settings ▸ Accessibility (2026-12-05): the UI kit's ids (`ui-kit/a11y.js`),
 *  a group of its own (`AccessibilityDto` in ipc.rs). */
export interface AccessibilitySettingsDto {
  colorVision: "none" | "red-green" | "blue-yellow" | "mono";
  contrast: "system" | "normal" | "high";
  reduceMotion: "system" | "on" | "off";
  /** The whole interface's size, 100 to 200 (%). */
  textSize: number;
}

/** Phase-post-12 — fired when the clipboard watcher sees new files land
 *  on the OS clipboard. The UI surfaces a toast hint; the user can then
 *  press the configured paste shortcut to open the staging dialog. */
export interface ClipboardFilesDetectedDto {
  paths: string[];
  count: number;
  shortcut: string;
}

export type VerifyChoiceWire =
  | "off"
  | "crc32"
  | "md5"
  | "sha1"
  | "sha256"
  | "sha512"
  | "xxhash3-64"
  | "xxhash3-128"
  | "blake3";

export type ReflinkWire = "prefer" | "avoid" | "disabled";

/**
 * Phase 19b — wire value for the "When a file is locked" setting.
 * Mirrors `freally_core::LockedFilePolicy`.
 */
export type LockedFilePolicyWire = "ask" | "retry" | "skip" | "snapshot";

/**
 * Phase 20 — one row of the resume modal. Mirrors
 * `crate::ipc::PendingResumeDto`.
 */
export interface PendingResumeDto {
  rowId: number;
  /** "copy" | "move" | "delete" | "secure-delete" | "verify" */
  kind: string;
  srcRoot: string;
  /** The job's own destination (the source's name joined on): shown, never copied into. */
  dstRoot: string | null;
  /** The folder to copy into to resume, so the files land where the first run put them. */
  destination: string | null;
  /** A job of several items: them, to resume, never `srcRoot` (the folder they came from). */
  items?: string[];
  /** "running" | "paused" — terminal statuses are filtered out */
  status: string;
  startedAtMs: number;
  bytesDone: number;
  bytesTotal: number;
  filesDone: number;
  filesTotal: number;
  lastCheckpointAtMs: number;
}

export interface TransferSettingsDto {
  bufferSizeBytes: number;
  verify: VerifyChoiceWire;
  /// "auto" or "manual-N" for 1..=16
  concurrency: string;
  reflink: ReflinkWire;
  fsyncOnClose: boolean;
  preserveTimestamps: boolean;
  preservePermissions: boolean;
  preserveAcls: boolean;
  /// Phase 19b — filesystem-snapshot fallback for locked sources.
  onLocked: LockedFilePolicyWire;
  /// Phase 23 — preserve source sparseness on the destination.
  preserveSparseness: boolean;
  /// Phase 13c — force the parallel multi-chunk copy path (RAID/arrays).
  forceParallelChunks: boolean;
  /// Phase 24 — master toggle for security-metadata preservation.
  preserveSecurityMetadata: boolean;
  /// Phase 24 — preserve Mark-of-the-Web (Zone.Identifier ADS).
  preserveMotw: boolean;
  /// Phase 24 — preserve POSIX ACLs and the broader xattr surface.
  preservePosixAcls: boolean;
  /// Phase 24 — preserve `security.selinux` MAC labels.
  preserveSelinuxContexts: boolean;
  /// Phase 24 — preserve macOS resource forks + Finder info.
  preserveResourceForks: boolean;
  /** Phase 38 — destination dedup ladder mode. */
  dedupMode?: string;
  dedupHardlinkPolicy?: string;
  dedupPrescan?: boolean;
  /// Phase 24 — fall back to AppleDouble sidecar on incompatible
  /// destination filesystems.
  appledoubleFallback: boolean;
  /** FFM-M23 — what to do when a source changes mid-read. */
  sourceStability?: SourceStabilityWire;
}

/** FFM-M23 — source-stability policy, on the wire. */
export type SourceStabilityWire = "off" | "warn" | "recopy" | "fail";

/** FFM-M17 — one scheduled run, plus the derived fields the UI shows. */
export interface ScheduleDto {
  id: string;
  label: string;
  verb: "copy" | "move";
  filesFrom: string;
  destination: string;
  relativeTo: string;
  trigger: "hourly" | "daily" | "weekly";
  weekday: number;
  hour: number;
  minute: number;
  runWhenAvailable: boolean;
  /** Whether the OS scheduler currently holds the artifact. */
  installed?: boolean;
  /** Next firing, Unix seconds. */
  nextRunUnixSecs?: number | null;
  /** Whether this host honours the requested missed-run policy. */
  missedRunHonored?: boolean;
}

/** FFM-M18 — one queue-affinity group. */
export interface AffinityGroupDto {
  name: string;
  prefixes: string[];
  /** `0` inherits the global worker count; `1` is HDD mode. */
  workers: number;
}

/** FFM-M20 — one bookmark. */
export interface FavoriteDto {
  /** Blank on create — the backend mints one. */
  id: string;
  label: string;
  kind: "source" | "destination" | "pair";
  path: string;
  destination: string;
  hotkey: string;
}

/** FFM-M20 — one remembered source→destination pair. */
export interface RecentPairDto {
  source: string;
  destination: string;
  usedAtMs: number;
}

/** FFM-M21 — where this install writes, and what it may therefore do. */
export interface PortableStatusDto {
  portable: boolean;
  dataRoot: string;
  osIntegrationAllowed: boolean;
  osKeychainAllowed: boolean;
}

/** FFM-M24 — live OS state of the launch-at-login entry. */
export interface AutostartStatusDto {
  enabled: boolean;
  supported: boolean;
  /** Localisation key explaining an unsupported toggle. */
  reasonKey: string;
}

export interface ShellSettingsDto {
  contextMenuEnabled: boolean;
  interceptDefaultCopy: boolean;
  notifyOnCompletion: boolean;
  /** Who copies a paste from Explorer: ask, Freally, or the system's own. */
  pasteEngine: "ask" | "freally" | "windows";
  /** The first start's copy-handler question was answered (asked once). */
  copyHandlerAsked: boolean;
  /** Freally the default copy handler only while Scroll Lock is off. */
  copyHandlerScrollLock: boolean;
}

/** A drive or mounted volume, for the Target tab. */
export interface DriveDto {
  root: string;
  label: string;
  freeBytes: number;
  totalBytes: number;
}

/** Freally in Windows 11's first right-click menu (the sparse package). */
export interface ShellPackageStatusDto {
  supported: boolean;
  installed: boolean;
  trusted: boolean;
}

/** Windows' own long paths: one setting for the whole computer. */
export interface LongPathsStatusDto {
  supported: boolean;
  enabled: boolean;
}

/// Phase 30 — path translation. `longPathStrategy` is also every copy's
/// choice for a destination too long for Windows (Settings ▸ Transfer,
/// 2026-11-21): kept long, its file name shortened, or skipped.
export interface PathTranslationDto {
  enabled: boolean;
  targetOs: string;
  unicodeNormalization: string;
  lineEndings: string;
  reservedNameStrategy: string;
  longPathStrategy: "win32-long-path" | "truncate" | "reject";
  lineEndingAllowlist: string[];
}

/** Another app's takeover of Explorer's copies (TeraCopy…). */
export interface CopyRivalDto {
  name: string;
  clsid: string;
  dll: string;
  /** Registered for every account: removing it asks Windows' permission. */
  machineWide: boolean;
}

export type ShredMethodWire =
  | "zero"
  | "random"
  | "dod-3-pass"
  | "dod-7-pass"
  | "gutmann"
  | "nist-800-88";

export interface SecureDeleteSettingsDto {
  method: ShredMethodWire;
  confirmTwice: boolean;
}

/// FFM-M03 — trash-aware delete + move-to-trash safety nets.
export interface SafetySettingsDto {
  confirmTrashDelete: boolean;
  moveSourceToTrash: boolean;
}

export type LogLevelWire =
  | "off"
  | "trace"
  | "debug"
  | "info"
  | "warn"
  | "error";

export type ErrorPolicyDtoV2 =
  | { kind: "ask" }
  | { kind: "skip" }
  | { kind: "abort" }
  | { kind: "retryN"; maxAttempts: number; backoffMs: number };

export interface AdvancedSettingsDto {
  logLevel: LogLevelWire;
  telemetry: boolean;
  errorPolicy: ErrorPolicyDtoV2;
  historyRetentionDays: number;
  databasePath: string | null;
}

/** Phase 14a — enumeration-time filters. Sizes are byte counts;
 *  dates are signed Unix epoch seconds so pre-1970 mtimes don't wrap.
 *  `null` on a bound means "unbounded on that end". */
export interface FiltersDto {
  enabled: boolean;
  includeGlobs: string[];
  excludeGlobs: string[];
  minSizeBytes: number | null;
  maxSizeBytes: number | null;
  minMtimeUnixSecs: number | null;
  maxMtimeUnixSecs: number | null;
  skipHidden: boolean;
  skipSystem: boolean;
  skipReadonly: boolean;
}

/** Phase 15 — auto-update channel + throttle state. */
export type UpdateChannelWire = "stable" | "beta";

export interface UpdaterSettingsDto {
  autoCheck: boolean;
  channel: UpdateChannelWire;
  lastCheckUnixSecs: number;
  dismissedVersion: string;
  checkIntervalSecs: number;
}

/** Phase 31 — power-policy rule: continue or pause. */
export type PowerRuleDto = { kind: "continue" } | { kind: "pause" };

/** Phase 31 — thermal rule: continue or pause. */
export type ThermalRuleDto = { kind: "continue" } | { kind: "pause" };

/** Phase 31 — power-aware throttling policy (mirrors PowerPoliciesDto). */
export interface PowerPoliciesDto {
  enabled: boolean;
  battery: PowerRuleDto;
  metered: PowerRuleDto;
  cellular: PowerRuleDto;
  presentation: PowerRuleDto;
  fullscreen: PowerRuleDto;
  thermal: ThermalRuleDto;
  keepAwakeDuringJobs: boolean;
}

/** Phase 47 — one diagnostics sample, the `job-diag` event payload. The
 * outer fields are camelCase (DiagDto's serde); the inner `snapshot`
 * (DiagSnapshot) keeps snake_case field names. */
export interface DiagDto {
  snapshot: {
    instant_throughput: number;
    cpu_pct: number;
    thermal_throttling: boolean;
  };
  /** snake_case kind: source_io / dest_io / network / antivirus / cpu /
   * thermal / unknown. */
  bottleneck: string;
  causeEmoji: string;
  causeLabel: string;
}

export interface SettingsDto {
  general: GeneralSettingsDto;
  /** Settings ▸ Accessibility (2026-12-05); an older reply may lack it. */
  accessibility?: AccessibilitySettingsDto;
  transfer: TransferSettingsDto;
  pathTranslation: PathTranslationDto;
  shell: ShellSettingsDto;
  secureDelete: SecureDeleteSettingsDto;
  safety: SafetySettingsDto;
  advanced: AdvancedSettingsDto;
  filters: FiltersDto;
  updater: UpdaterSettingsDto;
  /// Phase 19a — disk-backed scan database. The settings field is
  /// always present in the wire payload; the modal exposes the knobs
  /// inside the Advanced tab.
  scan?: ScanSettingsDto;
  /// Phase 21 — bandwidth shaping (global cap + schedule + auto-throttle).
  network: NetworkSettingsDto;
  /// Phase 31 — power-aware throttling (battery / metered / presentation /
  /// fullscreen / thermal). Always present on the wire (non-Option field).
  power: PowerPoliciesDto;
  /// Phase 29 — drag-and-drop polish (spring-load, drag thumbnails,
  /// invalid-target highlight). Optional on the wire so older
  /// frontends opening a newer settings.toml don't explode.
  dnd?: DndSettingsDto;
  /// Phase 33 — mount-as-filesystem "mount latest snapshot on launch"
  /// toggle. Optional on the wire so older backends without the
  /// field don't break this frontend.
  mount?: MountSettingsDto;
  /// Phase 34 — audit log export + WORM mode. Optional on the wire
  /// so older backends without the field don't break this frontend.
  audit?: AuditSettingsDto;
  /// Phase 35 — encryption + compression policy. Optional on the
  /// wire so older backends without the field don't break this
  /// frontend.
  crypt?: CryptSettingsDto;
  /// Roadmap 17.5t — Settings → Forensic chain-of-custody.
  provenance?: ProvenanceSettingsDto;
  /// Phase 37 — mobile companion (pairing + push). Optional on the
  /// wire so older backends without the field don't break this
  /// frontend.
  mobile?: MobileSettingsDto;
  /// Phase 48 — server mode + observability (Settings → Server).
  /// Always present on the wire (the Rust DTO serializes it with a
  /// serde default).
  server: ServerSettingsDto;
  /// Phase 39 — the browser recovery page (Settings → Server).
  recovery?: RecoverySettingsDto;
}

/** Phase 39 — wire form of `freally_settings::RecoverySettings`. */
export interface RecoverySettingsDto {
  enabled: boolean;
  bindAddress: string;
  /** 0: the system picks a free port on first start, then it is kept. */
  port: number;
  token: string;
  allowNonLoopback: boolean;
}

/** Phase 48 — wire form of `freally_settings::ServerSettings`. */
export type ServerAuthModeWire = "none" | "bearer" | "basic";

export interface ServerAuthDto {
  mode: ServerAuthModeWire;
  token: string;
  user: string;
  password: string;
}

export interface WebhookDto {
  /** "slack" | "discord" | "ntfy" | "pushover" */
  target: string;
  url: string;
  pushoverToken: string;
  pushoverUser: string;
}

export interface ServerSettingsDto {
  webdav: boolean;
  http: boolean;
  s3: boolean;
  sftp: boolean;
  bindAddr: string;
  root: string;
  readonly: boolean;
  auth: ServerAuthDto;
  otelEndpoint: string;
  webhooks: WebhookDto[];
}

/** Phase 37 — wire form of `freally_settings::MobileSettings`. */
export interface MobileSettingsDto {
  pairEnabled: boolean;
  autoConnect: boolean;
  peerjsBroker: string;
  desktopPeerId: string;
  pairings: MobilePairingEntryDto[];
  apnsP8Pem: string;
  apnsTeamId: string;
  apnsKeyId: string;
  /** iOS app bundle id, sent as the mandatory `apns-topic` header. */
  apnsBundleId: string;
  fcmServiceAccountJson: string;
}

export interface MobilePairingEntryDto {
  label: string;
  phonePublicKeyHex: string;
  pairedAt: number;
  pushTarget?: MobilePushTargetDto;
}

export type MobilePushTargetDto =
  | { kind: "apns"; token: string }
  | { kind: "fcm"; token: string }
  | { kind: "stub_endpoint"; url: string };

/** Phase 35 — wire form of `freally_settings::CryptSettings`. */
export type EncryptionModeWire = "off" | "passphrase" | "recipients";
export type CompressionModeWire = "off" | "always" | "smart";

/** Roadmap 17.5t — wire form of `freally_settings::ProvenanceSettings`. */
export interface ProvenanceSettingsDto {
  /** Every new copy or move job writes a signed manifest. */
  enableByDefault: boolean;
  /** The manifest is announced when its job ends. */
  showAfterJob: boolean;
  /** An RFC 3161 timestamp authority; empty asks none. */
  tsaUrl: string;
}

/** A job's manifest, written (the `provenance-manifest` event). */
/** A merge-move's source folder, and how many folders under it (itself
 *  included) it left holding no file. */
export interface SourceFoldersKeptDto {
  jobId: number;
  root: string;
  folders: number;
}

export interface ProvenanceManifestDto {
  jobId: number;
  path: string;
  files: number;
  signed: boolean;
  stamped: boolean;
  /** Why there is no timestamp, when one was asked for. */
  stampError: string | null;
}

/** The signing key Settings → Forensic shows. */
export interface ProvenanceKeyDto {
  fingerprint: string | null;
  /** A portable install whose credential vault is locked: the key is in it
   * and can be neither used nor replaced until it is unlocked (S-48). */
  locked: boolean;
}

export interface CryptSettingsDto {
  encryptionMode: EncryptionModeWire;
  recipientsFile: string;
  compressionMode: CompressionModeWire;
  /** zstd level 1–22. Slider in Settings clamps into that range. */
  compressionLevel: number;
  /** Extras appended to the Smart policy's built-in deny list. */
  compressionExtraDeny: string[];
}

/** Phase 33 — wire form of `freally_settings::MountSettings`. */
export interface MountSettingsDto {
  mountOnLaunch: boolean;
  mountOnLaunchPath: string;
}

/** Phase 34 — wire form of `freally_settings::AuditSettings`. */
export type AuditFormatWire =
  | "csv"
  | "json-lines"
  | "syslog"
  | "cef"
  | "leef";

export interface AuditSettingsDto {
  enabled: boolean;
  format: AuditFormatWire;
  filePath: string;
  /** `"off" | "on"` — persist as string so forward-compat works. */
  worm: string;
  maxSizeBytes: number;
  syslogDestination: string;
}

/** Phase 19a — disk-backed scan database settings. Optional in TS
 *  because the Svelte UI mostly ignores this struct (the Advanced
 *  tab edits a few fields directly through `pushSettings`). */
export interface ScanSettingsDto {
  hashDuringScan: boolean;
  databasePath: string | null;
  autoDeleteAfterDays: number;
  maxScansToKeep: number;
}

/** Phase 21 — wire form of `freally_settings::NetworkSettings`. */
export type BandwidthModeWire = "off" | "fixed" | "schedule";

/** Phase 21 — `unchanged` keeps the global mode authoritative;
 *  `pause` blocks the copy entirely; `cap` overrides at N bytes/s. */
export type AutoThrottleRuleDto =
  | { kind: "unchanged" }
  | { kind: "pause" }
  | { kind: "cap"; value: number };

export interface NetworkSettingsDto {
  mode: BandwidthModeWire;
  fixedBytesPerSecond: number;
  scheduleSpec: string;
  autoOnMetered: AutoThrottleRuleDto;
  autoOnBattery: AutoThrottleRuleDto;
  autoOnCellular: AutoThrottleRuleDto;
}

/** Phase 21 — payload of `shape-rate-changed`. `bytesPerSecond` is
 *  null when the shape is unlimited, 0 when paused, otherwise the
 *  cap. `source` drives the badge's secondary label. */
export interface ShapeRateDto {
  bytesPerSecond: number | null;
  source:
    | "settings"
    | "schedule"
    | "auto-metered"
    | "auto-battery"
    | "auto-cellular"
    | "off";
}

/** Phase 31b — payload of `power-action-changed`.
 *
 *  `kind` is the directive the power policy resolved to. `reason`
 *  is a Fluent-key suffix the UI concatenates onto `power-reason-`
 *  (e.g. `on-battery`), and is null for `continue`. */
export interface PowerActionDto {
  kind: "continue" | "pause" | "cap";
  reason: string | null;
  bytesPerSecond: number | null;
}

/** Phase 15 — return shape of `updater_check_now`. */
export interface UpdateCheckDto {
  availableVersion: string;
  notes: string;
  pubDate: string;
  isNewer: boolean;
  checkedAtUnixSecs: number;
  skippedByThrottle: boolean;
}

export interface ProfileInfoDto {
  name: string;
  path: string;
}

// ---------------------------------------------------------------------
// Phase 25 — two-way sync DTOs (wire payloads from the Tauri runtime).
// ---------------------------------------------------------------------

export type SyncModeWire =
  | "two-way"
  | "mirror-left-to-right"
  | "mirror-right-to-left"
  | "contribute-left-to-right";

export type SyncSideWire = "left-to-right" | "right-to-left";

export type SyncConflictKindWire =
  | "concurrent-write"
  | "delete-edit"
  | "add-add"
  | "corrupt-equal";

export interface SyncPairDto {
  id: string;
  label: string;
  left: string;
  right: string;
  mode: SyncModeWire;
  lastRunAt: string;
  lastRunSummary: string;
  running: boolean;
  /** Phase 26 — true when the pair is in live-mirror mode (a
   *  watcher on the left side triggers a re-sync on each debounced
   *  change). The UI renders a green pulsing dot + "Watching"
   *  label when this flag is set. */
  liveMirror: boolean;
}

export interface SyncStartedDto {
  pairId: string;
  label: string;
  left: string;
  right: string;
  mode: SyncModeWire;
}

export interface SyncConflictDto {
  pairId: string;
  relpath: string;
  kind: SyncConflictKindWire;
  winnerSide: SyncSideWire;
  loserSide: SyncSideWire;
  loserPreservationPath: string;
}

/** `sync-progress`: a running pass's work done of the work it planned
 * (files already in step are not work), at most every 250 ms. */
export interface SyncProgressDto {
  pairId: string;
  done: number;
  total: number;
}

export interface SyncCompletedDto {
  pairId: string;
  appliedLeft: number;
  appliedRight: number;
  deletedLeft: number;
  deletedRight: number;
  conflicts: number;
  cancelled: boolean;
  durationMs: number;
}

export interface SyncFailedDto {
  pairId: string;
  message: string;
}

// ---------------------------------------------------------------------
// Phase 28 — tray-resident Drop Stack
// ---------------------------------------------------------------------

export interface DropStackEntryDto {
  path: string;
  addedAtMs: number;
}

export interface DropStackPathMissingDto {
  path: string;
}

// ---------------------------------------------------------------------
// Phase 29 — destination picker + drag-out staging DTOs.
// ---------------------------------------------------------------------

export interface DirChildDto {
  name: string;
  path: string;
  writable: boolean;
}

/// Wire form of `freally_settings::DndSettings`. Mirrored in
/// `apps/freally-ui/src-tauri/src/ipc.rs`. Governs the Phase 29
/// spring-load + drag-thumbnail UX.
export interface DndSettingsDto {
  springLoadEnabled: boolean;
  springLoadDelayMs: number;
  showDragThumbnails: boolean;
  highlightInvalidTargets: boolean;
}

/// First-run EULA gate status (`eula_status` command). Until `accepted`
/// is true for the current `version`, App renders the EulaGate instead
/// of the main UI.
export interface EulaStatus {
  version: string;
  text: string;
  accepted: boolean;
}

/// Payload of the `shell-enqueue` event — files arriving from the paste
/// hotkey, the intercepted OS copy verb, or a CLI `--enqueue` without a
/// destination. FFM-M01's paste chooser consumes it.
export interface ShellEnqueueDto {
  verb: "copy" | "move";
  paths: string[];
  /** The folder a paste from Explorer was chosen on: no need to ask where. */
  destination?: string | null;
  /** "freally" when the chooser (or Settings) already chose Freally. */
  engine?: "freally" | null;
}

/** A request the app kept for the window (`shell_take_pending`). */
export type ShellRequestDto =
  | ({ kind: "enqueue" } & ShellEnqueueDto)
  | { kind: "hash"; paths: string[] };

/// FFM-M02 — one planned undo action (`undo_plan` / `undo_apply`).
export interface UndoRowDto {
  src: string;
  dst: string;
  size: number;
  action: "trash-dst" | "move-back";
  status: "ready" | "skip-missing" | "skip-changed" | "conflict";
}

export interface UndoPlanDto {
  jobId: number;
  kind: "copy" | "move";
  rows: UndoRowDto[];
  ready: number;
  skipped: number;
}

export interface UndoReportDto {
  done: number;
  skipped: number;
  failed: number;
}
