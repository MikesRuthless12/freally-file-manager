// Put files on the Windows clipboard as Explorer's Copy or Cut does:
// the file list (CF_HDROP) and "Preferred DropEffect" (5 = copy | link,
// 2 = move). The data stays after PowerShell exits.
import { execFileSync } from 'node:child_process';

/**
 * @param {string[]} paths absolute paths
 * @param {{ cut?: boolean }} [opts] `cut: true` as Explorer's Cut (a move)
 */
export function setClipboardFiles(paths, { cut = false } = {}) {
  const list = paths.map((p) => `'${p.replace(/'/g, "''")}'`).join(',');
  const script = [
    'Add-Type -AssemblyName System.Windows.Forms',
    '$files = New-Object System.Collections.Specialized.StringCollection',
    `foreach ($p in @(${list})) { [void]$files.Add($p) }`,
    '$data = New-Object System.Windows.Forms.DataObject',
    '$data.SetFileDropList($files)',
    `$effect = New-Object System.IO.MemoryStream(,[byte[]](${cut ? 2 : 5},0,0,0))`,
    "$data.SetData('Preferred DropEffect', $effect)",
    '[System.Windows.Forms.Clipboard]::SetDataObject($data, $true)',
  ].join('; ');
  execFileSync('powershell.exe', ['-NoProfile', '-STA', '-Command', script], {
    windowsHide: true,
    stdio: 'ignore',
  });
}

/** Leave the clipboard empty (nothing to paste). */
export function clearClipboard() {
  execFileSync(
    'powershell.exe',
    ['-NoProfile', '-STA', '-Command', 'Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Clipboard]::Clear()'],
    { windowsHide: true, stdio: 'ignore' },
  );
}
