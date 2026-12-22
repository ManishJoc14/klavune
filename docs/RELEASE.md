# 0.4.0 preview

See CHANGELOG.txt for customer-facing changes and LAUNCH.md for outstanding owner decisions. The portable ZIP contains the app, guide, privacy notice and third-party notices. dist/site-preview.zip is the review archive.

# 0.3.0

0.3.0 uses recorded hits, per-key variation, independent modifiers and a dedicated Delete key. The desktop and browser share PCM. Existing custom bank format remains compatible.

# Klavune 0.2.0 preview

New five-row keycaps, profile colors, draggable volume and a separate settings view. Rebuilt four sound banks with layered contact and shorter decays. Original settings and startup entries remain compatible.

# Klavune 0.1.0 preview

First local build includes four procedural profiles, optional local custom bank, stereo, repeat controls, application exclusions, tray mute and an offline browser demo. No public distribution or signing took place.

1. Install the Windows x64 Rust toolchain in rust-toolchain.toml, Windows SDK and compatible build tools, Python 3.12, PowerShell 7 and NSIS 3. The supplied local checkout has its own Rust GNU environment and NSIS. The portable toolchain paths in scripts/env.ps1 apply only when .tools/cargo is present. Standard MSVC builds use embed-resource.
2. Run python tools/recorded.py with NumPy, SciPy and SoundFile installed when changing recordings. Run ./scripts/check.ps1 to validate the locked workspace, audio and importer. Run ./scripts/package.ps1 for the executable, notices, installer, SHA-256 checksums and static site. The latter consumes the recorded benchmark JSON files. Refresh measurements before making new performance claims.
3. Optional QA scripts are described in TESTING.md. To run the Edge suite install Playwright under .tools with npm.cmd install --prefix .tools playwright and run node tools/site-test.cjs. Open apps/website/index.html for manual review.
4. For authorized future signing, install a valid Windows signing certificate and SignTool, set KLAVUNE_CERT_SHA1 to the certificate thumbprint and run packaging. It signs the app before embedding and the installer before hashing. Validate signatures and timestamps independently. [Microsoft guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) explains why SmartScreen may warn even for new signed builds. This preview is unsigned.
5. Compare Get-FileHash dist/*.exe with dist/SHA256SUMS.txt. Keep notices beside the portable copy. The installer includes notices. Review distribution rights and naming before any publication. No automatic upload or release step is configured.

Known limits include manual recovery for some audio changes, no password-field detection, fixed English layout, no graphical sound pack import or Sound Studio, and no ARM64 testing. The preview has no background updater.
