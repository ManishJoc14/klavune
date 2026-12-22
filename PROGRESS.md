# 0.3.0

0.3.0 adds recorded CC0 banks and per-key placement. The real-bank chord test checks eight distinct voices including a repeated A. All six tests passed. Source licenses are in assets/recordings. Physical listening remains subjective.

# Klavune 0.2.0

The keyboard view now uses five rows, light key faces, raised edges, colored profile controls and a draggable volume track. Settings moved to a second view. Rebuilt all 288 clips with shorter decays and separate contact, plate and housing sounds. See docs/AUDIO_ENGINE.md. Compare benchmarks/previous.wav and benchmarks/listen.wav. The earlier resource measurements below apply to 0.1.0 only. Subjective listening and physical latency still require evaluation.

# Klavune • 0.1.0 local preview

## Current phase

Local preview packaged and tested on Windows 11 x64. Public release remains on hold. No domain, certificate, publication or external distribution. The original brief is preserved in docs/MASTER_REQUEST.md.

## Completed

- Installed project-local Rust 1.100.1 GNU, x64 assembler and reviewed skills. Windows SDK resource build works despite the prior 32-bit MinGW conflict.
- Generated 288 original sounds. Four built-in banks, keyboard preview, optional custom bank via Python import. Validated WAV output, bank integrity and basic frequency characteristics.
- Built Rust Win32 tray app with Raw Input, persistent CPAL/WASAPI audio, bounded queue and 48 voices. Added volume, repeat, release, stereo, uniform mode, pause, exclusions, output selection, reset, startup preference and timed mute. Advanced controls are documented in README.md.
- Fixed an inactive-voice overflow, focus-related preview invalidation, high-DPI layout and synchronous COM failures on sound changes. Banks now swap on a persistent output stream. A profile change clears held keys.
- Packaged unsigned portable executable and current-user NSIS installer in dist. Generated notices and SHA-256 checksums. Automated install, upgrade, removal and normal lifecycle checks passed. Five core tests, Clippy, formatting and workspace checks passed.
- Static website works from apps/website/index.html. Edge automation passed at five widths with keyboard, touch, focus, reduced motion and download checks. Visual evidence in benchmarks.

## Measurements

Windows 11 build 26300, i5-11300H. Short smoke runs measured 18.09 MB idle working set, 3.72 MB private working set, 0.00% idle CPU at sampling resolution and 0.195% synthetic CPU. No queue drops observed. 4,377,600-byte app and 2,933,274-byte installer. See docs/PERFORMANCE.md. No physical latency claim.

## Known limits and next work

1. Run the manual matrix in docs/TESTING.md. Highest priority is physical cross-app input, actual exclusions and hotkey, listening review, end-to-end latency and a long soak. Verify startup, Explorer restart, sleep, Bluetooth and unplug safety. Pausing and reconnecting may be required.
2. Review keyboard navigation, screen readers, mixed DPI, Windows 10 and non-Edge browsers. Physical preview is a compact US layout. Key classes do not cover every physical variant. Click preview plays down and up together. Extreme voice stealing may truncate sound.
3. Improve hardware routing and diagnostics, obtain matched listening feedback, then expand customization. Graphical import, custom individual overrides, favorites, application profiles, extra layouts, theme selection and Sound Studio are unfinished. The website scroll sequence is an illustrative CSS prototype.
4. Verify clean CI and dependency security, clear branding and commercial rights, then consider code signing. Klavune is provisional and the .com was registered at lookup. No public launch authorized.

## 0.4.0 • 22 December 2026
Added six recording-based profiles, source review, credit dialog and build-time registry checks. See docs/AUDIO_PROVENANCE.md. Windows check, packaging, eight policy rejection tests, profile switching through lifecycle, Edge at five widths and installed hash passed. Stereo 48 kHz smoke had 810 callbacks and zero queue drops. Manual listening against real boards remains open. No release published.
Switch picker fix — permanent Switches label and arrow. Check, package, lifecycle label regression and installed hash passed.
Keycaps skip DrawFocusRect. Other controls retain focus indicators. Check, packaging and installed hash passed.
Launch prep — staged 13-file review ZIP, portable ZIP with notices, public guide and release notes, privacy link, signing status and digest checks. Packaging and Edge five-width suite passed. Unsigned. See docs/LAUNCH.md before distribution.
Prepared free Windows EULA, website terms and privacy policy for Manish Joshi. NSIS license page compiled. Portable and site document bytes verified. Edge five widths passed. Clean install screen, hosting practices and legal review pending. No publication.
Store preview — scripts/store.ps1 with Pillow and Windows SDK produces verified local identity MSIX. Supply -Name -Publisher -DisplayName from Partner Center for Store. Store build replaces login toggle with privacy information. Site preview ZIP excludes executable downloads. Edge suite passed. Registration and certification pending.
Store ID 9N697DSJH6LM. Built x64 MSIX 1.0.0.0 for DharmanandaJoshi.Klavune. Workspace checks, MakeAppx and package identity verification passed. Review publisher versus legal name before submission. No Store upload or installed package test.
Publisher confirmed as Dharmananda Joshi. Updated legal documents, publisher metadata and website. Rebuilt MSIX, installer, portable and site. Checked packaged names and email, refreshed MSIX digest.
