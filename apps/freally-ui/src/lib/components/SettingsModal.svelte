<!--
  Phase 12 — full Settings modal. Six tabs mirroring the Phase 12
  build-prompt spec:

  - General       : language, theme, start-with-OS, single-instance, minimize-to-tray
  - Transfer      : buffer size, verify, concurrency, reflink, fsync, preserve *
  - Shell         : context menu, intercept default copy (Win), notify on completion
  - (Transfer also holds the safety nets: confirm before Trash, move to Trash)
  - Advanced      : log level, telemetry (always off, displayed as read-only),
                    error policy, history retention, database path
  - Profiles      : save / load / delete / export / import named configs

  Wire-shape: a single `SettingsDto` flows both ways through IPC.
  `get_settings` loads on open; every control change invokes
  `update_settings` so the Rust side both persists to TOML and
  republishes to the live `AppState.settings` lock — the engine then
  picks up new values on the next enqueue without a restart.

  Phase 11b shipped the skeleton (one General tab); Phase 12 fills
  in the remaining five + profile management. Language switcher
  semantics (Intl.DisplayNames rendering + English-pinned-first
  ordering) carried over from Phase 11b.
-->
<script lang="ts">
  import { askConfirm } from "../ask";
  import { withWindowPicture } from "../bugPicture";
  import { modalIn, modalOut } from "../fx/transitions";
  import { setInterfaceSounds } from "../fx/sound";
  import { setThemePreference } from "../theme";
  import { setAccessibility } from "../accessibility";
  import { TEXT_SCALES } from "../../ui-kit/a11y.js";
  import { save as saveDialog, open as openDialog } from "@tauri-apps/plugin-dialog";
  import { formatBytes } from "../format";
  import { escapeToClose } from "../a11y";
  import { isOpenableUrl, parseReleaseNotes } from "../release-notes";
  import { invoke } from "@tauri-apps/api/core";

  /// Hand a release-notes link to the OS browser.
  ///
  /// Never navigates the webview: this window IS the app, so following
  /// a link in place would replace it with a web page and strand the
  /// user. Re-checks the scheme even though `parseReleaseNotes` only
  /// emits http(s) — the notes are remote text, so the click path is
  /// guarded on its own terms rather than by trusting its caller.
  async function openReleaseLink(href: string) {
    if (!isOpenableUrl(href)) return;
    try {
      const opener = await import("@tauri-apps/plugin-opener");
      await opener.openUrl(href);
    } catch {
      // No opener (browser harness, or the plugin is unavailable) —
      // the URL is still on screen to copy.
    }
  }

  import Icon from "../icons/Icon.svelte";
  import MobilePanel from "./MobilePanel.svelte";
  import ConflictProfilesSection from "./ConflictProfilesSection.svelte";
  import ProvenanceTab from "./ProvenanceTab.svelte";
  import HardButton from "./controls/HardButton.svelte";
  import RemotesTab from "./RemotesTab.svelte";
  import SanitizeTab from "./SanitizeTab.svelte";
  import PluginsTab from "./PluginsTab.svelte";
  // Build 3 — FFM-M17 / M18 / M20 each get their own tab; they are
  // list editors, not single toggles, so folding them into an existing
  // pane would bury them.
  import SchedulerPanel from "./SchedulerPanel.svelte";
  import QueueAffinityPanel from "./QueueAffinityPanel.svelte";
  import FavoritesPanel from "./FavoritesPanel.svelte";
  import { errorText } from "../errors";
  import {
    collabRoster,
    collabAddMember,
    collabRemoveMember,
    collabGenerateIdentity,
    collabSas,
    mergeFfmpegStatus,
    mergeFfmpegPrefsGet,
    mergeFfmpegPrefsSet,
    type FfmpegStatusDto,
    type CollabRosterDto,
  } from "../ipc";
  import {
    bugReportContext,
    bugReportPreview,
    bugReportSubmit,
    bugReportClearCrash,
    bugReportPicture,
    bugReportSimulate,
    type BugReportContextDto,
  } from "../ipc";
  import { i18nVersion, locale, setLocale, t } from "../i18n";
  import {
    changedGroups,
    dirtyTabs,
    TAB_GROUPS,
    withDefaults,
    withGroup,
    type SettingsGroup,
  } from "../settings-draft";
  import {
    checkCopyRivals,
    closeSettings,
    pushToast,
    settingsOpen,
    settingsTabRequest,
    setErrorDisplayMode,
  } from "../stores";
  import {
    deleteProfile,
    exportProfile,
    getSettings,
    shellPackageSet,
    shellPackageStatus,
    longPathsEnable,
    longPathsStatus,
    importProfile,
    listProfiles,
    loadProfile,
    queueGetAffinity,
    queueGetPinned,
    queuePinDestination,
    queueSetAffinity,
    queueUnpinDestination,
    resetSettings,
    saveProfile,
    serverStart,
    serverStatus,
    serverStop,
    updateSettings,
    validateScheduleSpec,
    updaterCheckNow,
    updaterDismissVersion,
    // Build 3 — FFM-M21 portable status, FFM-M24 launch at login.
    autostartSet,
    autostartStatus,
    portableStatus,
  } from "../ipc";
  import type {
    AffinityGroupDto,
    AutostartStatusDto,
    LongPathsStatusDto,
    PortableStatusDto,
    ShellPackageStatusDto,
  } from "../types";
  import { systemCopyKeys } from "../os";
  import type { ServerStatusDto } from "../ipc";
  import type {
    PinnedDestinationDto,
    ProfileInfoDto,
    SettingsDto,
    UpdateCheckDto,
    WebhookDto,
  } from "../types";

  type TabId =
    | "general"
    | "accessibility"
    | "transfer"
    | "filters"
    | "shell"
    | "advanced"
    | "updater"
    | "network"
    | "power"
    | "remotes"
    | "mobile"
    | "provenance"
    | "bugreport"
    | "collab"
    | "sanitize"
    | "plugins"
    | "server"
    | "schedules"
    | "queues"
    | "favorites"
    | "profiles";

  let activeTab: TabId = $state("general");

  function switchTab(id: TabId) {
    activeTab = id;
  }

  // Opened on a named tab (the bandwidth badge names Network, the power
  // badge Power).
  $effect(() => {
    if ($settingsOpen && $settingsTabRequest) activeTab = $settingsTabRequest as TabId;
  });
  // Settings: Restore Defaults, OK, Apply, Cancel (the owner, 2026-11-17;
  // `lib/settings-draft.ts`). `settings` is the draft the controls edit;
  // `saved` is what is saved: read on opening, moved on by every save
  // (Apply, OK, an action saving its own group, Reset to defaults, a
  // profile loaded), so a Cancel after any of them goes back to that and no
  // further. Nothing a control does saves anything.
  let settings = $state<SettingsDto | null>(null);

  // The bandwidth schedule, read as it is typed: how many rules, or why not.
  let scheduleCheck = $state<{ ok: boolean; text: string } | null>(null);
  $effect(() => {
    const spec = settings?.network?.mode === "schedule" ? settings.network.scheduleSpec : null;
    if (spec == null) {
      scheduleCheck = null;
      return;
    }
    const timer = setTimeout(() => {
      validateScheduleSpec(spec)
        .then((count) => (scheduleCheck = { ok: true, text: t("settings-network-schedule-valid", { count }) }))
        .catch((e) => (scheduleCheck = { ok: false, text: t("settings-network-schedule-invalid", { error: String(e) }) }));
    }, 250);
    return () => clearTimeout(timer);
  });
  let saved = $state<SettingsDto | null>(null);
  const settingsDirty = $derived(settings !== null && saved !== null && changedGroups(settings, saved).size > 0);
  // (`dirty`, which counts the ffmpeg preference too, is declared beside it below.)
  const unsavedTabs = $derived.by(() => {
    const tabs = settings !== null && saved !== null ? dirtyTabs(settings, saved) : new Set<string>();
    if (ffmpegDirty) tabs.add("collab");
    if (pinsDirty) tabs.add("general");
    if (groupsDirty) tabs.add("queues");
    return tabs;
  });
  // The language when the dialog opened (or was last saved): a language
  // chosen and then cancelled goes back to it.
  let savedLocale = "";
  const snap = (s: SettingsDto): SettingsDto => JSON.parse(JSON.stringify(s)) as SettingsDto;

  /// Take a save's answer as what is saved, and show it everywhere outside
  /// the dialog that follows the settings.
  function adoptSaved(next: SettingsDto) {
    saved = snap(next);
    savedLocale = $locale.code;
    setInterfaceSounds(next.general.interfaceSounds ?? true, (next.general.interfaceSoundsVolume ?? 70) / 100);
    setThemePreference(next.general.theme);
    setAccessibility(next.accessibility);
    setErrorDisplayMode(next.general.errorDisplayMode);
  }

  /// What an action needs saved, and only that: `group` from the draft
  /// over what is saved. The draft's other changes wait for Apply.
  async function saveGroup(group: SettingsGroup): Promise<boolean> {
    if (!settings || !saved) return false;
    try {
      const next = await updateSettings(withGroup(saved, settings, group));
      adoptSaved(next);
      // Closed meanwhile: there is no copy left to update.
      if (settings) settings = { ...snap(settings), [group]: snap(next)[group] } as SettingsDto;
      return true;
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
      return false;
    }
  }

  /// Apply (and OK): save the whole draft.
  async function saveSettings(): Promise<boolean> {
    if (!settings) return false;
    const wasDefault = saved?.shell.pasteEngine === "freally";
    try {
      const recoveryBefore = JSON.stringify(saved?.recovery ?? null);
      const next = await updateSettings(settings);
      adoptSaved(next);
      settings = snap(next);
      // The recovery page starts or stops as its saved settings say.
      if (JSON.stringify(next.recovery ?? null) !== recoveryBefore) await refreshRecovery(true);
      // Freally just made the default: another app's copy handler
      // (TeraCopy…) would still answer Explorer first. Ask once.
      if (next.shell.pasteEngine === "freally" && !wasDefault) void checkCopyRivals();
      return true;
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
      return false;
    }
  }

  /// A control changed: nothing is saved. Only what is shown live while
  /// choosing follows the draft (the theme, the sounds); Cancel puts it back.
  function preview() {
    if (!settings) return;
    setThemePreference(settings.general.theme);
    setAccessibility(settings.accessibility);
    setInterfaceSounds(settings.general.interfaceSounds ?? true, (settings.general.interfaceSoundsVolume ?? 70) / 100);
  }

  async function apply() {
    if (busy || !dirty) return;
    busy = true;
    try {
      await saveAll();
    } finally {
      busy = false;
    }
  }

  /// Everything with unsaved changes: the settings, the ffmpeg preference.
  async function saveAll(): Promise<boolean> {
    if (settingsDirty && !(await saveSettings())) return false;
    if (ffmpegDirty && !(await saveFfmpegPrefs())) return false;
    if (pinsDirty && !(await savePins())) return false;
    if (groupsDirty && !(await saveGroups())) return false;
    if (autostartDirty && !(await saveAutostart())) return false;
    return true;
  }

  async function ok() {
    if (busy) return;
    busy = true;
    try {
      if (!dirty || (await saveAll())) closeSettings();
    } finally {
      busy = false;
    }
  }

  /// Cancel, and every other way out (Escape, the close button, a click
  /// outside): the draft goes back to what is saved, and so does everything
  /// shown live while choosing.
  function cancel() {
    if (busy) return;
    if (saved && settingsDirty) {
      settings = snap(saved);
      setThemePreference(saved.general.theme);
      setAccessibility(saved.accessibility);
      setInterfaceSounds(saved.general.interfaceSounds ?? true, (saved.general.interfaceSoundsVolume ?? 70) / 100);
    }
    if (ffmpegSaved && ffmpegDirty) {
      ffmpegEnabled = ffmpegSaved.enabled;
      ffmpegPath = ffmpegSaved.path;
    }
    if (pinsSaved && pinsDirty) pinsDraft = copyOf(pinsSaved);
    if (groupsSaved && groupsDirty) groupsDraft = copyOf(groupsSaved);
    autostartWanted = null;
    if (savedLocale && $locale.code !== savedLocale) void setLocale(savedLocale);
    closeSettings();
  }

  /// Restore Defaults: the open tab's settings as a fresh install has them,
  /// shown as unsaved changes (Apply or OK saves them, Cancel drops them).
  // The browser recovery page (Phase 39): its live state, and the two
  // actions that act at once (show the address, a new token).
  type RecoveryStatus = { serverActive: boolean; boundPort: number; token: string; url: string | null };
  let recovery = $state<RecoveryStatus | null>(null);
  let recoveryShown = $state(false);
  async function refreshRecovery(apply = false) {
    try {
      recovery = (await invoke(apply ? "recovery_apply" : "recovery_status")) as RecoveryStatus;
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
  $effect(() => {
    if (activeTab === "server" && recovery === null) void refreshRecovery();
  });
  async function rotateRecoveryToken() {
    if (!(await askConfirm(t("settings-recovery-rotate-confirm")))) return;
    try {
      recovery = (await invoke("recovery_rotate_token")) as RecoveryStatus;
      // The token is a saved setting: what is saved, and the draft, take it.
      if (saved?.recovery) saved = { ...saved, recovery: { ...saved.recovery, token: recovery.token } };
      if (settings?.recovery) settings = { ...settings, recovery: { ...settings.recovery, token: recovery.token } };
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function restoreDefaults() {
    if (busy || !settings) return;
    // A fresh install has no drive queue groups and no tray destinations.
    if (activeTab === "queues") {
      groupsDraft = [];
      return;
    }
    if (!TAB_GROUPS[activeTab]) return;
    if (activeTab === "general") pinsDraft = [];
    try {
      const defaults = await invoke<SettingsDto>("default_settings");
      settings = withDefaults(settings, defaults, activeTab);
      preview();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
  let profiles = $state<ProfileInfoDto[]>([]);
  let profileNameInput = $state("");
  let busy = $state(false);

  // FFM-M21 / FFM-M24 — both read live OS state, not the persisted
  // preference, so the pane tells the truth after a login item was
  // removed by hand or the app was launched from a portable stick.
  let portable = $state<PortableStatusDto | null>(null);
  let autostart = $state<AutostartStatusDto | null>(null);
  let autostartError = $state("");
  async function loadSystemStatus() {
    try {
      // Normalise to `null`: every reader below guards on `!== null`,
      // and a probe that resolves with nothing would otherwise sail
      // past that guard and crash the pane on `.supported`.
      const [p, a] = await Promise.all([portableStatus(), autostartStatus()]);
      portable = p ?? null;
      autostart = a ?? null;
    } catch (e) {
      autostartError = errorText(e);
    }
  }

  // Start with the OS, as the box now says: a change, like every other one
  // here, waits for Apply or OK, and Cancel drops it. It changed the OS at
  // once, so Cancel left it changed (Gemini's review, B-107).
  let autostartWanted = $state<boolean | null>(null);
  const autostartDirty = $derived(
    autostartWanted !== null && autostartWanted !== (autostart?.enabled ?? null),
  );

  function onAutostartToggle(event: Event) {
    autostartWanted = (event.currentTarget as HTMLInputElement).checked;
    autostartError = "";
  }

  /// Apply (and OK): the OS's start-with-me switch, as the box says.
  async function saveAutostart(): Promise<boolean> {
    if (autostartWanted === null) return true;
    try {
      autostart = await autostartSet(autostartWanted);
      if (settings !== null) settings.general.startWithOs = autostart.enabled;
      if (saved !== null) saved.general.startWithOs = autostart.enabled;
      autostartWanted = null;
      return true;
    } catch (e) {
      autostartError = errorText(e);
      // Re-read so the box shows what the OS actually holds rather than a
      // state we failed to reach.
      autostart = (await autostartStatus()) ?? null;
      autostartWanted = null;
      return false;
    }
  }

  // Native self-name (endonym) for each shipped locale — shown verbatim in
  // the picker so a user finds their language regardless of the active UI
  // language. Each value is the language's own name.
  const ENDONYMS: Record<string, string> = {
    en: "English",
    es: "Español",
    "zh-CN": "简体中文",
    hi: "हिन्दी",
    ar: "العربية",
    "pt-BR": "Português (Brasil)",
    ru: "Русский",
    ja: "日本語",
    de: "Deutsch",
    fr: "Français",
    ko: "한국어",
    it: "Italiano",
    tr: "Türkçe",
    vi: "Tiếng Việt",
    pl: "Polski",
    nl: "Nederlands",
    id: "Bahasa Indonesia",
    uk: "Українська",
  };

  // Always show the language's native self-name (endonym), never a name
  // localized to the active UI language — so the list reads the same no
  // matter which language is currently selected.
  function displayName(code: string): string {
    return ENDONYMS[code] ?? code;
  }

  // Phase 14a — HTML `<input type="date">` yields "yyyy-mm-dd" in the
  // user's local calendar; we store and compare against mtime in UTC
  // seconds so "everything before 2026-01-01" means midnight UTC
  // regardless of where the user lives. `null` on either side of the
  // boundary means "unbounded on that end".
  function secsToDateInput(secs: number | null): string {
    if (secs === null) return "";
    const d = new Date(secs * 1000);
    const y = d.getUTCFullYear().toString().padStart(4, "0");
    const m = (d.getUTCMonth() + 1).toString().padStart(2, "0");
    const day = d.getUTCDate().toString().padStart(2, "0");
    return `${y}-${m}-${day}`;
  }

  function dateInputToSecs(input: string): number | null {
    if (!input) return null;
    const parts = input.split("-");
    if (parts.length !== 3) return null;
    const y = parseInt(parts[0], 10);
    const m = parseInt(parts[1], 10);
    const d = parseInt(parts[2], 10);
    if (!Number.isFinite(y) || !Number.isFinite(m) || !Number.isFinite(d)) return null;
    return Math.floor(Date.UTC(y, m - 1, d) / 1000);
  }

  // Fixed display order: English first, then the rest alphabetically by their
  // English language name. Independent of the active locale, so the picker
  // never reorders when the user switches languages.
  const LOCALE_ORDER = [
    "en", "ar", "zh-CN", "nl", "fr", "de", "hi", "id", "it",
    "ja", "ko", "pl", "pt-BR", "ru", "es", "tr", "uk", "vi",
  ];
  const orderedLocales = $derived.by<string[]>(() => {
    const all = $locale.available;
    const known = LOCALE_ORDER.filter((c) => all.includes(c));
    const extra = all.filter((c) => !LOCALE_ORDER.includes(c));
    return [...known, ...extra];
  });

  // Load settings + profiles every time the modal opens. The copy kept
  // from an earlier opening is stale as soon as anything else writes the
  // settings (the mobile onboarding's dismissal, a bridge write, another
  // window), and every control here saves the whole copy back, so a
  // stale copy undid those changes. Found by the app leg (2026-11-17,
  // `@settings.server`: a server set up while the modal was closed
  // started with the old, empty protocol list). One read per opening.
  $effect(() => {
    if ($settingsOpen) {
      void refresh();
    }
  });

  async function refresh() {
    busy = true;
    try {
      // FFM-M21 / FFM-M24 — the two status probes are independent of
      // the settings read and of each other, so all four go out at
      // once. The General pane then paints the portable banner and the
      // real autostart state on first render rather than flashing a
      // wrong checkbox.
      const [s, p] = await Promise.all([
        getSettings(),
        listProfiles(),
        loadSystemStatus(),
      ]);
      settings = s;
      saved = snap(s);
      savedLocale = $locale.code;
      profiles = p;
      // Read again when their tab is shown: what another window or the
      // tray changed meanwhile, and nothing left over from the last opening.
      pinsSaved = null;
      groupsSaved = null;
      groupsError = "";
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      busy = false;
    }
  }

  async function onLocaleChange(e: Event) {
    const target = e.currentTarget as HTMLSelectElement;
    const code = target.value;
    if (!settings) return;
    settings = { ...settings, general: { ...settings.general, language: code } };
    // Shown at once, so the person reads the dialog in the language they
    // chose; saved only by Apply or OK, and Cancel puts the old one back.
    await setLocale(code);
  }

  // The copy handler, TeraCopy's way (owner, 2026-11-17, with its
  // Preferences: "like this"): "Register copy handler" makes Freally answer
  // Explorer's pastes and drags, asking who copies each time; "Use as the
  // default" drops the question; both off, Windows copies. The older
  // copy-verb override (`interceptDefaultCopy`) is superseded by it and
  // switched off whenever these change, so the two never stack.
  const onWindows = typeof navigator !== "undefined" && navigator.userAgent.toLowerCase().includes("windows");

  function setRegistered(on: boolean) {
    if (!settings) return;
    settings.shell.pasteEngine = on ? "ask" : "windows";
    settings.shell.interceptDefaultCopy = false;
    preview();
  }

  // Windows 11's first menu: an action (it acts at once, asking Windows'
  // permission the first time), loaded when the Shell tab opens.
  let shellPackage = $state<ShellPackageStatusDto | null>(null);
  let shellPackageBusy = $state(false);

  $effect(() => {
    if (activeTab === "shell" && shellPackage === null && onWindows) {
      void shellPackageStatus()
        .then((s) => (shellPackage = s))
        .catch(() => (shellPackage = { supported: false, installed: false, trusted: false }));
    }
  });

  // Windows' own long paths: an action too (Windows asks its permission
  // once), loaded when the Transfer tab opens (owner, 2026-11-21).
  let longPaths = $state<LongPathsStatusDto | null>(null);
  let longPathsBusy = $state(false);

  $effect(() => {
    if (activeTab === "transfer" && longPaths === null && onWindows) {
      void longPathsStatus()
        .then((s) => (longPaths = s))
        .catch(() => (longPaths = { supported: false, enabled: false }));
    }
  });

  async function enableLongPaths() {
    longPathsBusy = true;
    try {
      longPaths = await longPathsEnable();
    } catch (e) {
      pushToast("error", t("settings-windows-long-paths-failed", { error: e instanceof Error ? e.message : String(e) }));
    } finally {
      longPathsBusy = false;
    }
  }

  async function toggleShellPackage() {
    if (!shellPackage) return;
    shellPackageBusy = true;
    try {
      shellPackage = await shellPackageSet(!shellPackage.installed);
    } catch (e) {
      pushToast("error", t("settings-win11-menu-failed", { error: e instanceof Error ? e.message : String(e) }));
    } finally {
      shellPackageBusy = false;
    }
  }

  function setDefaultHandler(on: boolean) {
    if (!settings) return;
    settings.shell.pasteEngine = on ? "freally" : "ask";
    settings.shell.interceptDefaultCopy = false;
    preview();
  }

  async function onResetAll() {
    if (!(await askConfirm(t("settings-reset-confirm")))) return;
    try {
      // Saved at once (it asked first): what is saved moves with it, so a
      // Cancel afterwards cannot put the old settings back.
      const next = await resetSettings();
      adoptSaved(next);
      settings = snap(next);
      pushToast("success", "toast-settings-reset");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // ---- Profiles ------------------------------------------------------

  async function onSaveProfile() {
    const name = profileNameInput.trim();
    if (!name) return;
    try {
      await saveProfile(name);
      profileNameInput = "";
      profiles = await listProfiles();
      pushToast("success", "toast-profile-saved");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onLoadProfile(name: string) {
    try {
      // An action: the profile is saved as it loads, and what is saved
      // moves with it.
      const next = await loadProfile(name);
      adoptSaved(next);
      settings = snap(next);
      pushToast("info", "toast-profile-loaded");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onDeleteProfile(name: string) {
    if (!(await askConfirm(t("settings-profile-delete-confirm", { name })))) return;
    try {
      await deleteProfile(name);
      profiles = await listProfiles();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onExportProfile(name: string) {
    const dest = await saveDialog({
      defaultPath: `${name}.json`,
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (typeof dest !== "string") return;
    try {
      await exportProfile(name, dest);
      pushToast("success", "toast-profile-exported");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onImportProfile() {
    const src = await openDialog({
      multiple: false,
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (typeof src !== "string") return;
    // Named from the name field, as Save is, or else after the file. It
    // asked through the browser's own prompt box, which macOS's web view
    // does not show (Import did nothing there), and which shows the system's
    // arrow (Gemini's review, B-69).
    const name =
      profileNameInput.trim() ||
      (src.split(/[\\/]/).pop() ?? "").replace(/\.json$/i, "").trim();
    if (!name) return;
    try {
      await importProfile(name, src);
      profileNameInput = "";
      profiles = await listProfiles();
      pushToast("success", "toast-profile-imported");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // ---- Error-policy helper ------------------------------------------
  // The ErrorPolicy enum's three inline-args shape doesn't bind cleanly
  // with `<select>`, so we carry the variant choice in a plain string
  // and write back a structured object on change.
  function errorPolicyKind(
    ep: SettingsDto["advanced"]["errorPolicy"],
  ): string {
    return ep.kind;
  }

  function setErrorPolicy(kind: string) {
    if (!settings) return;
    let next: SettingsDto["advanced"]["errorPolicy"];
    switch (kind) {
      case "skip":
        next = { kind: "skip" };
        break;
      case "abort":
        next = { kind: "abort" };
        break;
      case "retryN":
        next = { kind: "retryN", maxAttempts: 3, backoffMs: 250 };
        break;
      default:
        next = { kind: "ask" };
    }
    settings = {
      ...settings,
      advanced: { ...settings.advanced, errorPolicy: next },
    };
    preview();
  }

  // ---- Phase 45.6 — tray-pinned destinations ----------------------
  // Local form state for the "Add destination" row. The list is the
  // dialog's draft (`pinsDraft`, below), saved by Apply or OK through
  // `queuePinDestination` / `queueUnpinDestination`.
  let trayPinLabel = $state("");
  let trayPinPath = $state("");

  async function onPickTrayPinPath() {
    try {
      const picked = await openDialog({ multiple: false, directory: true });
      if (typeof picked === "string" && picked.length > 0) {
        trayPinPath = picked;
      }
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // The tray destinations and the drive queue groups are kept beside the
  // settings, each by its own commands, but they are settings of this
  // dialog: unsaved changes until Apply or OK, put back by Cancel (the
  // fleet's Settings rule; found 2026-11-18: both were saved on the click).
  // Read when their tab is first shown after each opening.
  function copyOf<T>(v: T): T {
    return JSON.parse(JSON.stringify(v)) as T;
  }
  let pinsSaved = $state<PinnedDestinationDto[] | null>(null);
  let pinsDraft = $state<PinnedDestinationDto[]>([]);
  let groupsSaved = $state<AffinityGroupDto[] | null>(null);
  let groupsDraft = $state<AffinityGroupDto[]>([]);
  let groupsError = $state("");
  const pinsDirty = $derived(pinsSaved !== null && JSON.stringify(pinsSaved) !== JSON.stringify(pinsDraft));
  const groupsDirty = $derived(groupsSaved !== null && JSON.stringify(groupsSaved) !== JSON.stringify(groupsDraft));
  $effect(() => {
    if (activeTab !== "general" || pinsSaved !== null) return;
    void queueGetPinned()
      .then((list) => {
        pinsSaved = list;
        pinsDraft = copyOf(list);
      })
      .catch((e) => pushToast("error", errorText(e)));
  });
  $effect(() => {
    if (activeTab !== "queues" || groupsSaved !== null) return;
    void queueGetAffinity()
      .then((list) => {
        groupsSaved = list;
        groupsDraft = copyOf(list);
      })
      .catch((e) => (groupsError = errorText(e)));
  });

  function onAddTrayPin() {
    const label = trayPinLabel.trim();
    const path = trayPinPath.trim();
    // Silent no-op on empty inputs — the Add button is visible but
    // the user sees the row simply not appear, matching the
    // "Settings panel is responsive, never shouts" pattern of the
    // rest of this modal.
    if (label.length === 0 || path.length === 0) return;
    if (!pinsDraft.some((p) => p.label === label && p.path === path)) {
      pinsDraft = [...pinsDraft, { label, path }];
    }
    trayPinLabel = "";
    trayPinPath = "";
  }

  function onRemoveTrayPin(row: PinnedDestinationDto) {
    pinsDraft = pinsDraft.filter((p) => !(p.label === row.label && p.path === row.path));
  }

  /// Apply / OK for the tray destinations: what left the list unpinned,
  /// what joined it pinned, then the list read back as saved.
  async function savePins(): Promise<boolean> {
    if (pinsSaved === null) return true;
    const key = (p: PinnedDestinationDto) => `${p.label}\u0000${p.path}`;
    const kept = new Set(pinsDraft.map(key));
    const had = new Set(pinsSaved.map(key));
    try {
      for (const p of pinsSaved) if (!kept.has(key(p))) await queueUnpinDestination(p.label, p.path);
      for (const p of pinsDraft) if (!had.has(key(p))) await queuePinDestination(p.label, p.path);
      const list = await queueGetPinned();
      pinsSaved = list;
      pinsDraft = copyOf(list);
      return true;
    } catch (e) {
      pushToast("error", errorText(e));
      return false;
    }
  }

  /// Apply / OK for the drive queue groups: the whole list, as the queue
  /// takes it from then on.
  async function saveGroups(): Promise<boolean> {
    try {
      const list = await queueSetAffinity(copyOf(groupsDraft));
      groupsSaved = list;
      groupsDraft = copyOf(list);
      groupsError = "";
      return true;
    } catch (e) {
      groupsError = errorText(e);
      pushToast("error", groupsError);
      return false;
    }
  }

  // ---- Phase 15 updater -----------------------------------------------
  // Most-recent check result; populated on demand. Rendered below the
  // channel selector when non-null.
  let lastCheck = $state<UpdateCheckDto | null>(null);
  let checking = $state(false);

  async function onCheckForUpdatesNow() {
    checking = true;
    try {
      // `force: true` bypasses the 24 h throttle — the UI button is
      // an explicit user action so the throttle doesn't apply.
      const res = await updaterCheckNow(true, null);
      lastCheck = res;
      // The backend bumped `lastCheckUnixSecs` on its side; re-pull
      // settings so the displayed timestamp stays in sync without the
      // user having to close+reopen the modal.
      if (settings) {
        const s = await getSettings();
        adoptSaved(s);
        settings = { ...snap(settings), updater: snap(s).updater };
      }
      if (res.isNewer) {
        pushToast("info", "toast-update-available");
      } else if (res.availableVersion) {
        pushToast("success", "toast-update-up-to-date");
      }
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      checking = false;
    }
  }

  /**
   * Phase 34 — Settings → Advanced → Audit log actions.
   * `onAuditTestWrite` emits a synthetic LoginEvent through the live
   * sink so the user can confirm the log file is reachable; the
   * backend refuses when audit is disabled or the sink failed to
   * open. `onAuditVerifyChain` recomputes the BLAKE3 chain hash end-
   * to-end and surfaces the summary as a toast.
   */
  async function onAuditTestWrite() {
    // The sink writes where the saved settings say: the audit settings on
    // screen are saved first (only those).
    if (!(await saveGroup("audit"))) return;
    try {
      await invoke("audit_test_write");
      pushToast("success", "toast-audit-test-write-ok");
      await refreshAuditStatus();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // What the audit sink is doing as saved (read again on the tab, and
  // after a test write): writing where, or why not.
  type AuditStatus = { enabled: boolean; sinkActive: boolean; path: string; bytesWritten: number };
  let auditStatus = $state<AuditStatus | null>(null);
  async function refreshAuditStatus() {
    try {
      auditStatus = (await invoke("audit_status")) as AuditStatus;
    } catch (e) {
      console.error("[audit_status]", e);
    }
  }
  $effect(() => {
    if (activeTab === "advanced" && saved) void refreshAuditStatus();
  });

  /** Verify a log other than the one in use (a rotated or exported one). */
  async function onAuditVerifyFile() {
    if (!settings) return;
    const picked = await openDialog({ multiple: false, directory: false, title: t("settings-audit-verify-file") });
    if (typeof picked !== "string") return;
    try {
      const report = (await invoke("audit_verify_file", { path: picked, format: settings?.audit?.format ?? "json-lines" })) as {
        total: number;
        mismatches: number;
        missing: number;
      };
      const ok = report.mismatches === 0 && report.missing === 0;
      pushToast(ok ? "success" : "error", ok ? "toast-audit-verify-ok" : "toast-audit-verify-failed");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // What new copies will do with encryption and compression, as saved.
  type CryptStatus = {
    encryptionActive: boolean;
    compressionActive: boolean;
    recipientKinds: string[];
    denyExtensionCount: number;
    effectiveLevel: number;
  };
  let cryptStatus = $state<CryptStatus | null>(null);
  $effect(() => {
    if (activeTab !== "transfer" || !saved) return;
    void saved.crypt;
    invoke("crypt_status")
      .then((st) => (cryptStatus = st as CryptStatus))
      .catch((e) => console.error("[crypt_status]", e));
  });

  async function onAuditVerifyChain() {
    if (!(await saveGroup("audit"))) return;
    try {
      const report = (await invoke("audit_verify")) as {
        total: number;
        matches: number;
        mismatches: number;
        missing: number;
      };
      if (report.mismatches === 0 && report.missing === 0) {
        pushToast("success", "toast-audit-verify-ok");
      } else {
        pushToast("error", "toast-audit-verify-failed");
      }
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onDismissAvailable() {
    if (!lastCheck || !lastCheck.availableVersion) return;
    try {
      // An action, saved by the backend: the draft and what is saved both
      // take it, so it is not an unsaved change.
      await updaterDismissVersion(lastCheck.availableVersion);
      const dismissedVersion = lastCheck.availableVersion;
      if (settings) settings = { ...settings, updater: { ...settings.updater, dismissedVersion } };
      if (saved) saved = { ...saved, updater: { ...saved.updater, dismissedVersion } };
      lastCheck = null;
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  function formatLastCheckLabel(unixSecs: number): string {
    if (!unixSecs || unixSecs <= 0) return t("settings-updater-last-never");
    const d = new Date(unixSecs * 1000);
    return d.toLocaleString();
  }

  // ---- Phase 48 — Settings → Server ---------------------------------
  // The form binds to `settings.server.*` and persists through the
  // standard `pushSettings()` path; the Start / Stop control drives the
  // live `ServerHandle` via the dedicated `server_*` IPC commands. The
  // status line + metrics URL come from `serverStatus`.
  let serverState = $state<ServerStatusDto | null>(null);
  let serverBusy = $state(false);

  // Pull the live status the first time the Server tab is opened.
  $effect(() => {
    if (activeTab === "server" && serverState === null) {
      void refreshServerStatus();
    }
  });

  async function refreshServerStatus() {
    try {
      serverState = await serverStatus();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onServerStart() {
    serverBusy = true;
    try {
      // Persist the form first so `server_start` builds its config from
      // the values the user just edited.
      // An action: the server starts from what is saved, so the server
      // settings on screen are saved first (only those).
      if (!(await saveGroup("server"))) return;
      serverState = await serverStart();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      serverBusy = false;
    }
  }

  async function onServerStop() {
    serverBusy = true;
    try {
      serverState = await serverStop();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      serverBusy = false;
    }
  }

  function onAddWebhook() {
    if (!settings) return;
    const next: WebhookDto = {
      target: "slack",
      url: "",
      pushoverToken: "",
      pushoverUser: "",
    };
    settings = {
      ...settings,
      server: {
        ...settings.server,
        webhooks: [...settings.server.webhooks, next],
      },
    };
    preview();
  }

  function onRemoveWebhook(index: number) {
    if (!settings) return;
    settings = {
      ...settings,
      server: {
        ...settings.server,
        webhooks: settings.server.webhooks.filter((_, i) => i !== index),
      },
    };
    preview();
  }

  async function onPickServerRoot() {
    if (!settings) return;
    try {
      const picked = await openDialog({ multiple: false, directory: true });
      if (typeof picked === "string" && picked.length > 0) {
        settings = {
          ...settings,
          server: { ...settings.server, root: picked },
        };
        preview();
      }
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
  // Phase 53 — decoded video thumbnails are opt-in and run against an
  // ffmpeg the user installed themselves. Nothing is bundled, which is
  // exactly what keeps ffmpeg's LGPL terms off this project.
  let ffmpeg = $state<FfmpegStatusDto | null>(null);
  let ffmpegEnabled = $state(false);
  let ffmpegPath = $state("");

  $effect(() => {
    if (activeTab !== "collab" || ffmpeg !== null) return;
    void (async () => {
      try {
        ffmpeg = await mergeFfmpegStatus();
        const prefs = await mergeFfmpegPrefsGet();
        ffmpegEnabled = prefs.enabled;
        ffmpegPath = prefs.path;
        ffmpegSaved = { enabled: prefs.enabled, path: prefs.path };
      } catch (e) {
        console.error("[merge_ffmpeg_status]", e);
      }
    })();
  });

  // The ffmpeg preference is kept beside the settings, not in them, but it
  // is one more setting of this dialog: an unsaved change until Apply or
  // OK, put back by Cancel.
  let ffmpegSaved = $state<{ enabled: boolean; path: string } | null>(null);
  const ffmpegDirty = $derived(
    ffmpegSaved !== null && (ffmpegSaved.enabled !== ffmpegEnabled || ffmpegSaved.path !== ffmpegPath),
  );
  const dirty = $derived(
    settingsDirty || ffmpegDirty || pinsDirty || groupsDirty || autostartDirty,
  );

  async function saveFfmpegPrefs(): Promise<boolean> {
    try {
      await mergeFfmpegPrefsSet({ enabled: ffmpegEnabled, path: ffmpegPath });
      ffmpegSaved = { enabled: ffmpegEnabled, path: ffmpegPath };
      // Re-probe: the path may now resolve, or stop resolving.
      ffmpeg = await mergeFfmpegStatus();
      return true;
    } catch (e) {
      console.error("[merge_ffmpeg_prefs_set]", e);
      return false;
    }
  }

  // Phase 51 — collaboration roster. Recipients are public keys, so
  // nothing shown in this list is a secret; the one secret the panel
  // ever produces is a freshly generated identity, displayed once and
  // stored nowhere.
  let collab = $state<CollabRosterDto | null>(null);
  let collabLabel = $state("");
  let collabRecipient = $state("");
  let collabNewSecret = $state<string | null>(null);
  let sasLeft = $state("");
  let sasRight = $state("");
  let sasCode = $state("");

  $effect(() => {
    if (activeTab !== "collab" || collab !== null) return;
    void (async () => {
      try {
        collab = await collabRoster();
      } catch (e) {
        console.error("[collab_roster]", e);
      }
    })();
  });

  async function collabRefresh(): Promise<void> {
    try {
      collab = await collabRoster();
    } catch (e) {
      console.error("[collab_roster]", e);
    }
  }

  async function collabAdd(): Promise<void> {
    try {
      await collabAddMember(collabLabel, collabRecipient);
      collabLabel = "";
      collabRecipient = "";
      await collabRefresh();
    } catch (e) {
      // Said, never only logged: a locked credential file, a bad key.
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function collabRemove(label: string): Promise<void> {
    // Revoking is for good (forward-only): asked first.
    if (!(await askConfirm(t("collab-remove-confirm", { name: label })))) return;
    try {
      await collabRemoveMember(label);
      await collabRefresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function collabGenerate(): Promise<void> {
    try {
      const pair = await collabGenerateIdentity();
      collabNewSecret = pair[0];
      collabRecipient = pair[1];
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // Team files: a file sealed for every member, or one opened with your
  // own identity secret. Actions: they write at once, beside the file.
  let collabSecret = $state("");
  async function collabEncryptFile(): Promise<void> {
    const src = await openDialog({ multiple: false, directory: false, title: t("collab-encrypt-file") });
    if (typeof src !== "string") return;
    const dst = await saveDialog({ defaultPath: `${src}.team`, title: t("collab-encrypt-file") });
    if (!dst) return;
    try {
      await invoke("collab_encrypt", { path: src, dst });
      pushToast("success", "toast-collab-encrypted");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
  async function collabDecryptFile(): Promise<void> {
    if (!collabSecret.trim()) return;
    const src = await openDialog({ multiple: false, directory: false, title: t("collab-decrypt-file") });
    if (typeof src !== "string") return;
    const dst = await saveDialog({ defaultPath: src.replace(/\.team$/, ""), title: t("collab-decrypt-file") });
    if (!dst) return;
    try {
      await invoke("collab_decrypt", { path: src, dst, secret: collabSecret.trim() });
      pushToast("success", "toast-collab-decrypted");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // The secrets this dialog shows or is given go when it closes: it stays
  // mounted, so a new identity secret, a typed one and the recovery
  // page's address (it carries the token) were there again on the next
  // open (Gemini's review, S-67).
  $effect(() => {
    if (!$settingsOpen) {
      collabNewSecret = null;
      collabSecret = "";
      recoveryShown = false;
      // Its copy of the settings goes too: kept, the next opening showed it
      // at once, and the fresh read landing a moment later undid a change
      // made meanwhile (the app leg, 2026-12-05, `@settings.forensic`).
      settings = null;
      saved = null;
    }
  });

  async function collabComputeSas(): Promise<void> {
    try {
      sasCode = await collabSas(sasLeft, sasRight);
    } catch (e) {
      console.error("[collab_sas]", e);
    }
  }

  // Opt-in bug reporting. Nothing here transmits: the backend only
  // opens a pre-filled GitHub / Gmail / mail-client window, and the
  // user still presses Send. The preview is the exact submitted text.
  let bugCtx = $state<BugReportContextDto | null>(null);
  let bugDescription = $state("");
  let bugIncludeCrash = $state(true);
  let bugPreview = $state("");
  // ⛔ The picture (the owner, 2026-12-03): Settings steps aside while the app's
  // window is put on the clipboard, then says it is waiting to be pasted.
  let bugHidden = $state(false);
  let bugPictured = $state(false);

  $effect(() => {
    if (activeTab !== "bugreport" || bugCtx !== null) return;
    void (async () => {
      try {
        bugCtx = await bugReportContext();
      } catch (e) {
        console.error("[bug_report_context]", e);
      }
    })();
  });

  async function refreshBugPreview(): Promise<void> {
    try {
      bugPreview = await bugReportPreview(
        bugDescription,
        bugIncludeCrash && !!bugCtx?.pendingCrash,
      );
    } catch (e) {
      console.error("[bug_report_preview]", e);
    }
  }

  async function sendBug(channel: "github" | "gmail" | "email"): Promise<void> {
    bugPictured = await withWindowPicture((hidden) => (bugHidden = hidden), bugReportPicture);
    try {
      await bugReportSubmit(
        bugDescription,
        bugIncludeCrash && !!bugCtx?.pendingCrash,
        channel,
      );
    } catch (e) {
      console.error("[bug_report_submit]", e);
    }
  }

  async function dismissCrash(): Promise<void> {
    try {
      await bugReportClearCrash();
      bugCtx = await bugReportContext();
      bugPreview = "";
    } catch (e) {
      console.error("[bug_report_clear_crash]", e);
    }
  }

  async function simulateCrash(): Promise<void> {
    try {
      await bugReportSimulate();
      bugCtx = await bugReportContext();
    } catch (e) {
      console.error("[bug_report_simulate]", e);
    }
  }
</script>

{#if $settingsOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- Click-outside-to-dismiss. The keyboard equivalent is Escape,
       registered at the window level by `use:escapeToClose` on the
       dialog below, so it fires wherever focus happens to be — which
       an `onkeydown` on this element could not do. -->
  <div
    in:modalIn
    out:modalOut
    class="backdrop"
    role="presentation"
    onclick={cancel}
    style:visibility={bugHidden ? "hidden" : undefined}
  >
    {#key $i18nVersion}
    <div
      class="modal"
      role="dialog"
      tabindex="-1"
      aria-modal="true"
      aria-labelledby="settings-title"
      use:escapeToClose={cancel}
      onclick={(e) => e.stopPropagation()}
    >
      <header>
        <h2 id="settings-title">{t("settings-title")}</h2>
        <button
          class="close"
          type="button"
          aria-label={t("action-close")}
          onclick={cancel}
        >
          <Icon name="x" size={16} />
        </button>
      </header>

      {#if settings === null}
        <p class="loading">{t("settings-loading")}</p>
      {:else}
        <div class="body">
          <div class="tabs" role="tablist" aria-label={t("settings-title")}>
            {#each [["general", "settings-tab-general"], ["accessibility", "settings-tab-accessibility"], ["transfer", "settings-tab-transfer"], ["filters", "settings-tab-filters"], ["shell", "settings-tab-shell"], ["advanced", "settings-tab-advanced"], ["updater", "settings-tab-updater"], ["network", "settings-tab-network"], ["power", "settings-tab-power"], ["remotes", "settings-tab-remotes"], ["mobile", "settings-tab-mobile"], ["provenance", "provenance-settings-heading"], ["sanitize", "sanitize-heading"], ["plugins", "settings-tab-plugins"], ["server", "settings-tab-server"], ["schedules", "settings-tab-schedules"], ["queues", "settings-tab-queues"], ["favorites", "settings-tab-favorites"], ["profiles", "settings-tab-profiles"], ["bugreport", "settings-tab-bugreport"], ["collab", "settings-tab-collab"]] as const as [id, key] (id)}
              <button
                type="button"
                role="tab"
                aria-selected={activeTab === id}
                aria-controls={`tab-${id}`}
                class:active={activeTab === id}
                onclick={() => switchTab(id)}
              >
                {t(key)}
                {#if unsavedTabs.has(id)}
                  <span class="unsaved-dot" title={t("settings-unsaved-changes")} aria-label={t("settings-unsaved-changes")}
                    >•</span
                  >
                {/if}
              </button>
            {/each}
          </div>

          <div class="tabpanel">
            {#if activeTab === "general"}
              <label class="row">
                <span class="label">{t("settings-section-language")}</span>
                <select value={$locale.code} onchange={onLocaleChange}>
                  {#each orderedLocales as code (code)}
                    <option value={code}>{displayName(code)}</option>
                  {/each}
                </select>
              </label>

              <label class="row">
                <span class="label">{t("settings-section-theme")}</span>
                <select
                  bind:value={settings.general.theme}
                  onchange={preview}
                >
                  <option value="auto">{t("settings-theme-auto")}</option>
                  <option value="light">{t("settings-theme-light")}</option>
                  <option value="dark">{t("settings-theme-dark")}</option>
                </select>
              </label>

              <!-- Roadmap 17.5e — the family's interface sounds. -->
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.general.interfaceSounds}
                  onchange={preview}
                />
                <span class="label">{t("settings-interface-sounds")}</span>
              </label>
              <label class="row">
                <span class="label">{t("settings-interface-sounds-volume")}</span>
                <input
                  type="range"
                  min="0"
                  max="100"
                  step="5"
                  bind:value={settings.general.interfaceSoundsVolume}
                  onchange={preview}
                  disabled={settings.general.interfaceSounds === false}
                  aria-label={t("settings-interface-sounds-volume")}
                />
              </label>

              <!-- One job at a time (owner, 2026-11-17), TeraCopy's way: the
                   others wait, queued, in order. 0 runs every job at once. -->
              <label class="row">
                <span class="label">{t("settings-jobs-at-once")}</span>
                <input
                  type="number"
                  min="0"
                  max="16"
                  step="1"
                  bind:value={settings.general.jobsAtOnce}
                  onchange={preview}
                  data-testid="settings-jobs-at-once"
                />
              </label>
              <p class="hint">{t("settings-jobs-at-once-hint")}</p>

              <!-- FFM-M24 — this used to be a persisted preference with
                   nothing behind it. It now registers a real login item
                   through `autostart_set`, and reports the OS's own
                   state rather than the stored flag. -->
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  checked={autostartWanted ?? autostart?.enabled ?? settings.general.startWithOs}
                  disabled={autostart !== null && !autostart.supported}
                  onchange={onAutostartToggle}
                />
                <span class="label">{t("settings-autostart-label")}</span>
              </label>
              <p class="hint">{t("settings-autostart-description")}</p>
              {#if autostart !== null && !autostart.supported && autostart.reasonKey}
                <p class="hint warn" role="status">{t(autostart.reasonKey)}</p>
              {/if}
              {#if autostartError}
                <p class="hint warn" role="alert">{autostartError}</p>
              {/if}

              <!-- FFM-M21 — portable installs write beside the binary
                   and refuse the OS integrations that would outlive the
                   stick. Say so plainly instead of leaving the user to
                   wonder why toggles are disabled. -->
              {#if portable?.portable}
                <h4>{t("settings-portable-title")}</h4>
                <p class="hint">
                  {t("settings-portable-active", { path: portable.dataRoot })}
                </p>
                <p class="hint warn">
                  {t("settings-portable-keychain-warning")}
                </p>
              {/if}

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.general.singleInstance}
                  onchange={preview}
                />
                <span class="label">{t("settings-single-instance")}</span>
              </label>
              <p class="hint">{t("settings-applies-next-start")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.general.minimizeToTray}
                  onchange={preview}
                />
                <span class="label">{t("settings-minimize-to-tray")}</span>
              </label>

              <label class="row">
                <span class="label">{t("settings-error-display-mode")}</span>
                <select
                  bind:value={settings.general.errorDisplayMode}
                  onchange={preview}
                >
                  <option value="modal">{t("settings-error-display-modal")}</option>
                  <option value="drawer">{t("settings-error-display-drawer")}</option>
                </select>
              </label>
              <p class="hint">{t("settings-error-display-mode-hint")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.general.pasteShortcutEnabled}
                  onchange={preview}
                />
                <span class="label">{t("settings-paste-shortcut")}</span>
              </label>
              <label class="row">
                <span class="label">{t("settings-paste-shortcut-combo")}</span>
                <input
                  type="text"
                  bind:value={settings.general.pasteShortcut}
                  onchange={preview}
                  disabled={!settings.general.pasteShortcutEnabled}
                  placeholder="CmdOrCtrl+Shift+V"
                  spellcheck={false}
                />
              </label>
              <p class="hint">{t("settings-paste-shortcut-hint")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.general.clipboardWatcherEnabled}
                  onchange={preview}
                />
                <span class="label">{t("settings-clipboard-watcher")}</span>
              </label>
              <p class="hint">{t("settings-clipboard-watcher-hint")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.general.autoResumeInterrupted}
                  onchange={preview}
                />
                <span class="label">{t("settings-auto-resume")}</span>
              </label>
              <p class="hint">{t("settings-auto-resume-hint")}</p>

              <!-- Phase 45.6 — tray-pinned destinations. Each row
                   becomes a tray-menu item; clicking the menu item
                   stashes the destination as the active drop target
                   for the next file drop. -->
              <h4 class="subheading">{t("tray-target-section-title")}</h4>
              <p class="hint">{t("tray-target-section-hint")}</p>

              {#if pinsDraft.length === 0}
                <p class="hint empty">{t("tray-target-empty")}</p>
              {:else}
                <ul class="tray-pin-list">
                  {#each pinsDraft as row (row.label + "::" + row.path)}
                    <li class="tray-pin-row">
                      <span class="tray-pin-label">{row.label}</span>
                      <span class="tray-pin-path" title={row.path}>{row.path}</span>
                      <button
                        type="button"
                        class="tray-pin-remove"
                        onclick={() => onRemoveTrayPin(row)}
                        aria-label={t("tray-target-remove")}
                        title={t("tray-target-remove")}
                      >
                        ×
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}

              <div class="tray-pin-add">
                <input
                  type="text"
                  bind:value={trayPinLabel}
                  placeholder={t("tray-target-add-label")}
                  spellcheck={false}
                />
                <input
                  type="text"
                  bind:value={trayPinPath}
                  placeholder={t("tray-target-add-path")}
                  spellcheck={false}
                />
                <button
                  type="button"
                  onclick={onPickTrayPinPath}
                  class="tray-pin-pick"
                >
                  …
                </button>
                <button
                  type="button"
                  onclick={onAddTrayPin}
                  class="tray-pin-add-btn"
                >
                  {t("tray-target-add")}
                </button>
              </div>

              {#if settings.dnd}
                <h4 class="subheading">{t("settings-dnd-heading")}</h4>

                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.dnd.springLoadEnabled}
                    onchange={preview}
                  />
                  <span class="label">{t("settings-dnd-spring-load")}</span>
                </label>

                <label class="row">
                  <span class="label">{t("settings-dnd-spring-delay")}</span>
                  <input
                    type="number"
                    min="200"
                    max="2000"
                    step="50"
                    bind:value={settings.dnd.springLoadDelayMs}
                    onchange={preview}
                    disabled={!settings.dnd.springLoadEnabled}
                  />
                </label>

                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.dnd.showDragThumbnails}
                    onchange={preview}
                  />
                  <span class="label">{t("settings-dnd-thumbnails")}</span>
                </label>

                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.dnd.highlightInvalidTargets}
                    onchange={preview}
                  />
                  <span class="label">{t("settings-dnd-invalid-highlight")}</span>
                </label>
              {/if}
            {:else if activeTab === "accessibility" && settings.accessibility}
              <!-- Settings ▸ Accessibility (the owner, 2026-12-04): shown while
                   choosing like the theme, kept by Apply or OK, put back by
                   Cancel. The logic is the UI kit's (lib/accessibility.ts). -->
              <p class="hint">{t("settings-accessibility-hint")}</p>
              <label class="row">
                <span class="label">{t("settings-color-vision")}</span>
                <select bind:value={settings.accessibility.colorVision} onchange={preview} data-testid="settings-color-vision">
                  <option value="none">{t("settings-color-vision-none")}</option>
                  <option value="red-green">{t("settings-color-vision-red-green")}</option>
                  <option value="blue-yellow">{t("settings-color-vision-blue-yellow")}</option>
                  <option value="mono">{t("settings-color-vision-mono")}</option>
                </select>
              </label>
              <label class="row">
                <span class="label">{t("settings-contrast")}</span>
                <select bind:value={settings.accessibility.contrast} onchange={preview} data-testid="settings-contrast">
                  <option value="system">{t("settings-contrast-system")}</option>
                  <option value="normal">{t("settings-contrast-normal")}</option>
                  <option value="high">{t("settings-contrast-high")}</option>
                </select>
              </label>
              <label class="row">
                <span class="label">{t("settings-motion")}</span>
                <select bind:value={settings.accessibility.reduceMotion} onchange={preview} data-testid="settings-motion">
                  <option value="system">{t("settings-motion-system")}</option>
                  <option value="on">{t("settings-motion-on")}</option>
                  <option value="off">{t("settings-motion-off")}</option>
                </select>
              </label>
              <label class="row">
                <span class="label">{t("settings-text-size")}</span>
                <select bind:value={settings.accessibility.textSize} onchange={preview} data-testid="settings-text-size">
                  {#each TEXT_SCALES as scale (scale)}
                    <option value={Math.round(scale * 100)}>{Math.round(scale * 100)} %</option>
                  {/each}
                </select>
              </label>
            {:else if activeTab === "transfer"}
              <!-- FFM-M23 — verify re-hashes the *current* source, so a
                   file rewritten mid-read verifies green. This is the
                   only control that catches it. -->
              <label class="row">
                <span class="label">
                  {t("settings-source-stability-label")}
                </span>
                <select
                  bind:value={settings.transfer.sourceStability}
                  onchange={preview}
                >
                  <option value="off">
                    {t("settings-source-stability-off")}
                  </option>
                  <option value="warn">
                    {t("settings-source-stability-warn")}
                  </option>
                  <option value="recopy">
                    {t("settings-source-stability-recopy")}
                  </option>
                  <option value="fail">
                    {t("settings-source-stability-fail")}
                  </option>
                </select>
              </label>
              <p class="hint">{t("settings-source-stability-description")}</p>

              <label class="row">
                <span class="label">{t("settings-buffer-size")}</span>
                <select
                  value={String(settings.transfer.bufferSizeBytes)}
                  onchange={(e) => {
                    if (!settings) return;
                    const v = parseInt((e.currentTarget as HTMLSelectElement).value, 10);
                    settings = { ...settings, transfer: { ...settings.transfer, bufferSizeBytes: v } };
                    preview();
                  }}
                >
                  <option value="65536">64 KiB</option>
                  <option value="262144">256 KiB</option>
                  <option value="1048576">1 MiB</option>
                  <option value="4194304">4 MiB</option>
                  <option value="8388608">8 MiB</option>
                  <option value="16777216">16 MiB</option>
                </select>
              </label>

              <label class="row">
                <span class="label">{t("settings-verify")}</span>
                <select
                  bind:value={settings.transfer.verify}
                  onchange={preview}
                >
                  <option value="off">{t("settings-verify-off")}</option>
                  <option value="crc32">CRC32</option>
                  <option value="md5">MD5</option>
                  <option value="sha1">SHA-1</option>
                  <option value="sha256">SHA-256</option>
                  <option value="sha512">SHA-512</option>
                  <option value="xxhash3-64">xxHash3-64</option>
                  <option value="xxhash3-128">xxHash3-128</option>
                  <option value="blake3">BLAKE3</option>
                </select>
              </label>

              <label class="row">
                <span class="label">{t("settings-concurrency")}</span>
                <select
                  bind:value={settings.transfer.concurrency}
                  onchange={preview}
                >
                  <option value="auto">{t("settings-concurrency-auto")}</option>
                  {#each [1, 2, 4, 8, 12, 16] as n (n)}
                    <option value={`manual-${n}`}>{n}</option>
                  {/each}
                </select>
              </label>

              <label class="row">
                <span class="label">{t("settings-reflink")}</span>
                <select
                  bind:value={settings.transfer.reflink}
                  onchange={preview}
                >
                  <option value="prefer">{t("settings-reflink-prefer")}</option>
                  <option value="avoid">{t("settings-reflink-avoid")}</option>
                  <option value="disabled">{t("settings-reflink-disabled")}</option>
                </select>
              </label>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.transfer.fsyncOnClose}
                  onchange={preview}
                />
                <span class="label">{t("settings-fsync-on-close")}</span>
              </label>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.transfer.preserveTimestamps}
                  onchange={preview}
                />
                <span class="label">{t("settings-preserve-timestamps")}</span>
              </label>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.transfer.preservePermissions}
                  onchange={preview}
                />
                <span class="label">{t("settings-preserve-permissions")}</span>
              </label>

              <!-- Windows: a file's own access list (its DACL). Elsewhere the
                   POSIX ACL switch under security metadata does this. -->
              {#if onWindows}
                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.transfer.preserveAcls}
                    onchange={preview}
                  />
                  <span class="label">{t("settings-preserve-acls")}</span>
                </label>
              {/if}

              <label class="row check" title={t("settings-preserve-sparseness-hint")}>
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.transfer.preserveSparseness}
                  onchange={preview}
                />
                <span class="label">{t("settings-preserve-sparseness")}</span>
              </label>

              <label class="row check" title={t("settings-force-parallel-chunks-hint")}>
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.transfer.forceParallelChunks}
                  onchange={preview}
                />
                <span class="label">{t("settings-force-parallel-chunks")}</span>
              </label>

              <!-- Phase 24 — Security-metadata subsection (5 toggles) -->
              <div class="meta-subsection">
                <label
                  class="row check"
                  title={t("settings-preserve-security-metadata-hint")}
                >
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.transfer.preserveSecurityMetadata}
                    onchange={preview}
                  />
                  <span class="label section-header"
                    >{t("settings-preserve-security-metadata")}</span
                  >
                </label>

                {#if settings.transfer.preserveSecurityMetadata}
                  <label
                    class="row check"
                    title={t("settings-preserve-motw-hint")}
                  >
                    <input
                      type="checkbox"
                    class="hw-switch"
                    role="switch"
                      bind:checked={settings.transfer.preserveMotw}
                      onchange={preview}
                    />
                    <span class="label">
                      {t("settings-preserve-motw")}
                      <span class="motw-warning" aria-hidden="true">⚠</span>
                    </span>
                  </label>

                  <label
                    class="row check"
                    title={t("settings-preserve-posix-acls-hint")}
                  >
                    <input
                      type="checkbox"
                    class="hw-switch"
                    role="switch"
                      bind:checked={settings.transfer.preservePosixAcls}
                      onchange={preview}
                    />
                    <span class="label">{t("settings-preserve-posix-acls")}</span>
                  </label>

                  <label
                    class="row check"
                    title={t("settings-preserve-selinux-hint")}
                  >
                    <input
                      type="checkbox"
                    class="hw-switch"
                    role="switch"
                      bind:checked={settings.transfer.preserveSelinuxContexts}
                      onchange={preview}
                    />
                    <span class="label">{t("settings-preserve-selinux")}</span>
                  </label>

                  <label
                    class="row check"
                    title={t("settings-preserve-resource-forks-hint")}
                  >
                    <input
                      type="checkbox"
                    class="hw-switch"
                    role="switch"
                      bind:checked={settings.transfer.preserveResourceForks}
                      onchange={preview}
                    />
                    <span class="label"
                      >{t("settings-preserve-resource-forks")}</span
                    >
                  </label>

                  <label class="row check">
                    <input
                      type="checkbox"
                    class="hw-switch"
                    role="switch"
                      bind:checked={settings.transfer.appledoubleFallback}
                      onchange={preview}
                    />
                    <span class="label">
                      {t("settings-appledouble-fallback")}
                    </span>
                  </label>
                {/if}
              </div>

              <!-- A destination too long for Windows (owner, 2026-11-21): kept
                   long, its file name shortened, or skipped; and Windows' own
                   long paths, for every other program. -->
              {#if onWindows && settings.pathTranslation}
                <label class="row">
                  <span class="label">{t("settings-long-paths")}</span>
                  <select
                    bind:value={settings.pathTranslation.longPathStrategy}
                    onchange={preview}
                    data-testid="settings-long-paths"
                  >
                    <option value="win32-long-path">{t("settings-long-paths-keep")}</option>
                    <option value="truncate">{t("settings-long-paths-shorten")}</option>
                    <option value="reject">{t("settings-long-paths-skip")}</option>
                  </select>
                </label>
                <p class="hint">{t("settings-long-paths-hint")}</p>
                {#if longPaths?.supported}
                  <div class="row">
                    <span class="label">{t("settings-windows-long-paths")}</span>
                    <span class="hint" data-testid="settings-windows-long-paths-state">
                      {t(longPaths.enabled ? "settings-windows-long-paths-on" : "settings-windows-long-paths-off")}
                    </span>
                    {#if !longPaths.enabled}
                      <button
                        type="button"
                        onclick={enableLongPaths}
                        disabled={longPathsBusy}
                        data-testid="settings-windows-long-paths"
                      >
                        {t("settings-windows-long-paths-turn-on")}
                      </button>
                    {/if}
                  </div>
                  <p class="hint">{t("settings-windows-long-paths-hint")}</p>
                {/if}
              {/if}

              <label class="row">
                <span class="label">{t("settings-on-locked")}</span>
                <select
                  bind:value={settings.transfer.onLocked}
                  onchange={preview}
                >
                  <option value="ask">{t("settings-on-locked-ask")}</option>
                  <option value="retry">{t("settings-on-locked-retry")}</option>
                  <option value="skip">{t("settings-on-locked-skip")}</option>
                  <option value="snapshot">{t("settings-on-locked-snapshot")}</option>
                </select>
              </label>
              <p class="hint">{t("settings-on-locked-hint")}</p>

              <ConflictProfilesSection />

              <h4 class="subheading">{t("settings-crypt-heading")}</h4>
              <p class="hint">{t("settings-crypt-hint")}</p>
              {#if cryptStatus}
                <p class="hint" role="status" data-testid="crypt-status">
                  {cryptStatus.encryptionActive
                    ? t("settings-crypt-status-encrypting", { count: cryptStatus.recipientKinds.length, kinds: [...new Set(cryptStatus.recipientKinds)].join(", ") })
                    : t("settings-crypt-status-not-encrypting")}
                  {cryptStatus.compressionActive
                    ? t("settings-crypt-status-compressing", { level: cryptStatus.effectiveLevel, skipped: cryptStatus.denyExtensionCount })
                    : t("settings-crypt-status-not-compressing")}
                </p>
              {/if}

              {#if settings.crypt}
                <label class="row">
                  <span class="label">{t("settings-crypt-encryption-mode")}</span>
                  <select
                    bind:value={settings.crypt.encryptionMode}
                    onchange={preview}
                  >
                    <option value="off">{t("settings-crypt-encryption-off")}</option>
                    <option value="passphrase">{t("settings-crypt-encryption-passphrase")}</option>
                    <option value="recipients">{t("settings-crypt-encryption-recipients")}</option>
                  </select>
                </label>
                <p class="hint">{t("settings-crypt-encryption-hint")}</p>

                <label class="row">
                  <span class="label">{t("settings-crypt-recipients-file")}</span>
                  <input
                    type="text"
                    bind:value={settings.crypt.recipientsFile}
                    placeholder={t("settings-crypt-recipients-file-placeholder")}
                    disabled={settings.crypt.encryptionMode !== "recipients"}
                    onchange={preview}
                  />
                </label>

                <label class="row">
                  <span class="label">{t("settings-crypt-compression-mode")}</span>
                  <select
                    bind:value={settings.crypt.compressionMode}
                    onchange={preview}
                  >
                    <option value="off">{t("settings-crypt-compression-off")}</option>
                    <option value="always">{t("settings-crypt-compression-always")}</option>
                    <option value="smart">{t("settings-crypt-compression-smart")}</option>
                  </select>
                </label>
                <p class="hint">{t("settings-crypt-compression-hint")}</p>

                <label class="row">
                  <span class="label">{t("settings-crypt-compression-level")}</span>
                  <input
                    type="number"
                    min="1"
                    max="22"
                    bind:value={settings.crypt.compressionLevel}
                    disabled={settings.crypt.compressionMode === "off"}
                    onchange={preview}
                  />
                </label>
                <p class="hint">{t("settings-crypt-compression-level-hint")}</p>
              {/if}

              <!-- The safety nets (moved here from the Secure delete tab, removed on the owner's word, 2026-11-18). -->
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.safety.confirmTrashDelete}
                  onchange={preview}
                />
                <span class="label">{t("settings-safety-confirm-trash")}</span>
              </label>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.safety.moveSourceToTrash}
                  onchange={preview}
                />
                <span class="label">{t("settings-safety-move-to-trash")}</span>
              </label>
              <p class="hint">{t("settings-safety-move-to-trash-hint")}</p>
            {:else if activeTab === "filters"}
              <p class="hint">{t("settings-filters-hint")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.filters.enabled}
                  onchange={preview}
                />
                <span class="label">{t("settings-filters-enabled")}</span>
              </label>

              <label class="row stacked">
                <span class="label">{t("settings-filters-include-globs")}</span>
                <textarea
                  rows="3"
                  placeholder={t("settings-filters-include-globs-placeholder")}
                  value={settings.filters.includeGlobs.join("\n")}
                  onchange={(e) => {
                    if (!settings) return;
                    const lines = (e.currentTarget as HTMLTextAreaElement).value
                      .split(/\r?\n/)
                      .map((s) => s.trim())
                      .filter(Boolean);
                    settings = { ...settings, filters: { ...settings.filters, includeGlobs: lines } };
                    preview();
                  }}
                ></textarea>
              </label>
              <p class="hint">{t("settings-filters-include-globs-hint")}</p>

              <label class="row stacked">
                <span class="label">{t("settings-filters-exclude-globs")}</span>
                <textarea
                  rows="3"
                  placeholder={t("settings-filters-exclude-globs-placeholder")}
                  value={settings.filters.excludeGlobs.join("\n")}
                  onchange={(e) => {
                    if (!settings) return;
                    const lines = (e.currentTarget as HTMLTextAreaElement).value
                      .split(/\r?\n/)
                      .map((s) => s.trim())
                      .filter(Boolean);
                    settings = { ...settings, filters: { ...settings.filters, excludeGlobs: lines } };
                    preview();
                  }}
                ></textarea>
              </label>
              <p class="hint">{t("settings-filters-exclude-globs-hint")}</p>

              <div class="row">
                <span class="label">{t("settings-filters-size-range")}</span>
              </div>
              <label class="row">
                <span class="label">{t("settings-filters-min-size-bytes")}</span>
                <input
                  type="number"
                  min="0"
                  value={settings.filters.minSizeBytes ?? ""}
                  onchange={(e) => {
                    if (!settings) return;
                    const v = (e.currentTarget as HTMLInputElement).value.trim();
                    const n = v === "" ? null : Math.max(0, parseInt(v, 10) || 0);
                    settings = { ...settings, filters: { ...settings.filters, minSizeBytes: n } };
                    preview();
                  }}
                />
              </label>
              <label class="row">
                <span class="label">{t("settings-filters-max-size-bytes")}</span>
                <input
                  type="number"
                  min="0"
                  value={settings.filters.maxSizeBytes ?? ""}
                  onchange={(e) => {
                    if (!settings) return;
                    const v = (e.currentTarget as HTMLInputElement).value.trim();
                    const n = v === "" ? null : Math.max(0, parseInt(v, 10) || 0);
                    settings = { ...settings, filters: { ...settings.filters, maxSizeBytes: n } };
                    preview();
                  }}
                />
              </label>

              <div class="row">
                <span class="label">{t("settings-filters-date-range")}</span>
              </div>
              <label class="row">
                <span class="label">{t("settings-filters-min-mtime")}</span>
                <input
                  type="date"
                  value={secsToDateInput(settings.filters.minMtimeUnixSecs)}
                  onchange={(e) => {
                    if (!settings) return;
                    const secs = dateInputToSecs((e.currentTarget as HTMLInputElement).value);
                    settings = { ...settings, filters: { ...settings.filters, minMtimeUnixSecs: secs } };
                    preview();
                  }}
                />
              </label>
              <label class="row">
                <span class="label">{t("settings-filters-max-mtime")}</span>
                <input
                  type="date"
                  value={secsToDateInput(settings.filters.maxMtimeUnixSecs)}
                  onchange={(e) => {
                    if (!settings) return;
                    const secs = dateInputToSecs((e.currentTarget as HTMLInputElement).value);
                    settings = { ...settings, filters: { ...settings.filters, maxMtimeUnixSecs: secs } };
                    preview();
                  }}
                />
              </label>

              <div class="row">
                <span class="label">{t("settings-filters-attributes")}</span>
              </div>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.filters.skipHidden}
                  onchange={preview}
                />
                <span class="label">{t("settings-filters-skip-hidden")}</span>
              </label>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.filters.skipSystem}
                  onchange={preview}
                />
                <span class="label">{t("settings-filters-skip-system")}</span>
              </label>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.filters.skipReadonly}
                  onchange={preview}
                />
                <span class="label">{t("settings-filters-skip-readonly")}</span>
              </label>
            {:else if activeTab === "shell"}
              <h4 class="group">{t("settings-shell-integration")}</h4>
              {#if onWindows}
                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    checked={settings.shell.pasteEngine !== "windows"}
                    onchange={(e) => setRegistered(e.currentTarget.checked)}
                    data-testid="settings-register-copy-handler"
                  />
                  <span class="label">{t("settings-register-copy-handler")}</span>
                </label>
                <p class="hint">{t("settings-register-copy-handler-hint")}</p>
                <div class="nested">
                  <label class="row check">
                    <input
                      type="checkbox"
                    class="hw-switch"
                    role="switch"
                      checked={settings.shell.pasteEngine === "freally"}
                      disabled={settings.shell.pasteEngine === "windows"}
                      onchange={(e) => setDefaultHandler(e.currentTarget.checked)}
                      data-testid="settings-default-copy-handler"
                    />
                    <span class="label">{t("settings-default-copy-handler")}</span>
                  </label>
                  <div class="nested">
                    <label class="row check">
                      <input
                        type="checkbox"
                    class="hw-switch"
                    role="switch"
                        bind:checked={settings.shell.copyHandlerScrollLock}
                        disabled={settings.shell.pasteEngine !== "freally"}
                        onchange={preview}
                        data-testid="settings-copy-handler-scroll-lock"
                      />
                      <span class="label">{t("settings-copy-handler-scroll-lock")}</span>
                    </label>
                  </div>
                </div>
              {:else}
                <label class="row">
                  <span class="label">{t("settings-paste-engine")}</span>
                  <select bind:value={settings.shell.pasteEngine} onchange={preview}>
                    <option value="freally">{t("settings-paste-engine-freally")}</option>
                    <option value="ask">{t("settings-paste-engine-ask")}</option>
                    <option value="windows">{t(systemCopyKeys().name)}</option>
                  </select>
                </label>
                <p class="hint">{t("settings-paste-engine-hint")}</p>
              {/if}

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.shell.contextMenuEnabled}
                  onchange={preview}
                />
                <span class="label">{t("settings-context-menu")}</span>
              </label>
              <p class="hint">{t("settings-context-menu-hint")}</p>
              {#if shellPackage?.supported}
                <div class="nested">
                  <div class="row">
                    <span class="label">{t("settings-win11-menu")}</span>
                    <span class="hint" data-testid="settings-win11-menu-state">
                      {t(shellPackage.installed ? "settings-win11-menu-on" : "settings-win11-menu-off")}
                    </span>
                    <button
                      type="button"
                      onclick={toggleShellPackage}
                      disabled={shellPackageBusy}
                      data-testid="settings-win11-menu"
                    >
                      {t(shellPackage.installed ? "settings-win11-menu-remove" : "settings-win11-menu-add")}
                    </button>
                  </div>
                  <p class="hint">{t("settings-win11-menu-hint")}</p>
                </div>
              {/if}

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.shell.notifyOnCompletion}
                  onchange={preview}
                />
                <span class="label">{t("settings-notify-completion")}</span>
              </label>
            {:else if activeTab === "advanced"}
              <label class="row">
                <span class="label">{t("settings-log-level")}</span>
                <select
                  bind:value={settings.advanced.logLevel}
                  onchange={preview}
                >
                  <option value="off">{t("settings-log-off")}</option>
                  <option value="error">Error</option>
                  <option value="warn">Warn</option>
                  <option value="info">Info</option>
                  <option value="debug">Debug</option>
                  <option value="trace">Trace</option>
                </select>
              </label>
              <p class="hint">{t("settings-applies-next-start")}</p>

              <div class="row">
                <span class="label">{t("settings-telemetry")}</span>
                <span class="muted">{t("settings-telemetry-never")}</span>
              </div>

              <label class="row">
                <span class="label">{t("settings-error-policy")}</span>
                <select
                  value={errorPolicyKind(settings.advanced.errorPolicy)}
                  onchange={(e) => setErrorPolicy((e.currentTarget as HTMLSelectElement).value)}
                >
                  <option value="ask">{t("settings-error-policy-ask")}</option>
                  <option value="skip">{t("settings-error-policy-skip")}</option>
                  <option value="retryN">{t("settings-error-policy-retry")}</option>
                  <option value="abort">{t("settings-error-policy-abort")}</option>
                </select>
              </label>

              <label class="row">
                <span class="label">{t("settings-history-retention")}</span>
                <input
                  type="number"
                  min="0"
                  max="3650"
                  bind:value={settings.advanced.historyRetentionDays}
                  onchange={preview}
                />
              </label>
              <p class="hint">{t("settings-history-retention-hint")}</p>

              <div class="row">
                <span class="label">{t("settings-database-path")}</span>
                <span class="muted">
                  {settings.advanced.databasePath ?? t("settings-database-path-default")}
                </span>
              </div>

              <h4 class="subheading">{t("settings-mount-heading")}</h4>
              <p class="hint">{t("settings-mount-hint")}</p>

              {#if settings.mount}
                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.mount.mountOnLaunch}
                    onchange={preview}
                  />
                  <span class="label">{t("settings-mount-on-launch")}</span>
                </label>

                <label class="row">
                  <span class="label">{t("settings-mount-on-launch-path")}</span>
                  <input
                    type="text"
                    bind:value={settings.mount.mountOnLaunchPath}
                    placeholder={t("settings-mount-on-launch-path-placeholder")}
                    disabled={!settings.mount.mountOnLaunch}
                    onchange={preview}
                  />
                </label>
              {/if}

              <h4 class="subheading">{t("settings-audit-heading")}</h4>
              <p class="hint">{t("settings-audit-hint")}</p>

              {#if settings.audit}
                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    bind:checked={settings.audit.enabled}
                    onchange={preview}
                  />
                  <span class="label">{t("settings-audit-enable")}</span>
                </label>

                <label class="row">
                  <span class="label">{t("settings-audit-format")}</span>
                  <select
                    bind:value={settings.audit.format}
                    disabled={!settings.audit.enabled}
                    onchange={preview}
                  >
                    <option value="json-lines">{t("settings-audit-format-json-lines")}</option>
                    <option value="csv">{t("settings-audit-format-csv")}</option>
                    <option value="syslog">{t("settings-audit-format-syslog")}</option>
                    <option value="cef">{t("settings-audit-format-cef")}</option>
                    <option value="leef">{t("settings-audit-format-leef")}</option>
                  </select>
                </label>

                <label class="row">
                  <span class="label">{t("settings-audit-file-path")}</span>
                  <input
                    type="text"
                    bind:value={settings.audit.filePath}
                    placeholder={t("settings-audit-file-path-placeholder")}
                    disabled={!settings.audit.enabled}
                    onchange={preview}
                  />
                </label>

                <label class="row">
                  <span class="label">{t("settings-audit-max-size")}</span>
                  <input
                    type="number"
                    min="0"
                    step="1048576"
                    bind:value={settings.audit.maxSizeBytes}
                    disabled={!settings.audit.enabled}
                    onchange={preview}
                  />
                </label>

                <label class="row check">
                  <input
                    type="checkbox"
                    class="hw-switch"
                    role="switch"
                    checked={settings.audit.worm === "on"}
                    disabled={!settings.audit.enabled}
                    onchange={(e) => {
                      if (settings && settings.audit) {
                        settings.audit.worm = (e.currentTarget as HTMLInputElement).checked
                          ? "on"
                          : "off";
                        preview();
                      }
                    }}
                  />
                  <span class="label">{t("settings-audit-worm")}</span>
                </label>
                <p class="hint">{t("settings-audit-worm-hint")}</p>

                <div class="row end">
                  <button
                    type="button"
                    class="secondary"
                    disabled={!settings.audit.enabled}
                    onclick={onAuditTestWrite}
                  >
                    {t("settings-audit-test-write")}
                  </button>
                  <button
                    type="button"
                    class="secondary"
                    disabled={!settings.audit.enabled}
                    onclick={onAuditVerifyChain}
                  >
                    {t("settings-audit-verify-chain")}
                  </button>
                  <button type="button" class="secondary" onclick={onAuditVerifyFile}>
                    {t("settings-audit-verify-file")}
                  </button>
                </div>
                {#if auditStatus?.enabled}
                  <p class="hint" class:warn={!auditStatus.sinkActive} role="status" data-testid="audit-status">
                    {auditStatus.sinkActive
                      ? t("settings-audit-status-writing", { path: auditStatus.path, bytes: formatBytes(auditStatus.bytesWritten) })
                      : t("settings-audit-status-closed")}
                  </p>
                {/if}
              {/if}

              <div class="row end">
                <button class="danger" type="button" onclick={onResetAll} disabled={busy}>
                  {t("settings-reset-all")}
                </button>
              </div>
            {:else if activeTab === "updater"}
              <p class="hint">{t("settings-updater-hint")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.updater.autoCheck}
                  onchange={preview}
                />
                <span class="label">{t("settings-updater-auto-check")}</span>
              </label>

              <label class="row">
                <span class="label">{t("settings-updater-channel")}</span>
                <select
                  bind:value={settings.updater.channel}
                  onchange={preview}
                >
                  <option value="stable">{t("settings-updater-channel-stable")}</option>
                  <option value="beta">{t("settings-updater-channel-beta")}</option>
                </select>
              </label>

              <div class="row">
                <span class="label">{t("settings-updater-last-check")}</span>
                <span class="muted">
                  {formatLastCheckLabel(settings.updater.lastCheckUnixSecs)}
                </span>
              </div>

              <div class="row end">
                <button
                  type="button"
                  class="secondary"
                  onclick={onCheckForUpdatesNow}
                  disabled={checking}
                >
                  {checking
                    ? t("settings-updater-checking")
                    : t("settings-updater-check-now")}
                </button>
              </div>

              {#if lastCheck && lastCheck.availableVersion}
                <div class="row update-summary" data-tone={lastCheck.isNewer ? "available" : "up-to-date"}>
                  {#if lastCheck.isNewer}
                    <span class="label">
                      {t("settings-updater-available")} —
                      <strong>{lastCheck.availableVersion}</strong>
                    </span>
                  {:else}
                    <span class="label">{t("settings-updater-up-to-date")}</span>
                  {/if}
                </div>
                {#if lastCheck.notes}
                  <!-- Segments, not `{@html}`: the notes are remote
                       text, and rendering each piece through ordinary
                       interpolation means no markup can come out of
                       them at all. -->
                  <p class="hint notes">
                    {#each parseReleaseNotes(lastCheck.notes) as seg}
                      {#if seg.kind === "link"}
                        <button
                          type="button"
                          class="linkish"
                          title={seg.href}
                          onclick={() => openReleaseLink(seg.href)}
                        >{seg.href}</button>
                      {:else}{seg.value}{/if}
                    {/each}
                  </p>
                {/if}
                {#if lastCheck.isNewer}
                  <div class="row end">
                    <button
                      type="button"
                      class="tiny"
                      onclick={onDismissAvailable}
                    >
                      {t("settings-updater-dismiss")}
                    </button>
                  </div>
                {/if}
              {/if}

              {#if settings.updater.dismissedVersion}
                <p class="hint">
                  {t("settings-updater-dismissed")}:
                  <strong>{settings.updater.dismissedVersion}</strong>
                </p>
              {/if}
            {:else if activeTab === "network"}
              <p class="hint">{t("settings-network-hint")}</p>

              <label class="row">
                <span class="label">{t("settings-network-mode")}</span>
                <select
                  bind:value={settings.network.mode}
                  onchange={preview}
                >
                  <option value="off">{t("settings-network-mode-off")}</option>
                  <option value="fixed">{t("settings-network-mode-fixed")}</option>
                  <option value="schedule">{t("settings-network-mode-schedule")}</option>
                </select>
              </label>

              {#if settings.network.mode === "fixed"}
                <label class="row">
                  <span class="label">{t("settings-network-cap-mbps")}</span>
                  <input
                    type="number"
                    min="0"
                    step="1"
                    value={Math.round(
                      settings.network.fixedBytesPerSecond / (1024 * 1024),
                    )}
                    onchange={(e) => {
                      if (!settings) return;
                      const mb = parseInt(
                        (e.currentTarget as HTMLInputElement).value,
                        10,
                      );
                      const bps = Number.isFinite(mb) && mb > 0
                        ? mb * 1024 * 1024
                        : 0;
                      settings = {
                        ...settings,
                        network: { ...settings.network, fixedBytesPerSecond: bps },
                      };
                      preview();
                    }}
                  />
                </label>
              {/if}

              {#if settings.network.mode === "schedule"}
                <label class="row stacked">
                  <span class="label">{t("settings-network-schedule")}</span>
                  <textarea
                    rows="3"
                    spellcheck={false}
                    placeholder="08:00,512k 12:00,off 13:00,512k 18:00,10M Sat-Sun,unlimited"
                    bind:value={settings.network.scheduleSpec}
                    onchange={preview}
                  ></textarea>
                </label>
                <p class="hint">{t("settings-network-schedule-hint")}</p>
                {#if scheduleCheck}
                  <p class="hint" class:warn={!scheduleCheck.ok} role="status" data-testid="schedule-check">{scheduleCheck.text}</p>
                {/if}
              {/if}

              <p class="section-header">{t("settings-network-auto-header")}</p>

              {#each [["autoOnMetered", "settings-network-auto-metered"], ["autoOnBattery", "settings-network-auto-battery"], ["autoOnCellular", "settings-network-auto-cellular"]] as const as [field, key] (field)}
                <label class="row">
                  <span class="label">{t(key)}</span>
                  <select
                    value={settings.network[field].kind}
                    onchange={(e) => {
                      if (!settings) return;
                      const kind = (e.currentTarget as HTMLSelectElement).value as
                        | "unchanged"
                        | "pause"
                        | "cap";
                      const next = kind === "cap"
                        ? { kind: "cap" as const, value: 1024 * 1024 }
                        : { kind } as { kind: "unchanged" | "pause" };
                      settings = {
                        ...settings,
                        network: { ...settings.network, [field]: next },
                      };
                      preview();
                    }}
                  >
                    <option value="unchanged">{t("settings-network-auto-unchanged")}</option>
                    <option value="pause">{t("settings-network-auto-pause")}</option>
                    <option value="cap">{t("settings-network-auto-cap")}</option>
                  </select>
                </label>
              {/each}
            {:else if activeTab === "collab"}
              <p class="hint">{t("collab-intro")}</p>
              <p class="hint">{t("collab-forward-only")}</p>

              <h4>{t("collab-members")}</h4>
              {#if !collab || collab.members.length === 0}
                <p>{t("collab-none")}</p>
              {:else}
                <ul class="collab-members">
                  {#each collab.members as m (m.label)}
                    <li>
                      <span class="member-label">{m.label}</span>
                      <code title={m.recipient}>{m.recipient}</code>
                      <button type="button" onclick={() => void collabRemove(m.label)}>
                        {t("collab-remove")}
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
              {#if collab && collab.revoked.length > 0}
                <p class="hint">{t("collab-revoked")}: {collab.revoked.join(", ")}</p>
              {/if}

              <label>
                {t("collab-label")}
                <input bind:value={collabLabel} />
              </label>
              <label>
                {t("collab-recipient")}
                <input bind:value={collabRecipient} />
              </label>
              <button type="button" onclick={() => void collabAdd()}>
                {t("collab-add")}
              </button>
              <button type="button" onclick={() => void collabGenerate()}>
                {t("collab-generate")}
              </button>
              {#if collabNewSecret}
                <p class="hint">{t("collab-identity-once")}</p>
                <pre class="collab-secret">{collabNewSecret}</pre>
              {/if}

              <h4>{t("collab-files-heading")}</h4>
              <p class="hint">{t("collab-files-hint")}</p>
              <button type="button" disabled={!collab || collab.members.length === 0} onclick={() => void collabEncryptFile()}>
                {t("collab-encrypt-file")}
              </button>
              <label>
                {t("collab-your-secret")}
                <input type="password" autocomplete="off" bind:value={collabSecret} />
              </label>
              <button type="button" disabled={!collabSecret.trim()} onclick={() => void collabDecryptFile()}>
                {t("collab-decrypt-file")}
              </button>

              <h4>{t("merge-heading")}</h4>
              <p class="hint">{t("merge-ffmpeg-hint")}</p>
              <label class="row check">
                <input type="checkbox" class="hw-switch" role="switch" bind:checked={ffmpegEnabled} />
                <span class="label">{t("merge-ffmpeg-enable")}</span>
              </label>
              <label>
                {t("merge-ffmpeg-path")}
                <input bind:value={ffmpegPath} />
              </label>
              <p class="hint">
                {ffmpeg?.available
                  ? `${t("merge-ffmpeg-found")}: ${ffmpeg.version ?? ""}`
                  : t("merge-ffmpeg-missing")}
              </p>

              <h4>{t("collab-sas-label")}</h4>
              <p class="hint">{t("collab-sas-hint")}</p>
              <label>
                A
                <input bind:value={sasLeft} />
              </label>
              <label>
                B
                <input bind:value={sasRight} />
              </label>
              <button type="button" onclick={() => void collabComputeSas()}>
                {t("collab-sas-label")}
              </button>
              {#if sasCode}
                <pre class="collab-sas">{sasCode}</pre>
              {/if}
            {:else if activeTab === "bugreport"}
              <p class="hint">{t("bugreport-intro")}</p>

              {#if bugCtx?.pendingCrash}
                <p class="hint">{t("bugreport-pending")}</p>
              {/if}

              <label class="row stacked">
                <span class="label">{t("bugreport-description-label")}</span>
                <textarea rows="5" bind:value={bugDescription}></textarea>
              </label>

              {#if bugCtx?.pendingCrash}
                <label class="row check">
                  <input type="checkbox" class="hw-switch" role="switch" bind:checked={bugIncludeCrash} />
                  <span class="label">{t("bugreport-include-crash")}</span>
                </label>
              {/if}

              <button type="button" onclick={() => void refreshBugPreview()}>
                {t("bugreport-preview-label")}
              </button>
              {#if bugPreview}
                <pre class="bug-preview">{bugPreview}</pre>
              {/if}

              <div class="row">
                <button type="button" onclick={() => void sendBug("github")}>
                  {t("bugreport-send-github")}
                </button>
                <button type="button" onclick={() => void sendBug("gmail")}>
                  {t("bugreport-send-gmail")}
                </button>
                <button type="button" onclick={() => void sendBug("email")}>
                  {t("bugreport-send-email")}
                </button>
              </div>
              {#if bugPictured}
                <p class="hint">{t("bugreport-picture-ready")}</p>
              {/if}

              {#if bugCtx?.pendingCrash}
                <button type="button" onclick={() => void dismissCrash()}>
                  {t("bugreport-dismiss-crash")}
                </button>
              {/if}
              {#if bugCtx?.canSimulate}
                <button type="button" onclick={() => void simulateCrash()}>
                  {t("bugreport-simulate")}
                </button>
              {/if}
            {:else if activeTab === "power"}
              <p class="hint">{t("settings-power-hint")}</p>

              <label class="row check">
                <input
                  type="checkbox"
                  class="hw-switch"
                  role="switch"
                  bind:checked={settings.power.enabled}
                  onchange={preview}
                />
                <span class="label">{t("settings-power-enabled")}</span>
              </label>

              <!-- FFM-M05 — inhibit sleep while jobs run. -->
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.power.keepAwakeDuringJobs}
                  onchange={preview}
                />
                <span class="label">{t("settings-power-keep-awake")}</span>
              </label>
              <p class="hint">{t("settings-power-keep-awake-hint")}</p>

              {#each [["battery", "settings-power-battery"], ["metered", "settings-power-metered"], ["cellular", "settings-power-cellular"], ["presentation", "settings-power-presentation"], ["fullscreen", "settings-power-fullscreen"]] as const as [field, key] (field)}
                <label class="row">
                  <span class="label">{t(key)}</span>
                  <select
                    value={settings.power[field].kind}
                    disabled={!settings.power.enabled}
                    onchange={(e) => {
                      if (!settings) return;
                      const kind = (e.currentTarget as HTMLSelectElement).value as
                        | "continue"
                        | "pause";
                      settings = {
                        ...settings,
                        power: { ...settings.power, [field]: { kind } },
                      };
                      preview();
                    }}
                  >
                    <option value="continue">{t("settings-power-continue")}</option>
                    <option value="pause">{t("settings-power-pause")}</option>
                  </select>
                </label>
              {/each}

              <label class="row">
                <span class="label">{t("settings-power-thermal")}</span>
                <select
                  value={settings.power.thermal.kind}
                  disabled={!settings.power.enabled}
                  onchange={(e) => {
                    if (!settings) return;
                    const kind = (e.currentTarget as HTMLSelectElement).value as
                      | "continue"
                      | "pause";
                    settings = {
                      ...settings,
                      power: { ...settings.power, thermal: { kind } },
                    };
                    preview();
                  }}
                >
                  <option value="continue">{t("settings-power-continue")}</option>
                  <option value="pause">{t("settings-power-pause")}</option>
                </select>
              </label>
            {:else if activeTab === "remotes"}
              <RemotesTab />
            {:else if activeTab === "mobile"}
              <MobilePanel
                bind:settings
                save={preview}
                commit={async () => {
                  await saveGroup("mobile");
                }}
              />
            {:else if activeTab === "provenance"}
              <ProvenanceTab bind:settings save={preview} />
            {:else if activeTab === "sanitize"}
              <SanitizeTab />
            {:else if activeTab === "plugins"}
              <PluginsTab />
            {:else if activeTab === "server"}
              <p class="hint">{t("server-hint")}</p>

              <h4 class="subheading">{t("server-protocols")}</h4>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.server.webdav}
                  onchange={preview}
                />
                <span class="label">WebDAV</span>
              </label>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.server.http}
                  onchange={preview}
                />
                <span class="label">HTTP</span>
              </label>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.server.s3}
                  onchange={preview}
                />
                <span class="label">S3</span>
              </label>
              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.server.sftp}
                  onchange={preview}
                />
                <span class="label">SFTP</span>
              </label>

              <label class="row">
                <span class="label">{t("server-bind-addr")}</span>
                <input
                  type="text"
                  bind:value={settings.server.bindAddr}
                  onchange={preview}
                  placeholder="127.0.0.1:8080"
                  spellcheck={false}
                />
              </label>

              <label class="row">
                <span class="label">{t("server-root")}</span>
                <input
                  type="text"
                  bind:value={settings.server.root}
                  onchange={preview}
                  placeholder="."
                  spellcheck={false}
                />
                <button type="button" class="secondary" onclick={onPickServerRoot}>
                  …
                </button>
              </label>

              <label class="row check">
                <input
                  type="checkbox"
                    class="hw-switch"
                    role="switch"
                  bind:checked={settings.server.readonly}
                  onchange={preview}
                />
                <span class="label">{t("server-readonly")}</span>
              </label>

              <label class="row">
                <span class="label">{t("server-auth-mode")}</span>
                <select
                  bind:value={settings.server.auth.mode}
                  onchange={preview}
                >
                  <option value="none">{t("server-auth-none")}</option>
                  <option value="bearer">{t("server-auth-bearer")}</option>
                  <option value="basic">{t("server-auth-basic")}</option>
                </select>
              </label>

              {#if settings.server.auth.mode === "bearer"}
                <label class="row">
                  <span class="label">{t("server-auth-token")}</span>
                  <input
                    type="password"
                    bind:value={settings.server.auth.token}
                    onchange={preview}
                    spellcheck={false}
                  />
                </label>
              {:else if settings.server.auth.mode === "basic"}
                <label class="row">
                  <span class="label">{t("server-auth-user")}</span>
                  <input
                    type="text"
                    bind:value={settings.server.auth.user}
                    onchange={preview}
                    spellcheck={false}
                  />
                </label>
                <label class="row">
                  <span class="label">{t("server-auth-password")}</span>
                  <input
                    type="password"
                    bind:value={settings.server.auth.password}
                    onchange={preview}
                    spellcheck={false}
                  />
                </label>
              {/if}

              <label class="row">
                <span class="label">{t("otel-endpoint")}</span>
                <input
                  type="text"
                  bind:value={settings.server.otelEndpoint}
                  onchange={preview}
                  placeholder="http://localhost:4318/v1/traces"
                  spellcheck={false}
                />
              </label>

              <h4 class="subheading">{t("webhook-section")}</h4>
              {#if settings.server.webhooks.length === 0}
                <p class="hint empty">{t("webhook-empty")}</p>
              {:else}
                <ul class="webhook-list">
                  {#each settings.server.webhooks as hook, i (i)}
                    <li class="webhook-row">
                      <select
                        bind:value={hook.target}
                        onchange={preview}
                      >
                        <option value="slack">Slack</option>
                        <option value="discord">Discord</option>
                        <option value="ntfy">ntfy</option>
                        <option value="pushover">Pushover</option>
                      </select>
                      <input
                        type="text"
                        class="webhook-url"
                        bind:value={hook.url}
                        onchange={preview}
                        placeholder={t("webhook-url")}
                        spellcheck={false}
                      />
                      <button
                        type="button"
                        class="tiny danger"
                        onclick={() => onRemoveWebhook(i)}
                      >
                        {t("webhook-remove")}
                      </button>
                      {#if hook.target === "pushover"}
                        <input
                          type="password"
                          autocomplete="off"
                          class="webhook-extra"
                          bind:value={hook.pushoverToken}
                          onchange={preview}
                          placeholder={t("webhook-pushover-token")}
                          spellcheck={false}
                        />
                        <input
                          type="text"
                          class="webhook-extra"
                          bind:value={hook.pushoverUser}
                          onchange={preview}
                          placeholder={t("webhook-pushover-user")}
                          spellcheck={false}
                        />
                      {/if}
                    </li>
                  {/each}
                </ul>
              {/if}
              <div class="row">
                <button type="button" class="secondary" onclick={onAddWebhook}>
                  {t("webhook-add")}
                </button>
              </div>

              <div class="row end">
                {#if serverState?.running}
                  <button
                    type="button"
                    class="danger"
                    onclick={onServerStop}
                    disabled={serverBusy}
                  >
                    {t("server-stop")}
                  </button>
                {:else}
                  <button
                    type="button"
                    class="secondary"
                    onclick={onServerStart}
                    disabled={serverBusy}
                  >
                    {t("server-start")}
                  </button>
                {/if}
              </div>

              <div class="row server-status" data-running={serverState?.running ?? false}>
                {#if serverState?.running}
                  <span class="label"
                    >{t("server-status-running", {
                      addr: serverState.boundAddr ?? "",
                    })}</span
                  >
                {:else}
                  <span class="label">{t("server-status-stopped")}</span>
                {/if}
              </div>

              {#if serverState?.running && serverState.metricsUrl}
                <div class="row">
                  <span class="label">{t("server-metrics-url")}</span>
                  <span class="muted">{serverState.metricsUrl}</span>
                </div>
              {/if}

              {#if settings.recovery}
                <h4 class="subheading">{t("settings-recovery-heading")}</h4>
                <p class="hint">{t("settings-recovery-hint")}</p>
                <label class="row check">
                  <input type="checkbox" class="hw-switch" role="switch" bind:checked={settings.recovery.enabled} onchange={preview} />
                  <span class="label">{t("settings-recovery-enable")}</span>
                </label>
                <label class="row">
                  <span class="label">{t("settings-recovery-bind-address")}</span>
                  <input type="text" spellcheck={false} bind:value={settings.recovery.bindAddress} onchange={preview} />
                </label>
                <label class="row">
                  <span class="label">{t("settings-recovery-port")}</span>
                  <input type="number" min="0" max="65535" bind:value={settings.recovery.port} onchange={preview} />
                </label>
                <label class="row check">
                  <input type="checkbox" class="hw-switch" role="switch" bind:checked={settings.recovery.allowNonLoopback} onchange={preview} />
                  <span class="label">{t("settings-recovery-allow-non-loopback")}</span>
                </label>
                {#if settings.recovery.allowNonLoopback}
                  <p class="hint warn" role="alert">{t("settings-recovery-non-loopback-warning")}</p>
                {/if}
                <div class="row" data-testid="recovery-status">
                  <span class="label">
                    {recovery?.serverActive
                      ? t("settings-recovery-running", { port: recovery.boundPort })
                      : t("settings-recovery-stopped")}
                  </span>
                </div>
                {#if recovery?.serverActive}
                  <div class="row">
                    <button type="button" class="secondary" onclick={() => (recoveryShown = !recoveryShown)}>
                      {t("settings-recovery-show-url")}
                    </button>
                    <button type="button" class="secondary" onclick={() => void rotateRecoveryToken()}>
                      {t("settings-recovery-rotate-token")}
                    </button>
                  </div>
                  {#if recoveryShown && recovery.url}
                    <code class="recovery-url" data-testid="recovery-url">{recovery.url}</code>
                  {/if}
                {/if}
              {/if}
            {:else if activeTab === "schedules"}
              <SchedulerPanel />
            {:else if activeTab === "queues"}
              <QueueAffinityPanel bind:groups={groupsDraft} error={groupsError} />
            {:else if activeTab === "favorites"}
              <FavoritesPanel />
            {:else if activeTab === "profiles"}
              <p class="hint">{t("settings-profiles-hint")}</p>
              <div class="row">
                <input
                  type="text"
                  placeholder={t("settings-profile-name-placeholder")}
                  bind:value={profileNameInput}
                />
                <button type="button" class="secondary" onclick={onSaveProfile} disabled={busy || !profileNameInput.trim()}>
                  {t("settings-profile-save")}
                </button>
                <button type="button" class="secondary" onclick={onImportProfile} disabled={busy}>
                  {t("settings-profile-import")}
                </button>
              </div>

              {#if profiles.length === 0}
                <p class="empty">{t("settings-profile-empty")}</p>
              {:else}
                <ul class="profile-list">
                  {#each profiles as p (p.name)}
                    <li>
                      <span class="profile-name" title={p.path}>{p.name}</span>
                      <button
                        type="button"
                        class="tiny"
                        onclick={() => onLoadProfile(p.name)}
                        disabled={busy}
                      >
                        {t("settings-profile-load")}
                      </button>
                      <button
                        type="button"
                        class="tiny"
                        onclick={() => onExportProfile(p.name)}
                        disabled={busy}
                      >
                        {t("settings-profile-export")}
                      </button>
                      <button
                        type="button"
                        class="tiny danger"
                        onclick={() => onDeleteProfile(p.name)}
                        disabled={busy}
                      >
                        {t("settings-profile-delete")}
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
            {/if}
          </div>
        </div>
      {/if}

      <!-- Restore Defaults, OK, Cancel, Apply (the fleet's rule; Freally
           Sourcerer the reference). Nothing is saved until Apply or OK. -->
      <!-- A group, not a <footer>: the window has one footer, the app's own. -->
      <div class="settings-bar" role="group" aria-label={t("settings-title")}>
        <HardButton onclick={restoreDefaults} disabled={busy || settings === null || !(TAB_GROUPS[activeTab] || activeTab === "queues")}>
          {t("settings-restore-defaults")}
        </HardButton>
        <span class="spacer"></span>
        <HardButton primary onclick={ok} disabled={busy || settings === null}>
          {t("settings-ok")}
        </HardButton>
        <HardButton onclick={cancel} disabled={busy}>
          {t("action-cancel")}
        </HardButton>
        <HardButton primary onclick={apply} disabled={busy || !dirty}>
          {t("settings-apply")}
        </HardButton>
      </div>
    </div>
    {/key}
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.36);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 92;
  }

  .modal {
    width: min(720px, 96vw);
    max-height: 86vh;
    padding: 12px 14px 14px;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 10px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.24);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: 4px;
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.2));
  }

  h2 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .close {
    background: transparent;
    border: 1px solid transparent;
    color: inherit;
    padding: 4px;
    border-radius: 4px;
    cursor: pointer;
  }

  .close:hover {
    background: var(--hover, rgba(128, 128, 128, 0.14));
  }

  .loading {
    padding: 24px 16px;
    color: var(--muted, #6a6a6a);
    font-size: 13px;
    text-align: center;
  }

  .body {
    display: flex;
    gap: 14px;
    min-height: 280px;
    max-height: calc(86vh - 48px);
    overflow: hidden;
  }

  .tabs {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 160px;
    padding-right: 10px;
    border-right: 1px solid var(--border, rgba(128, 128, 128, 0.18));
  }

  .tabs button {
    text-align: left;
    padding: 6px 10px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 4px;
    /* Off: gray; under the pointer: white; on: Freally green (17.5j). */
    color: var(--color-text-3);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .tabs button:hover:not(.active) {
    background: var(--hover, rgba(128, 128, 128, 0.12));
    color: var(--color-text);
  }

  .tabs button.active,
  .tabs button.active:hover {
    background: color-mix(in srgb, var(--color-primary) 14%, transparent);
    color: var(--color-primary-ink);
    font-weight: 600;
  }

  .tabpanel {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 2px 6px 2px 2px;
    overflow-y: auto;
    outline: none;
  }

  .tabpanel:focus-visible {
    outline: 2px solid var(--accent, #4f8cff);
    outline-offset: 2px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    flex-wrap: wrap;
  }

  .row.check {
    justify-content: flex-start;
  }

  .row.end {
    justify-content: flex-end;
    margin-top: 10px;
  }

  .row .label {
    min-width: 140px;
    color: var(--fg-dim, #6a6a6a);
  }

  /* `stacked` / `column` were used in the markup but never defined, and
     no rule ever gave a textarea a width — so every multi-line field
     fell back to the browser's ~20-column default (167px inside a 529px
     pane) with its caption stranded on the baseline beside it. */
  .row.stacked {
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
  }

  .row.stacked > .label {
    min-width: 0;
  }

  /* Chrome copied from the `.row select / input` group rather than
     joining it: that rule sets `flex: 1`, which grows a control along
     the container's main axis. In a stacked row that axis is vertical,
     so it would stretch the textarea instead of widening it. */
  .tabpanel textarea {
    width: 100%;
    box-sizing: border-box;
    resize: vertical;
    padding: 4px 6px;
    font: inherit;
    font-size: 12px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 4px;
    background: var(--surface, #ffffff);
    color: inherit;
  }

  /* Phase 51 — collaborator rows. A recipient is a 62-character age1
     key with no break opportunity, so with no track to sit in it forced
     Remove onto a line of its own and rows stopped matching each other.
     Fixed label + elastic key + natural-width button keeps every row on
     one line; the full key stays reachable via the title tooltip. */
  .collab-members {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .collab-members li {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .collab-members .member-label,
  .collab-members code {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .collab-members .member-label {
    flex: 0 0 120px;
  }

  .collab-members code {
    flex: 1;
    min-width: 0;
  }

  .collab-members button {
    flex: 0 0 auto;
  }

  .row select,
  .row input[type="number"],
  .row input[type="text"] {
    flex: 1;
    padding: 4px 6px;
    font: inherit;
    font-size: 12px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 4px;
    background: var(--surface, #ffffff);
    color: inherit;
  }

  /* A link rendered as a button so it cannot navigate the webview —
     the click handler hands the URL to the OS browser instead. Styled
     to read as a link because that is what it is to the user. */
  .linkish {
    background: none;
    border: 0;
    padding: 0;
    font: inherit;
    color: var(--accent, #2563eb);
    text-decoration: underline;
    cursor: pointer;
    word-break: break-all;
    text-align: left;
  }
  .linkish:hover,
  .linkish:focus-visible {
    text-decoration-thickness: 2px;
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--fg-dim, #6a6a6a);
  }

  /* The copy handler's options, under the box they depend on: every
     switch of a tab on one line and one spacing (owner, 2026-11-21: "some
     of the on/off toggles are misaligned"); disabled while what they
     depend on is off. */
  .nested {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  h4.group {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  /* FFM-M01 — warn variant for the "context menu not installed" note. */
  .hint.warn {
    color: var(--warn, #e4a040);
  }

  .subheading {
    margin: 10px 0 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--fg-dim, #6a6a6a);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .empty {
    padding: 12px 0;
    color: var(--muted, #6a6a6a);
    font-size: 12px;
    text-align: center;
  }

  /* Phase 45.6 — tray-pinned destinations panel. List rows show
     label + path + a delete button; the add row sits below. */
  .tray-pin-list {
    list-style: none;
    margin: 8px 0;
    padding: 0;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.18));
    border-radius: 4px;
    overflow: hidden;
    /* A child of the pane's scrolling flex column: with its overflow hidden
       it may shrink to nothing once the pane overflows, its rows (and their
       Remove) cut away (the WebKit leg, 2026-11-18). */
    flex-shrink: 0;
  }

  .tray-pin-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: var(--surface, #ffffff);
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.12));
  }

  .tray-pin-row:last-child {
    border-bottom: none;
  }

  .tray-pin-label {
    flex: 0 0 auto;
    min-width: 90px;
    font-weight: 600;
    color: var(--fg-strong, #1f1f1f);
  }

  .tray-pin-path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: var(--fg-dim, #6a6a6a);
    font-family: var(--mono, ui-monospace, SFMono-Regular, Menlo, monospace);
    font-size: 11px;
  }

  .tray-pin-remove {
    flex: 0 0 auto;
    width: 24px;
    height: 24px;
    padding: 0;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 4px;
    color: var(--fg-dim, #6a6a6a);
    font: inherit;
    font-size: 16px;
    line-height: 1;
    cursor: pointer;
  }

  .tray-pin-remove:hover {
    color: var(--error, #c24141);
    border-color: var(--error, #c24141);
  }

  .tray-pin-add {
    display: flex;
    gap: 6px;
    align-items: center;
    margin-top: 4px;
  }

  .tray-pin-add input[type="text"] {
    flex: 1;
    min-width: 0;
  }

  .tray-pin-add input[type="text"]:first-of-type {
    flex: 0 0 120px;
  }

  .tray-pin-pick {
    flex: 0 0 auto;
    width: 28px;
    padding: 4px 0;
    background: var(--surface, #ffffff);
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 4px;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .tray-pin-add-btn {
    flex: 0 0 auto;
    padding: 4px 12px;
    background: var(--accent, #4f8cff);
    color: #ffffff;
    border: 1px solid var(--accent, #4f8cff);
    border-radius: 4px;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .tray-pin-add-btn:hover {
    filter: brightness(1.05);
  }

  .muted {
    color: var(--fg-dim, #6a6a6a);
    font-family: var(--mono, ui-monospace, SFMono-Regular, Menlo, monospace);
    font-size: 11px;
    overflow-wrap: anywhere;
  }

  button {
    font-size: 12px;
    padding: 5px 12px;
    border-radius: 4px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    background: var(--surface-alt, rgba(0, 0, 0, 0.04));
    color: inherit;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  button.tiny {
    padding: 3px 8px;
    font-size: 11px;
  }

  button.danger {
    border-color: var(--error, #d95757);
    color: var(--error, #c24141);
  }

  button.danger:hover:not(:disabled) {
    background: rgba(217, 87, 87, 0.08);
  }

  /* Restore Defaults · OK · Cancel · Apply */
  .settings-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid var(--border, rgba(128, 128, 128, 0.2));
    /* four keys of the hardware set, one width (17.5c) */
    --hard-key-w: 168px;
    --hard-key-h: 40px;
  }

  .settings-bar .spacer {
    flex: 1;
  }


  /* A tab with changes not yet saved. */
  .unsaved-dot {
    margin-inline-start: 4px;
    color: var(--color-primary-ink, #2f8c55);
    font-weight: 700;
  }

  .profile-list {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .profile-list li {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.18));
    border-radius: 4px;
    background: var(--surface-alt, rgba(0, 0, 0, 0.02));
  }

  .profile-name {
    flex: 1;
    font-weight: 500;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Phase 48 — Settings → Server webhook list. One row per
     destination: service dropdown + URL + remove; Pushover rows wrap
     their token/user fields onto the next line. */
  .webhook-list {
    list-style: none;
    margin: 6px 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .webhook-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.18));
    border-radius: 4px;
    background: var(--surface-alt, rgba(0, 0, 0, 0.02));
  }

  .webhook-row .webhook-url {
    flex: 1;
    min-width: 140px;
  }

  .webhook-row .webhook-extra {
    flex: 1 1 100%;
  }

  .server-status .label {
    min-width: 0;
    color: var(--fg-dim, #6a6a6a);
  }

  .server-status[data-running="true"] .label {
    color: var(--accent, #4f8cff);
    font-weight: 600;
  }

  /* Phase 24 — Security-metadata subsection. The header row carries
     the master toggle; the five under it (on the tab's one line of
     switches, 2026-11-21) only render when the master is on, so a user
     opting out doesn't have to look at five irrelevant switches. */
  .meta-subsection {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 8px;
    padding: 8px 0 4px 0;
    border-top: 1px solid var(--border, rgba(127, 127, 127, 0.2));
  }
  .meta-subsection .section-header {
    font-weight: 600;
  }
  .motw-warning {
    color: var(--warning, #d97706);
    margin-left: 4px;
    font-size: 0.9em;
  }
</style>
