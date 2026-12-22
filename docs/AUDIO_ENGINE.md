# Recorded banks • 0.3.0

Run python tools/recorded.py with numpy, scipy and soundfile. The sources are CC0 and locally archived. The generator ranks isolated hits by background and tail energy, then separates fuller and brighter events by spectral power. Actual physical keys and press phases are unknown. Roles and pitch ranges are authored for Klavune. Two distinct press and two distinct return takes cover 64 slots including letters, digits, Delete, both Alt keys, arrows and the numpad. Nine shared classes retain four takes per phase. Enter and Space layer a delayed stabilizer. Obsidian and Midnight are separate treatments of the same Topre session. The engine staggers same-buffer arrivals by 34 source frames per voice up to 136 frames, maps horizontal placement to stereo and limits rate jitter to 1.2 percent at default variation. Uniform mode bypasses key identity. Custom legacy banks keep class mappings.

Listen to benchmarks/listen.wav for three seconds per profile in order. This is a comparison mix, not a device recording. The earlier demo is benchmarks/v02.wav.

## Earlier synthesis

# Sound design and playback

tools/generate.py synthesizes mono 48 kHz PCM16 from deterministic seeds. Version 0.2 uses fundamental frequencies of 540, 330, 820 and 430 Hz with decay constants of 10, 16, 8 and 7 ms. Each impact excites nine damped, detuned modes. A band-limited contact burst, secondary hit, soft saturation and DC blocker shape the attack. Wide keys add a stabilizer strike. Crystal adds an extra snap. Release raises the pitch and shortens the decay. These parameters are artistic approximations.

tools/analyze.py checks the WAV and bank data. The dominant bins of the first default down samples are 492, 352, 820 and 398 Hz. Full results are in docs/spectra.json and docs/audio-analysis.json. Compare benchmarks/previous.wav and benchmarks/listen.wav at the same volume. Both use Velvet, Obsidian, Crystal and Midnight in order. Human listening review is pending.

The desktop picks a different variant for each consecutive trigger in a class and phase. It applies pitch and gain jitter, interpolates at the output rate, pans with equal-power gains, smooths master volume and applies x/(1+abs(x)). Inactive voices are skipped. At saturation a rotating slot is replaced. Stealing can truncate a tail. Profile changes silence old voices and clear held state, so a held key has no mismatched release. Mouse preview triggers both phases together. Actual input separates them. The audio engine supports float32 and signed/unsigned 16-bit streams. Channels beyond the first two are silent.
