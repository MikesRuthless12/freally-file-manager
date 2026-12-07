<#
.SYNOPSIS
  Windows' own copy, as Explorer makes it, timed: a folder copied (or moved)
  by the shell's file operation with no window, for the app's benchmark to
  race against (the owner, 2026-12-07: "i want to ensure that our file
  copier/mover is just as fast as Windows ... and i want to ensure that mine
  beats both").

.DESCRIPTION
  `SHFileOperationW` runs the shell's copy engine, the one Explorer's own
  copy and paste uses, here with FOF_SILENT | FOF_NOCONFIRMATION |
  FOF_NOERRORUI | FOF_NOCONFIRMMKDIR (no progress window, no question).
  Only the operation itself is timed: PowerShell's start and the type's
  compile are not, as no one waits on them in Explorer.

  Prints one line of JSON: { "seconds": <the operation's wall clock> }.

.PARAMETER From
  The folder to copy or move.
.PARAMETER To
  Its new path (not there yet): the folder lands as this name.
.PARAMETER Move
  Move instead of copy.
.PARAMETER Ui
  Show the shell's own progress dialog, as Explorer does (bench-app's
  `--live`); without it the operation runs with no window.
#>
param(
  [Parameter(Mandatory = $true)][string]$From,
  [Parameter(Mandatory = $true)][string]$To,
  [switch]$Move,
  [switch]$Ui
)

$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ShellCopy {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
  struct Op {
    public IntPtr hwnd; public uint wFunc; public string pFrom; public string pTo;
    public ushort fFlags; [MarshalAs(UnmanagedType.Bool)] public bool aborted;
    public IntPtr mappings; public string title;
  }
  [DllImport("shell32.dll", CharSet = CharSet.Unicode)] static extern int SHFileOperationW(ref Op op);
  // FO_MOVE = 1, FO_COPY = 2; FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_NOCONFIRMMKDIR,
  // and FOF_SILENT (0x4, no progress dialog) unless the dialog is wanted.
  public static int Run(uint func, string from, string to, bool dialog) {
    var op = new Op { wFunc = func, pFrom = from + "\0\0", pTo = to + "\0\0", fFlags = (ushort)(dialog ? 0x0610 : 0x0614) };
    return SHFileOperationW(ref op);
  }
}
'@
$sw = [Diagnostics.Stopwatch]::StartNew()
$code = [ShellCopy]::Run($(if ($Move) { 1 } else { 2 }), $From, $To, [bool]$Ui)
$sw.Stop()
if ($code -ne 0) { throw "SHFileOperation failed: $code" }
'{{ "seconds": {0} }}' -f $sw.Elapsed.TotalSeconds.ToString([Globalization.CultureInfo]::InvariantCulture)
