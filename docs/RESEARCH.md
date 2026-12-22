# Research notes • 22 December 2026

## Products and opportunities

| Product | Evidence and limits | Decision |
|---|---|---|
| [Clackety](https://github.com/hunvreus/clackety) | [Event code](https://github.com/hunvreus/clackety/blob/main/src/index.ts) tracks the pack held on press and ignores repeats and composing input. [Audio code](https://github.com/hunvreus/clackety/blob/main/src/audio.ts) uses sprite ranges, custom URL caching, gain, random rate and stereo gains. The README describes dynamic FLAC packs and a two-pack cache. The live domain returned 403. [Site source](https://github.com/hunvreus/clackety/blob/main/site/style.css) shows Source Sans 3, Plex, layered caps and a short press transition. | Pair phases, expose variation and make auditioning immediate. Use our own PCM and independent design. No rights assumed for any reference assets. |
| [Mechvibes](https://github.com/hainguyents13/mechvibes) | Current Rust/Dioxus version uses Raw Input and Rodio. Its [archived Electron version](https://github.com/hainguyents13/mechvibes-electron) is distinct. [Release notes](https://github.com/hainguyents13/mechvibes/releases) discuss input permissions and window reliability. | Keep a single input owner and a small on-demand settings UI. No claims about competitor RAM. |
| [Klack](https://www.reddit.com/r/apple/comments/129g98m) | Mac developer discussion describes independent down/up sounds. [Community feedback](https://www.reddit.com/r/macapps/comments/1icvtja/klack_v17_satisfying_sounds/) contains anecdotal timing and volume complaints. | Expose output selection, gain and direct comparisons. |
| [Bucklespring](https://github.com/zevv/bucklespring) | Model M nostalgia and per-key stereo playback. Code marked GPL-2.0. | Give wider keys a recognizable body. |
| [Monkeytype](https://github.com/monkeytypegame/monkeytype) | Web typing environment with a focused test surface. | Keep physical events inside a deliberate playground. |
| [KeyClack](https://keyclack.com/) | The site could not be verified in this session. | No inferred architecture or measured claims. |
| [KeyTone](https://github.com/LuSrackhall/KeyTone) | Existing software in this exact category. | Discard the initial brand. |

[Impact acoustics](https://pmc.ncbi.nlm.nih.gov/articles/PMC3155581/) supports modeling impulses with damped modes. Specific stem, spring, plate, cavity, foam and desk contributions here are artistic approximations. Human listening remains essential. [Raycast](https://www.raycast.com/) foregrounds the keyboard, [Linear](https://linear.app/) uses product views, [Nominal](https://nominal.so/) stages workflows and [Tabflux](https://www.tabflux.com/) organizes a sequence. [Arc](https://arc.net/) returned a shutdown page. Use one playable instrument and a concise scroll sequence.

## Naming

Considered Keytone, Klavune, Klavelle, Taptimbre, Capchord, Stemlilt, Keystave, Taploom, Keypeal, Thocklet, Clavora and Presswood. Klavune is the working label. A GitHub repository search returned zero for that spelling. [Registry lookup](https://rdap.verisign.com/com/v1/domain/klavune.com) returned a domain record. No domain or trademark clearance and no external registration. Check naming again before commercialization.

## Skills and sources

The OpenAI curated catalog was inspected with the local skill-installer. Project-local [Rust Skills 1.7.0](https://github.com/leonardomso/rust-skills/tree/0e94a9e517cb2539bfd30694f5d785f610c27374) was discovered through skills.sh and installed after inspection. Applied ownership, FFI safety comments, atomic ordering and release-profile guidance. Retained unwind for cleanup. [Anthropic frontend-design](https://github.com/anthropics/skills/tree/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/frontend-design) guided the original instrument layout. Preinstalled UI/UX Pro Max supplied focus and responsive guidance. No verified specialized audio or Windows Rust skill was needed. The technical references below fill those gaps.

[Microsoft Raw Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/raw-input), [registration](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerrawinputdevices), [key flags](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawkeyboard), [notification area](https://learn.microsoft.com/en-us/windows/win32/shell/notification-area), [CPAL](https://docs.rs/cpal/0.18.2/cpal/), [Rodio](https://docs.rs/rodio/latest/rodio/), [Kira](https://docs.rs/kira/latest/kira/), [Tauri](https://v2.tauri.app/concept/process-model/), [egui](https://docs.rs/egui/latest/egui/), [Slint](https://docs.slint.dev/latest/docs/slint/), [NSIS terms](https://nsis.sourceforge.io/License).
