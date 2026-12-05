/**
 * Settings: Restore Defaults, OK, Apply, Cancel (the owner, 2026-11-17:
 * "there should be an "OK", "Apply" and "Cancel" button for the settings
 * just like Sourcerer, so it doesn't apply any settings unless you actually
 * mean to change them"; the fleet's rule since, Freally Sourcerer the
 * reference).
 *
 * The dialog's controls edit a draft. What is saved changes only on Apply,
 * OK, or an action that saves the one group it needs (Start server, the
 * audit log's test write, pairing a phone). These are the dialog's rules,
 * kept apart from its markup so `tests/unit/settings-draft.test.ts` holds
 * them.
 */

import type { SettingsDto } from "./types";

export type SettingsGroup = keyof SettingsDto;

/**
 * The settings groups each tab edits. A tab not named here holds lists or
 * actions that save as they act (Remotes, Plugins, Schedules, Favorites,
 * Profiles …): it has nothing to restore and no unsaved changes.
 */
export const TAB_GROUPS: Readonly<Record<string, readonly SettingsGroup[]>> = {
  general: ["general", "dnd"],
  accessibility: ["accessibility"],
  // The long-path setting is edited on Transfer, and Provenance edits its
  // own group: neither was mapped, so a change there got no dot and Restore
  // Defaults left it (Gemini's review, B-69).
  transfer: ["transfer", "crypt", "safety", "pathTranslation"],
  filters: ["filters"],
  shell: ["shell"],
  advanced: ["advanced", "mount", "audit"],
  updater: ["updater"],
  network: ["network"],
  power: ["power"],
  mobile: ["mobile"],
  provenance: ["provenance"],
  server: ["server", "recovery"],
};

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const copy = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** The groups the draft holds differently from what is saved. */
export function changedGroups(draft: SettingsDto, saved: SettingsDto): Set<SettingsGroup> {
  const out = new Set<SettingsGroup>();
  const keys = new Set([...Object.keys(draft), ...Object.keys(saved)] as SettingsGroup[]);
  for (const key of keys) if (!same(draft[key], saved[key])) out.add(key);
  return out;
}

/** The tabs with unsaved changes (each gets a dot in the tab list). */
export function dirtyTabs(draft: SettingsDto, saved: SettingsDto): Set<string> {
  const changed = changedGroups(draft, saved);
  return new Set(Object.entries(TAB_GROUPS).filter(([, groups]) => groups.some((g) => changed.has(g))).map(([tab]) => tab));
}

/** Restore Defaults: the open tab's groups from `defaults`, every other change kept, nothing saved. */
export function withDefaults(draft: SettingsDto, defaults: SettingsDto, tab: string): SettingsDto {
  const groups = TAB_GROUPS[tab];
  if (!groups) return draft;
  const next = copy(draft);
  for (const group of groups) (next as unknown as Record<string, unknown>)[group] = copy(defaults[group]);
  return next;
}

/** What an action saves: what is saved already, with only `group` taken from the draft. */
export function withGroup(saved: SettingsDto, draft: SettingsDto, group: SettingsGroup): SettingsDto {
  const next = copy(saved);
  (next as unknown as Record<string, unknown>)[group] = copy(draft[group]);
  return next;
}
