python tools/validate_audio.py
if($LASTEXITCODE){throw 'Audio license validation failed'}
$ErrorActionPreference='Stop'
. ./scripts/env.ps1
cargo fmt --all -- --check
if($LASTEXITCODE){throw 'Formatting failed'}
cargo check --workspace --locked
if($LASTEXITCODE){throw 'Workspace check failed'}
cargo clippy --workspace --all-targets --locked -- -D warnings
if($LASTEXITCODE){throw 'Clippy failed'}
cargo test --workspace --locked
if($LASTEXITCODE){throw 'Tests failed'}
python tools/analyze.py
if($LASTEXITCODE){throw 'Audio analysis failed'}
python tools/test_pack.py
if($LASTEXITCODE){throw 'Pack tests failed'}

python tools/test_audio_policy.py
if($LASTEXITCODE){throw 'Audio policy tests failed'}
