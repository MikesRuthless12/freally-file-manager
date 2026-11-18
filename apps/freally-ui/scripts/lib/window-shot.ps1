<#
.SYNOPSIS
  The release app's main window photographed as Windows drew it, frame and
  title bar included, and the bar's colour read off it (roadmap 17.5ac /
  17.5f: "the app leg photographs the bar in both themes").

.DESCRIPTION
  CDP sees only the page; the title bar is Windows' to draw. So the window
  is brought to the front and the screen inside its frame is copied
  (what Desktop Window Manager composed: the caption colour the app asked
  for, `DWMWA_CAPTION_COLOR`). The window is the largest visible top-level
  window of the process (the main window, not a chooser or the intro).

  Prints one line of JSON: { "width", "height", "caption": "#rrggbb" },
  the caption sampled in the middle of the bar's empty run (the bar draws
  no title).

.PARAMETER ProcessId
  The release app's process (the leg's FREALLY_APP_PID).
.PARAMETER Out
  The PNG to write.
#>
param(
  [Parameter(Mandatory = $true)][int]$ProcessId,
  [Parameter(Mandatory = $true)][string]$Out
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Shot {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  public delegate bool EnumProc(IntPtr hwnd, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr hwnd, uint cmd);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out RECT rect, int size);
  [DllImport("user32.dll")] public static extern int GetSystemMetricsForDpi(int index, uint dpi);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
}
'@

# Physical pixels, the screen as composed: per-monitor DPI aware (v2).
[void][Shot]::SetProcessDpiAwarenessContext([IntPtr](-4))

$found = [System.Collections.Generic.List[IntPtr]]::new()
$cb = [Shot+EnumProc]{
  param($hwnd, $l)
  $windowPid = [uint32]0
  [void][Shot]::GetWindowThreadProcessId($hwnd, [ref]$windowPid)
  # GW_OWNER = 4: a top-level window of its own, visible.
  if ($windowPid -eq $ProcessId -and [Shot]::IsWindowVisible($hwnd) -and [Shot]::GetWindow($hwnd, 4) -eq [IntPtr]::Zero) {
    $found.Add($hwnd)
  }
  return $true
}
[void][Shot]::EnumWindows($cb, [IntPtr]::Zero)
if ($found.Count -eq 0) { throw "no visible window of process $ProcessId" }

$best = $null; $bestArea = 0; $bestRect = $null
foreach ($h in $found) {
  $r = New-Object Shot+RECT
  # DWMWA_EXTENDED_FRAME_BOUNDS = 9: the frame as drawn, no invisible borders.
  if ([Shot]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) -ne 0) { continue }
  $area = ($r.Right - $r.Left) * ($r.Bottom - $r.Top)
  if ($area -gt $bestArea) { $best = $h; $bestArea = $area; $bestRect = $r }
}
if ($null -eq $best) { throw "no frame bounds for the windows of process $ProcessId" }

[void][Shot]::SetForegroundWindow($best)
Start-Sleep -Milliseconds 400

$w = $bestRect.Right - $bestRect.Left
$h = $bestRect.Bottom - $bestRect.Top
$bmp = New-Object System.Drawing.Bitmap $w, $h
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($bestRect.Left, $bestRect.Top, 0, 0, (New-Object System.Drawing.Size $w, $h))
$g.Dispose()
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Out) | Out-Null
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)

# The bar: SM_CYCAPTION (4) at the window's DPI, sampled at a third of its
# width (left of centre, clear of the caption buttons), halfway down.
$dpi = [Shot]::GetDpiForWindow($best)
$bar = [Shot]::GetSystemMetricsForDpi(4, $dpi)
$p = $bmp.GetPixel([int]($w / 3), [int][Math]::Max(2, $bar / 2))
$bmp.Dispose()
$hex = '#{0:x2}{1:x2}{2:x2}' -f $p.R, $p.G, $p.B
"{""width"":$w,""height"":$h,""caption"":""$hex""}"
