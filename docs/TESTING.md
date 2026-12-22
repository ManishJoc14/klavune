# Validation record

Windows 11 x64, 22 December 2026. Source, artifacts and logs are local. The release remains a preview.

- Rust formatting, workspace check, strict Clippy and five Rust tests passed. Tests exercise malformed banks, overlapping devices and repeat suppression, silence, bounded overload and invalid settings.
- scripts/lifecycle.ps1 drives the actual release through Windows control messages with isolated preferences. Verified normal launch, profile changes without unintended mute, uniform mode, volume, mute, closing to tray, reopening via a second invocation, restart, malformed JSON fallback and exit. This caught COM reinitialization during synchronous messages. The fix swaps sample banks on the existing stream.
- scripts/inspect.ps1 captured benchmarks/desktop.png and exercised controls. The second pass accounts for 175% scaling. scripts/measure.ps1 measured the real output stream with synthetic activity. See PERFORMANCE.md. Smoke mode bypasses global keyboard registration.
- tools/analyze.py checked 288 samples against all four banks. tools/test_pack.py reproduced a bank and rejected eight malformed cases. Listening reel in benchmarks/listen.wav.
- scripts/install-test.ps1 performed a silent install, reinstall, hash comparison and removal in an isolated folder. It checks the uninstall entry and Start shortcut for removal. Run only without an existing Klavune installation.
- tools/site-test.cjs exercised local Edge at widths 1440, 1024, 768, 390 and 320, including reduced motion, touch, keyboard press and release, focus isolation, Web Audio context and decoding, sound selection, scene advance and download filename. See benchmarks/web-*.png. No test of actual speaker perception.
- Source review found no runtime network, clipboard, keyboard logging or text reconstruction path. No packet capture, full dependency vulnerability audit or independent privacy assessment was completed.

## Manual matrix before public release

Check sustained typing and physical chords across Notepad, VS Code, terminals, browsers, Office and messaging apps. Test Ctrl+Alt+M conflicts, a real excluded foreground process, app switching during held keys and multiple external keyboards. Repeat with elevated targets. Verify Explorer restart, real logon startup, sleep, wired and Bluetooth output changes, named-device loss and reconnect. Test Windows 10 and multiple monitors with different DPI. Review the keyboard with a screen reader and test other browsers. Collect a long soak, driver power trace, physical latency and listening review at matched levels. These checks remain open.
