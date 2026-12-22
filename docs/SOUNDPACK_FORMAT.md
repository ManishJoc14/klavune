# Version 1 local pack

Create a flat directory containing profile.json and canonical WAV files. Start with a copy of apps/website/public/audio/velvet and add soundpacks/velvet/profile.json. Run python tools/import_pack.py PATH to validate. Add --install to replace the current user's custom bank, then restart Klavune and choose Custom. Remove %LOCALAPPDATA%\Klavune\custom.ktb after selecting a built-in sound to remove it. The importer requires Python. No archive or downloader is involved.

Minimal manifest

    {"schemaVersion":1,"name":"Practice","author":"Your name","license":"Your terms","sounds":{"default":{"down":["press.wav"],"up":["release.wav"]}}}

One to four variants per phase cycle to fill four slots. Missing classes and missing non-default phases inherit default mappings. The order for category_gain and the binary bank is default, space, enter, backspace, shift, tab, escape, arrows, function. Letters, numbers and ordinary keypad keys share default. Metadata and generator settings are descriptive. They cannot execute code. Per-key WAV overrides beyond these classes are future work.

Use mono 48,000 Hz signed little-endian PCM16, 44-byte RIFF header, 2 to 24,000 frames and zero endpoints. ASCII letters, digits, underscore and hyphen only before .wav. Only direct regular files, no links, traversal or device names. The compiler reads at most 65,536 manifest bytes and 48,044 bytes per WAV. It emits the eight-byte KEYTONE1 legacy magic followed by 72 records with a little-endian u32 frame count and PCM. Down precedes up. Maximum bank 3,456,296 bytes. The runtime validates count, bounds, magic and exact exhaustion. It never resolves manifest paths. Use only sounds you have rights to.

The built-in KLAVUNE2 format appends 64 groups of four PCM records after the first 72. Order is listed in tools/recorded.py. Each group stores two down takes followed by two up takes. The custom compiler emits the original 72-record format.
