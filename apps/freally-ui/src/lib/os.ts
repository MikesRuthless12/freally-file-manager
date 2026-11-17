/**
 * Which system the window runs on, for words and choices only one system
 * has (the copy handler's boxes, the name of the system's own copy).
 */

export type Os = "windows" | "macos" | "linux";

export function osOf(userAgent: string): Os {
  const ua = userAgent.toLowerCase();
  if (ua.includes("windows")) return "windows";
  if (ua.includes("mac")) return "macos";
  return "linux";
}

export const OS: Os = typeof navigator === "undefined" ? "windows" : osOf(navigator.userAgent);

/** The locale key naming the system's own copy (Windows Explorer, Finder,
 *  the file manager), and its hint. */
export function systemCopyKeys(os: Os = OS): { name: string; hint: string } {
  if (os === "macos") return { name: "paste-chooser-system-mac", hint: "paste-chooser-system-mac-hint" };
  if (os === "linux") return { name: "paste-chooser-system-linux", hint: "paste-chooser-system-linux-hint" };
  return { name: "paste-chooser-system-copy", hint: "paste-chooser-system-hint" };
}
