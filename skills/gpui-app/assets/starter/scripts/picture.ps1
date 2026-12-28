# A picture of the window of a program, also when another one is in front of it.
param([int]$Id, [string]$To, [string]$Title)
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class Win {
  public delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(Each e, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Rect r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int what, out Rect r, int size);
  public struct Rect { public int L, T, R, B; }
  public static IntPtr Of(uint id, string title) { IntPtr found = IntPtr.Zero; EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); var s = new StringBuilder(99); GetWindowText(h, s, 99); if (p == id && IsWindowVisible(h) && s.ToString() == title) { found = h; return false; } return true; }, IntPtr.Zero); return found; }
}
'@
[void][Win]::SetProcessDPIAware()
$h = [Win]::Of($Id, $Title)
$r = New-Object Win+Rect
[void][Win]::GetWindowRect($h, [ref]$r)
$b = New-Object Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
$g = [Drawing.Graphics]::FromImage($b)
$dc = $g.GetHdc()
[void][Win]::PrintWindow($h, $dc, 2)
$g.ReleaseHdc($dc)
# Around what a person sees, a window has an edge that can't be seen, and it would be black.
$s = New-Object Win+Rect
if ([Win]::DwmGetWindowAttribute($h, 9, [ref]$s, 16) -eq 0) {
  $b = $b.Clone((New-Object Drawing.Rectangle ($s.L - $r.L), ($s.T - $r.T), ($s.R - $s.L), ($s.B - $s.T)), $b.PixelFormat)
}
$b.Save($To)
