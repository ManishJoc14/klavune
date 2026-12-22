# Design decisions

| Model | Runtime and packaging | Cost and uncertainty |
|---|---|---|
| Native Win32 in Rust | One executable, one stream, settings controls destroyed on close. See the measured report. | Most manual work for DPI, painting, accessibility and native message handling. |
| Rust plus Tauri v2 | WebView2 can simplify rich layouts. Browser process and bridge lifecycle depend on when the view is created and destroyed. | Additional dependencies and runtime testing. No local benchmark. |
| Separate settings process | Full UI teardown on exit, independent toolkit. | More startup and IPC paths to secure and test, extra binary and version coordination. No local benchmark. |

All three could use the same mixer. Only the native prototype was measured. Win32 met the short background target. Slint and egui offer flexible rendering at the cost of another toolkit. windows-sys supplies ABI bindings, CPAL wraps WASAPI and the mixer controls allocation and voice limits directly. Rodio and Kira offer higher-level playback and effects beyond what the small PCM bank needs. JSON plus Serde provides strict defaults and a readable file. Registry access is per-user. No async runtime, persistent service or named pipe.

NSIS supports a compact per-user install. WiX adds MSI authoring and Inno Setup requires another installer tool. The offline website uses semantic HTML, CSS, JavaScript and Web Audio. A static local file makes a directly playable deliverable without a Next.js build or hosting. Native transitions and Web Animations cover the switch story without a 3D runtime. Trade-off is that all four base64 strings are present on the page. Only the chosen bank is decoded.
