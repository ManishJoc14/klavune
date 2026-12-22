# Windows performance report for 0.1.0 • 22 December 2026

Measured on Windows 11 Home Single Language 10.0.26300, Intel i5-11300H, eight logical processors. Rust 1.100.1 x86_64-pc-windows-gnu, release opt-level 3, full LTO, one codegen unit, stripped, unwind. One app process. Decimal MB.

| State | Working set | Private working set | Private commit | CPU | Input idle | Longest measured render |
|---|---:|---:|---:|---:|---:|---:|
| Tray idle | 18.09 MB | 3.72 MB | 4.44 MB | 0.00% | 49 ms | 0.0309 ms |
| Synthetic activity | 18.08 MB | 3.71 MB | 4.42 MB | 0.195% | 42 ms | 0.3551 ms |
| Settings open | 19.81 MB | 3.84 MB | 4.56 MB | 0.097% | 43 ms | 0.0203 ms |

scripts/measure.ps1 starts three separate eight-second smoke runs with global input and hotkey registration skipped. The active timer requests a synthetic space press and release together every 50 ms. Each run produced 802 callbacks, 48 kHz stereo, zero reported queue drops. CPU uses process CPU time delta divided by elapsed time and eight CPUs over about four seconds after 900 ms warmup. A zero delta is below the measurement resolution. Working set and private commit are process snapshots. Private working set comes from the Windows formatted process counter. Raw results in benchmarks/{idle,active,ui}.json. The UI comparison uses a fresh tray process as baseline. WaitForInputIdle is a startup proxy, not time to first sound.

The background sample falls below 20 MB and above the 10 MB stretch target. Synthetic CPU falls below 1%. The callback cadence averages about 10 ms. Render time excludes driver buffering, device latency and physical input. The 15 ms end-to-end goal remains unverified. No sustained power, underrun or overnight memory measurements. The stream stays open at idle and may prevent audio hardware sleep.

The offline final mixer processed 10,000 triggers and 480,000 frames in 206.058 ms, including neither device nor input. Initial bank decode took 1.952 ms. Peak absolute output was 0.308721. See benchmarks/mixer.json. On an earlier revision one run at opt-level s took 272.935 ms (4,282,368 bytes) and level 3 took 214.774 ms (4,355,072 bytes). Machine load varied. This single comparison motivated keeping level 3 and is insufficient for a speedup claim.

Final unsigned portable executable 4,377,600 bytes. NSIS installer 2,933,274 bytes, below 25 MB. Use scripts/measure.ps1 on a quiet system with headphones at a comfortable volume to reproduce. It plays synthetic samples. For physical latency record the switch and wired output on separate synchronized channels with a controlled actuator. Report median and tail latency separately by device.
