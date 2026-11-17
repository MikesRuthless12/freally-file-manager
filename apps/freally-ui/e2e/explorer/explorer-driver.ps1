# Drives the real Windows Explorer as a person would, for the Explorer pass
# (e2e/explorer/*.spec.ts): a folder window opened, Ctrl+V from the
# keyboard, the right-click menu's Paste, a drag with the real mouse. The
# desktop is reached as its folder in a window (the same folder and paste). Items and menu entries are found with Windows UI
# Automation; keys and the mouse go through SendInput.
#
#   explorer-driver.ps1 open <folder>                 -> prints the window handle
#   explorer-driver.ps1 paste <hwnd>                  -> Ctrl+V in that window
#   explorer-driver.ps1 menupaste <hwnd>              -> right-click its empty space, Paste
#   explorer-driver.ps1 menuitem <hwnd> <name>        -> right-click its empty space, pick <name>
#   explorer-driver.ps1 drag <srcHwnd> <name> <dstHwnd> -> drag the item onto the other window
#   explorer-driver.ps1 waitprogress <seconds>        -> 1 once Windows' copy progress window shows, else 0
#   explorer-driver.ps1 close <hwnd>
#   explorer-driver.ps1 restart-explorer               -> Explorer restarted (Restart Manager)
param([Parameter(Mandatory)][string]$Command, [string]$A, [string]$B, [string]$C)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Drv {
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint data, UIntPtr extra);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint f, UIntPtr extra);
  [DllImport("user32.dll")] public static extern IntPtr FindWindow(string cls, string title);
  [DllImport("user32.dll")] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  public static void Key(byte vk, bool up) { keybd_event(vk, 0, up ? 2u : 0u, UIntPtr.Zero); }
  public static void CtrlV() { Key(0x11, false); Key(0x56, false); Key(0x56, true); Key(0x11, true); }
  public static void Escape() { Key(0x1B, false); Key(0x1B, true); }
  public static void Click(int x, int y, bool right) {
    SetCursorPos(x, y); System.Threading.Thread.Sleep(80);
    mouse_event(right ? 0x0008u : 0x0002u, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(60);
    mouse_event(right ? 0x0010u : 0x0004u, 0, 0, 0, UIntPtr.Zero);
  }
  public static void Drag(int x1, int y1, int x2, int y2) {
    SetCursorPos(x1, y1); System.Threading.Thread.Sleep(150);
    mouse_event(0x0002u, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(150);
    for (int i = 1; i <= 30; i++) {
      SetCursorPos(x1 + (x2 - x1) * i / 30, y1 + (y2 - y1) * i / 30);
      System.Threading.Thread.Sleep(25);
    }
    System.Threading.Thread.Sleep(300);
    mouse_event(0x0004u, 0, 0, 0, UIntPtr.Zero);
  }
}
// Explorer restarted through the Restart Manager, as the app does after
// removing another copy handler: it comes back with its folder windows.
public static class Rm {
  [StructLayout(LayoutKind.Sequential)]
  public struct Proc { public int Pid; public System.Runtime.InteropServices.ComTypes.FILETIME Start; }
  [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)] static extern int RmStartSession(out uint h, int flags, StringBuilder key);
  [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)] static extern int RmRegisterResources(uint h, uint nFiles, string[] files, uint nApps, Proc[] apps, uint nSvcs, string[] svcs);
  [DllImport("rstrtmgr.dll")] static extern int RmShutdown(uint h, uint flags, IntPtr cb);
  [DllImport("rstrtmgr.dll")] static extern int RmRestart(uint h, int flags, IntPtr cb);
  [DllImport("rstrtmgr.dll")] static extern int RmEndSession(uint h);
  public static string Restart(int[] pids) {
    uint h;
    int r = RmStartSession(out h, 0, new StringBuilder(64));
    if (r != 0) return "start " + r;
    try {
      var apps = new Proc[pids.Length];
      for (int i = 0; i < pids.Length; i++) {
        long ft = System.Diagnostics.Process.GetProcessById(pids[i]).StartTime.ToFileTime();
        apps[i].Pid = pids[i];
        apps[i].Start.dwLowDateTime = (int)(ft & 0xFFFFFFFF);
        apps[i].Start.dwHighDateTime = (int)(ft >> 32);
      }
      r = RmRegisterResources(h, 0, null, (uint)apps.Length, apps, 0, null);
      if (r != 0) return "register " + r;
      r = RmShutdown(h, 1, IntPtr.Zero);
      if (r != 0) return "shutdown " + r;
      r = RmRestart(h, 0, IntPtr.Zero);
      return r == 0 ? "restarted" : "restart " + r;
    } finally { RmEndSession(h); }
  }
}
'@
$UIA = [System.Windows.Automation.AutomationElement]
$Tree = [System.Windows.Automation.TreeScope]

function Folder-Windows {
  $found = New-Object System.Collections.Generic.List[IntPtr]
  [Drv]::EnumWindows({ param($h, $l)
      $c = New-Object System.Text.StringBuilder 64
      [void][Drv]::GetClassName($h, $c, 64)
      if ($c.ToString() -eq 'CabinetWClass' -and [Drv]::IsWindowVisible($h)) { $found.Add($h) }
      $true }, [IntPtr]::Zero) | Out-Null
  return $found
}

function Items-View([IntPtr]$hwnd) {
  $win = $UIA::FromHandle($hwnd)
  $cond = New-Object System.Windows.Automation.PropertyCondition($UIA::ClassNameProperty, 'UIItemsView')
  $view = $win.FindFirst($Tree::Descendants, $cond)
  if (-not $view) {
    $cond = New-Object System.Windows.Automation.PropertyCondition($UIA::ControlTypeProperty, [System.Windows.Automation.ControlType]::List)
    $view = $win.FindFirst($Tree::Descendants, $cond)
  }
  if (-not $view) { throw "no items view in window $hwnd" }
  return $view
}

function Menu-Item([IntPtr]$h, [string]$name) {
  Focus $h
  $view = Items-View $h
  $r = $view.Current.BoundingRectangle
  [Drv]::Click([int]($r.Right - 30), [int]($r.Bottom - 30), $true)
  $deadline = (Get-Date).AddSeconds(8)
  $cond = New-Object System.Windows.Automation.PropertyCondition($UIA::NameProperty, $name)
  while ((Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 300
    $item = $UIA::RootElement.FindFirst($Tree::Descendants, $cond)
    if ($item) {
      $p = $null
      if ($item.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$p)) { $p.Invoke(); return }
      $ir = $item.Current.BoundingRectangle
      [Drv]::Click([int]($ir.X + $ir.Width / 2), [int]($ir.Y + $ir.Height / 2), $false)
      return
    }
  }
  [Drv]::Escape()
  throw "no '$name' in the menu"
}

function Focus([IntPtr]$hwnd) {
  [void][Drv]::ShowWindow($hwnd, 9)
  [void][Drv]::SetForegroundWindow($hwnd)
  Start-Sleep -Milliseconds 400
}

switch ($Command) {
  'open' {
    $before = @(Folder-Windows)
    Start-Process explorer.exe -ArgumentList "`"$A`""
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Date) -lt $deadline) {
      Start-Sleep -Milliseconds 300
      $new = @(Folder-Windows | Where-Object { $before -notcontains $_ })
      if ($new.Count -gt 0) {
        $h = $new[0]
        Start-Sleep -Milliseconds 800
        Write-Output ([int64]$h)
        return
      }
    }
    throw "no Explorer window opened on $A"
  }
  'restart-explorer' {
    [Rm]::Restart([int[]]@(Get-Process explorer | ForEach-Object { $_.Id }))
  }
  'pid' {
    # pid <hwnd> -> the process that owns the window
    $procId = [uint32]0
    [void][Drv]::GetWindowThreadProcessId([IntPtr][int64]$A, [ref]$procId)
    $procId
  }
  'place' {
    # place <hwnd> <x> -> a 640x520 window at (x, 80)
    [void][Drv]::SetWindowPos([IntPtr][int64]$A, [IntPtr]::Zero, [int]$B, 80, 640, 520, 0x0040)
  }
  'paste' {
    $h = [IntPtr][int64]$A
    Focus $h
    $view = Items-View $h
    $r = $view.Current.BoundingRectangle
    [Drv]::Click([int]($r.Right - 30), [int]($r.Bottom - 30), $false)   # empty space: no item selected
    Start-Sleep -Milliseconds 300
    [Drv]::CtrlV()
  }
  'menupaste' { Menu-Item ([IntPtr][int64]$A) 'Paste' }
  'menuitem' {
    # menuitem <hwnd> <name> -> right-click its empty space, pick <name>
    # from Windows 11's first menu (not under "Show more options").
    Menu-Item ([IntPtr][int64]$A) $B
  }
  'drag' {
    $src = [IntPtr][int64]$A; $dst = [IntPtr][int64]$C
    Focus $src
    $view = Items-View $src
    # Explorer names an item without its extension when known extensions
    # are hidden (found 2026-11-17: "drag-a.txt" shows as "drag-a").
    $names = @($B, [System.IO.Path]::GetFileNameWithoutExtension($B)) | Select-Object -Unique
    $conds = $names | ForEach-Object { New-Object System.Windows.Automation.PropertyCondition($UIA::NameProperty, $_) }
    $cond = if ($conds.Count -gt 1) { New-Object System.Windows.Automation.OrCondition([System.Windows.Automation.Condition[]]$conds) } else { $conds[0] }
    $deadline = (Get-Date).AddSeconds(8)
    $item = $null
    while (-not $item -and (Get-Date) -lt $deadline) { $item = $view.FindFirst($Tree::Descendants, $cond); Start-Sleep -Milliseconds 200 }
    if (-not $item) { throw "no item named $B" }
    $ir = $item.Current.BoundingRectangle
    $dr = (Items-View $dst).Current.BoundingRectangle
    [Drv]::Drag([int]($ir.X + 24), [int]($ir.Y + $ir.Height / 2), [int]($dr.X + $dr.Width / 2), [int]($dr.Bottom - 40))
  }
  'waitprogress' {
    # Windows' own copy shows its progress window (OperationStatusWindow),
    # whichever process runs the copy: proof that Windows did the job.
    $deadline = (Get-Date).AddSeconds([int]$A)
    while ((Get-Date) -lt $deadline) {
      $seen = $false
      [Drv]::EnumWindows({ param($h, $l)
          $c = New-Object System.Text.StringBuilder 64
          [void][Drv]::GetClassName($h, $c, 64)
          if ($c.ToString() -eq 'OperationStatusWindow' -and [Drv]::IsWindowVisible($h)) { $script:seen = $true; return $false }
          $true }, [IntPtr]::Zero) | Out-Null
      if ($script:seen) { Write-Output 1; return }
      Start-Sleep -Milliseconds 150
    }
    Write-Output 0
  }
  'close' { [void][Drv]::PostMessage([IntPtr][int64]$A, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) }
  default { throw "unknown command $Command" }
}
