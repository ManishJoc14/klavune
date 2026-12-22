$ErrorActionPreference='Stop'
$folder=Join-Path (Get-Location) ('.tools\install-'+[guid]::NewGuid())
if((Test-Path $folder) -or (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune') -or (Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Klavune.lnk") -or (Get-Process klavune -ErrorAction SilentlyContinue) -or (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name Klavune -ErrorAction SilentlyContinue)){throw 'Existing app, registration or test directory. Skipping live installation.'}
foreach ($attempt in 1,2){
 $p=Start-Process dist/Klavune-Setup.exe -ArgumentList "/S /D=$folder" -PassThru -Wait -WindowStyle Hidden
 if($p.ExitCode -ne 0 -or (Get-FileHash "$folder\Klavune.exe").Hash -ne (Get-FileHash dist/Klavune.exe).Hash){throw 'Installer mismatch'}
 "Install pass $attempt verified"
}
$p=Start-Process "$folder\Uninstall.exe" -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
Start-Sleep -Seconds 2
if($p.ExitCode -ne 0 -or (Test-Path "$folder\Klavune.exe") -or (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune') -or (Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Klavune.lnk")){throw 'Uninstall verification failed'}
'Uninstall verified'
