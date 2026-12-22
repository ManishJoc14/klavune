# Klavune 0.4.0 • Windows x64 preview

Launch dist/Klavune.exe directly or install dist/Klavune-Setup.exe for your account. Both are unsigned. Windows 11 tested, Windows 10 targeted. There is no automatic startup until you opt in.

Open Switches for all ten profiles and Audio Credits and Licenses. Black ABS, Black PBT, Blue, Brown and Panda are modeled from CC0 typing sessions. Hako Violet uses a WhiteFox recording. See docs/AUDIO_PROVENANCE.md. Click the keycaps to preview, then type in a regular desktop application. Live preview lights keys only in the focused settings window. It is independent of system-wide sound. Use Ctrl + Alt + M to pause or resume. If another program owns that shortcut, use the tray menu. Closing or minimizing settings keeps the engine running. Left-click the tray icon to reopen, right-click to switch sound, pause temporarily or exit.

Drag the volume track or use the plus and minus buttons. Open Settings for output, stereo, release, repeats, privacy and startup. Select Keyboard to return. Enter executable basenames such as notepad.exe, Code.exe separated by commas and select Save to exclude applications. Uniform mode removes differences in key class and stereo placement. It still reveals timing. Pause before sensitive work. See docs/PRIVACY.md.

If output stops, select your device, reconnect audio and resume. Reopen settings to refresh the device list. Check your output after changing headphones. The preview does not guarantee automatic rerouting or headphone detection.

## Files and controls

Preferences live in %LOCALAPPDATA%\Klavune\settings.json. Exit from the tray before editing or copying this file. Keep the startup option in sync using the app. Portable mode shares preferences with an installed copy. Restore defaults with Reset. Invalid JSON loads paused defaults and attempts a backup named settings.invalid.json.

Advanced file controls include pitch (0.65–1.5), variation (0–1 pitch and gain jitter), polyphony (1–48), category_gain (nine values from 0–1 in the order in docs/SOUNDPACK_FORMAT.md), excluded_keys (Windows virtual-key integers), stereo, volume and release_volume (0–1). Four sample variants still rotate at zero jitter. Use the Python importer in tools for custom audio.

Open apps/website/index.html directly to audition the same samples. benchmarks/listen.wav plays three seconds of each of the ten profiles.

## Development

On Windows x64 install Rust through rustup, MSVC Build Tools with Windows SDK or x64 GNU tools, Python 3.12 and NSIS 3. Use PowerShell 7 in the root. Run ./scripts/check.ps1 followed by ./scripts/package.ps1. For this checkout, scripts/env.ps1 selects the local GNU toolchain if present. With a standard Rust installation, cargo run --release -p klavune launches the app. See docs/RELEASE.md for generated assets and signing.

For removal use Windows Settings → Apps → Klavune → Uninstall. The uninstaller preserves preferences. For a portable copy disable startup, exit and delete the executable. Keep THIRD_PARTY_NOTICES.md alongside any local copy. No public release has been authorized.
