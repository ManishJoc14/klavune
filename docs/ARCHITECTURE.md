# Architecture

One user-session process owns a hidden top-level Win32 window, a visible notification icon, the Raw Input registration and a CPAL output stream. A named local mutex guards duplicate launches. A second invocation asks the first window to open settings. Destroying settings releases its controls. The message loop sleeps in GetMessage. Explorer's TaskbarCreated message adds the icon again.

apps/desktop/src/platform.rs isolates Win32. Thread-local state uses checked borrowing to prevent aliasing on nested dispatch. Device operations requested by child controls are posted to the root to leave synchronous message dispatch before COM calls. Windows sends key events independently of audio rendering. Closing the process unregisters input and the shortcut and drops stream and GDI resources.

crates/sound-core holds validated settings, a 64-entry transient held set, the bank decoder and mixer. apps/desktop/src/audio.rs connects those types to CPAL. Controls use atomics. The event queue owns up to 256 small values. Overflow drops the new sound without blocking input. A generation number rejects stale events on mute and profile change. The UI builds a replacement bank, publishes the newest one through a single-slot queue and reclaims retired banks outside the callback. A one-shot timer performs cleanup. No database, server or IPC service.

The static site uses its own Web Audio implementation and the identical PCM data via tools/site.py. It has no app bridge. The two mixers differ in dynamics, stereo and timing.
