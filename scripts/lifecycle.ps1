$ErrorActionPreference='Stop'
if(Get-Process Klavune -ErrorAction SilentlyContinue){throw 'Close the existing app before lifecycle testing'}
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class KlavuneWindowTest {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern uint GetDlgItemText(IntPtr w,int id,System.Text.StringBuilder text,int size);
 [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr w,uint m,IntPtr a,IntPtr b);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string name);
}
'@
$env:KEYTONE_CONFIG_DIR=Join-Path (Get-Location) ('.tools\qa-'+[guid]::NewGuid())
New-Item -ItemType Directory $env:KEYTONE_CONFIG_DIR | Out-Null
$file=Join-Path $env:KEYTONE_CONFIG_DIR 'settings.json'
function Start-KlavuneTest {
 $p=Start-Process dist/Klavune.exe -PassThru
 [void]$p.WaitForInputIdle(5000)
 Start-Sleep -Milliseconds 1100
 $p.Refresh()
 if(!$p.MainWindowHandle){throw 'No window'}
 return $p
}
function Stop-KlavuneTest($p){
 Start-Process dist/Klavune.exe -ArgumentList '--quit' -WindowStyle Hidden -Wait
 if(!$p.WaitForExit(4000) -or $p.ExitCode -ne 0){throw 'Exit failed'}
}
try{
 Copy-Item soundpacks/velvet/bank.ktb "$env:KEYTONE_CONFIG_DIR/custom.ktb"
 $p=Start-KlavuneTest
 $initial=[KlavuneWindowTest]::FindWindow('KlavuneWindow','Klavune — keyboard sounds')
 if(!$initial){throw 'Missing Klavune window'}
 foreach($id in 20,101,103,104,215,216,217,218,219,220,100,102,13,10){[void][KlavuneWindowTest]::SendMessage($initial,273,$id,0); $label=[System.Text.StringBuilder]::new(64)
 [void][KlavuneWindowTest]::GetDlgItemText($initial,32,$label,64)
 if($label.ToString() -ne 'Switches ▾'){throw "Switch picker changed after $id"}
 if($id -ge 215 -and $id -le 220 -and (Get-Content $file -Raw|ConvertFrom-Json).profile -ne ($id-210)){throw "Profile failed $id"};Write-Output "Control $id enabled $((Get-Content $file -Raw|ConvertFrom-Json).enabled)"}
 $cfg=Get-Content $file -Raw | ConvertFrom-Json
 if($cfg.profile -ne 2 -or !$cfg.uniform -or $cfg.enabled -or $cfg.volume -lt 0.54){throw "Unexpected state $cfg"}
 [void][KlavuneWindowTest]::SendMessage($initial,16,0,0)
 Start-Sleep -Milliseconds 500
 $p.Refresh()
 Write-Output "Exited=$($p.HasExited) hwnd=$($p.MainWindowHandle) stillVisible=$([KlavuneWindowTest]::FindWindow('KlavuneWindow','Klavune — keyboard sounds'))"
 if($p.HasExited -or [KlavuneWindowTest]::FindWindow('KlavuneWindow','Klavune — keyboard sounds').ToInt64() -ne 0){throw 'Close to tray failed'}
 $second=Start-Process dist/Klavune.exe -PassThru -Wait
 Start-Sleep -Milliseconds 400
 $p.Refresh()
 if(![KlavuneWindowTest]::FindWindow('KlavuneWindow','Klavune — keyboard sounds').ToInt64() -or $second.ExitCode -ne 0){throw 'Restore failed'}
 Stop-KlavuneTest $p
 $p=Start-KlavuneTest
 Stop-KlavuneTest $p
 if((Get-Content $file -Raw|ConvertFrom-Json).profile -ne 2){throw 'Persistence failed'}
 Set-Content $file '{bad'
 $p=Start-KlavuneTest
 Stop-KlavuneTest $p
 if((Get-Content $file -Raw|ConvertFrom-Json).enabled -or !(Test-Path "$env:KEYTONE_CONFIG_DIR\settings.invalid.json")){throw 'Bad recovery'}
 'Normal launch, configuration, mute, close to tray, single-instance restore, restart, invalid config recovery and exit passed.'
}finally{
 if($p -and !$p.HasExited){Stop-KlavuneTest $p}
 Remove-Item Env:\KEYTONE_CONFIG_DIR
}
