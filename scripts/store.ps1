param([string]$Name, [string]$Publisher, [string]$DisplayName)
$ErrorActionPreference='Stop'
. ./scripts/env.ps1
cargo build --locked --release -p klavune --features store
if($LASTEXITCODE){throw 'Store build failed'}
python tools/notices.py
if($LASTEXITCODE){throw 'Notice generation failed'}
python tools/msix.py "$Name" "$Publisher" "$DisplayName"
if($LASTEXITCODE){throw 'MSIX packaging failed'}
