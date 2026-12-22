# Klavune development conventions
Read PROGRESS.md before changing the project. The desktop Rust app is the primary deliverable.
Never record, reconstruct, log, persist, or transmit input. Only transient physical key state is allowed.
Keep the callback free of allocation, locks, logging, disk access and final Arc drops.
Use original audio or verified CC0 source recordings only; never copy competitor samples. Regenerate with tools/recorded.py.
Use bounded queues and fixed voices. Never swallow input. Register Raw Input once per process.
Windows FFI stays in apps/desktop/src/platform.rs; document unsafe invariants.
Run scripts/check.ps1; record actual results and limitations. No invented benchmarks.
Use project-local skills in .agents/skills. Do not publish or distribute without authorization.
The provisional brand is not commercially cleared. Source and generated assets are private pending owner licensing.
