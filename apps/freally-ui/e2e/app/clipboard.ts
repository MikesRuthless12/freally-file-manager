/**
 * The Windows clipboard as Explorer leaves it after Copy or Cut: the file
 * list (CF_HDROP) and "Preferred DropEffect" (5 = copy | link, 2 = move).
 * The runner's twin is `scripts/lib/clipboard.mjs`.
 */

import { execFileSync } from "node:child_process";

export function setClipboardFiles(paths: string[], { cut = false } = {}): void {
  const list = paths.map((p) => `'${p.replace(/'/g, "''")}'`).join(",");
  const script = [
    "Add-Type -AssemblyName System.Windows.Forms",
    "$files = New-Object System.Collections.Specialized.StringCollection",
    `foreach ($p in @(${list})) { [void]$files.Add($p) }`,
    "$data = New-Object System.Windows.Forms.DataObject",
    "$data.SetFileDropList($files)",
    `$effect = New-Object System.IO.MemoryStream(,[byte[]](${cut ? 2 : 5},0,0,0))`,
    "$data.SetData('Preferred DropEffect', $effect)",
    "[System.Windows.Forms.Clipboard]::SetDataObject($data, $true)",
  ].join("; ");
  execFileSync("powershell.exe", ["-NoProfile", "-STA", "-Command", script], {
    windowsHide: true,
    stdio: "ignore",
  });
}

export function clearClipboard(): void {
  execFileSync(
    "powershell.exe",
    ["-NoProfile", "-STA", "-Command", "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Clipboard]::Clear()"],
    { windowsHide: true, stdio: "ignore" },
  );
}
