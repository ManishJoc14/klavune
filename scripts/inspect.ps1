$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class KlavuneTest {
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr w,IntPtr dc,uint flags);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w,out System.Drawing.Rectangle r);
 [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr w,uint m,IntPtr a,IntPtr b);
}
'@ -ReferencedAssemblies System.Drawing.Primitives
[void][KlavuneTest]::SetThreadDpiAwarenessContext(-4)
$proc=Start-Process target/release/klavune.exe -ArgumentList '--smoke --ui' -PassThru
Start-Sleep -Milliseconds 1200
$proc.Refresh()
$w=$proc.MainWindowHandle
if(!$w){throw "No settings window"}
[void][KlavuneTest]::SendMessage($w,273,101,0)
Start-Sleep -Milliseconds 450
$r=New-Object System.Drawing.Rectangle
[KlavuneTest]::GetWindowRect($w,[ref]$r)
$bmp=New-Object System.Drawing.Bitmap(($r.Width-$r.X),($r.Height-$r.Y))
$g=[Drawing.Graphics]::FromImage($bmp)
$dc=$g.GetHdc()
[KlavuneTest]::PrintWindow($w,$dc,2)
$g.ReleaseHdc($dc)
$bmp.Save((Join-Path (Get-Location) 'benchmarks/desktop.png'))
[void][KlavuneTest]::SendMessage($w,273,31,0)
Start-Sleep -Milliseconds 250
$dc=$g.GetHdc()
[KlavuneTest]::PrintWindow($w,$dc,2)
$g.ReleaseHdc($dc)
$bmp.Save((Join-Path (Get-Location) 'benchmarks/settings.png'))
[void][KlavuneTest]::SendMessage($w,273,31,0)
$g.Dispose()
$bmp.Dispose()
foreach($id in 101,102,103,100,10,10,20,19,13,13,14,14,11,11,1032){[void][KlavuneTest]::SendMessage($w,273,$id,0)}
$proc.Refresh()
$proc.Responding
$proc.WaitForExit(10000)
$proc.ExitCode
