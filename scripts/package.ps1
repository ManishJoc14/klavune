python tools/validate_audio.py
if($LASTEXITCODE){throw 'Audio license validation failed'}
$ErrorActionPreference='Stop'
. ./scripts/env.ps1
New-Item -ItemType Directory -Force dist | Out-Null
cargo build --release --locked
if($LASTEXITCODE){throw 'Release failed'}
python tools/notices.py
if($LASTEXITCODE){throw 'Notices failed'}
Copy-Item target/release/klavune.exe dist/Klavune.exe
function Invoke-KlavuneSigning([string]$file){
 if($env:KLAVUNE_CERT_SHA1){
  signtool.exe sign /sha1 $env:KLAVUNE_CERT_SHA1 /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 $file
  if($LASTEXITCODE){throw 'Signing failed'}
 }
}
Invoke-KlavuneSigning dist/Klavune.exe
$nsis=if(Test-Path .tools/nsis/makensis.exe){'.tools/nsis/makensis.exe'}else{'C:/Program Files (x86)/NSIS/makensis.exe'}
& $nsis /V2 packaging/Klavune.nsi
if($LASTEXITCODE){throw 'Installer failed'}
Invoke-KlavuneSigning dist/Klavune-Setup.exe
$states = @(Get-AuthenticodeSignature dist/Klavune.exe,dist/Klavune-Setup.exe | ForEach-Object { $_.Status.ToString() } | Sort-Object -Unique)
if($states.Count -ne 1 -or $states[0] -notin 'Valid','NotSigned' -or ($env:KLAVUNE_CERT_SHA1 -and $states[0] -ne 'Valid')){throw "Unexpected signing status $states"}
if($states[0] -eq 'Valid'){'Signed' | Set-Content dist/signature.txt -Encoding ascii}else{'Unsigned' | Set-Content dist/signature.txt -Encoding ascii}
Compress-Archive -LiteralPath dist/Klavune.exe,THIRD_PARTY_NOTICES.md,docs/USER_GUIDE.txt,docs/PRIVACY.md,docs/EULA.txt,docs/TERMS.txt -DestinationPath dist/Klavune-Portable.zip -Force
Get-FileHash dist/Klavune.exe,dist/Klavune-Setup.exe,dist/Klavune-Portable.zip | ForEach-Object { "$($_.Hash)  $(Split-Path $_.Path -Leaf)" } | Set-Content -Encoding ascii dist/SHA256SUMS.txt
Copy-Item THIRD_PARTY_NOTICES.md dist/
python tools/site.py
if($LASTEXITCODE){throw 'Site build failed'}
