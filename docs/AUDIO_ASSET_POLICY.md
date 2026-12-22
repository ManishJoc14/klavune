# Audio Asset Licensing and Copyright Compliance

The application must remain eligible for commercial distribution, monetization, closed-source release, and distribution through application stores. All audio assets must comply with the following strict licensing policy.

## 1. Approved audio assets

Only use:

- Original, self-recorded audio assets.
- Original, procedurally generated audio assets.
- Verified CC0 1.0 Universal audio assets.

Official CC0 license reference:
https://creativecommons.org/publicdomain/zero/1.0/

## 2. Prohibited audio assets

Do not download, integrate, or bundle:

- Personal-use-only assets.
- MIT-licensed audio assets.
- CC BY or CC BY-SA audio assets.
- Non-commercial assets.
- Custom-licensed audio assets.
- Assets with missing or ambiguous licenses.
- Unauthorized recordings.
- Assets with unverifiable ownership.
- Audio extracted from proprietary applications, games, YouTube videos, or commercial sound libraries without permission.

Any other audio asset license requires explicit approval from the project owner.

This restriction applies specifically to audio assets. Software dependencies may use other appropriate licenses, provided their licensing obligations are reviewed and satisfied.

Do not confuse publicly available or freely downloadable assets with public-domain assets.

## 3. Research and acquire existing CC0 sound assets

Actively search for genuinely high-quality, realistic keyboard sound packs from legitimate sources.

### Mechvibes

https://mechvibes.com/sound-packs?category=realistic&license=CC0

- Explore available realistic CC0 keyboard sound packs.
- Inspect individual sound packs and their original sources.
- Do not blindly trust the website's license filter.
- Prioritize high-quality, acoustically distinct recordings.

### Freesound

https://freesound.org/

Search for verified CC0 recordings using terms such as:

- Mechanical keyboard
- Keyboard typing
- Keyboard key press
- Keyboard switch
- Creamy keyboard
- Thocky keyboard
- Clacky keyboard
- Spacebar
- Key release
- Typewriter
- Mechanical click
- Keyboard bottom out

### OpenGameArt

https://opengameart.org/

Explore relevant CC0 keyboard recordings and sound effects.

You may research additional legitimate sources, provided every acquired asset satisfies the same licensing requirements.

Do not limit your research to these three websites.

## 4. Asset verification requirements

Before integrating any third-party audio asset:

- Identify the original creator.
- Verify the actual license.
- Verify that the CC0 license applies to the audio files, not merely accompanying source code.
- Investigate whether the uploader is the original creator or has the necessary rights.
- Record the original source URL.
- Preserve available licensing evidence.
- Record the acquisition date.
- Calculate the SHA-256 file checksum.
- Document any modifications made to the original recording.

Reject suspicious reuploads, contradictory licensing claims, and assets whose ownership cannot reasonably be established.

Do not bypass authentication, download restrictions, or website terms.

If a suitable asset cannot be accessed or its licensing cannot be verified, report the limitation and create an original alternative.

## 5. Original audio generation

When suitable CC0 recordings are unavailable, generate original audio assets using procedural audio synthesis or other appropriately licensed tools.

Do not recreate sounds by copying, sampling, or modifying unauthorized recordings.

For generated assets, preserve:

- Generation scripts.
- Generation parameters.
- Random seeds, where applicable.
- Tools and libraries used.
- Generation date.
- Ownership information.
- Processing and modification history.

Verify the commercial usage rights of any audio-generation tools or services before using their outputs.

Do not automatically release project-owned original audio assets under CC0. The project owner retains applicable rights unless explicitly decided otherwise.

## 6. Centralized audio asset registry

Maintain a centralized, machine-readable registry for every bundled audio asset.

Suggested location:

`assets/manifests/audio-assets.json`

Example metadata for a third-party CC0 asset:

```json
{
  "id": "creamy-space-01",
  "name": "Creamy Spacebar",
  "origin": "third-party",
  "filePath": "assets/audio/cc0/creamy/space-01.wav",
  "creator": "Verified original creator",
  "sourceUrl": "Original asset URL",
  "license": "CC0-1.0",
  "licenseUrl": "https://creativecommons.org/publicdomain/zero/1.0/",
  "commercialUseAllowed": true,
  "redistributionAllowed": true,
  "attributionRequired": false,
  "verificationStatus": "verified",
  "licenseEvidencePath": "assets/licenses/evidence/creamy-space-01",
  "acquiredAt": "Actual acquisition date",
  "checksum": "Actual SHA-256 checksum",
  "modifications": []
}
```

Maintain appropriate provenance records for original recordings and procedurally generated assets as well.

Never fabricate creator names, source URLs, license information, checksums, ownership claims, or verification results.

## 7. Automated licensing validation

Implement an automated asset validation script and integrate it into the production build process.

The validation must reject:

- Unregistered audio assets.
- Assets with missing provenance metadata.
- Assets with unapproved licenses.
- Unverified third-party assets.
- Third-party assets without source URLs or licensing evidence.
- Assets with invalid or mismatched checksums.

Production builds must fail if bundled audio assets violate the licensing policy.

Automated validation must verify actual files and metadata. It must not automatically mark assets as verified or substitute for proper ownership investigation.

## 8. Audit existing audio assets

Inspect all audio assets already present in the repository.

For every existing asset:

- Establish its origin.
- Verify its licensing and ownership.
- Add its provenance information to the registry.
- Remove it from the distributable application if it does not satisfy the approved licensing policy.
- Replace rejected assets with verified CC0 or original alternatives.

Do not assume that existing assets are safe simply because they were included by a previous developer or coding agent.

## 9. Documentation and credits

Maintain the following documentation:

- `docs/AUDIO_ASSET_POLICY.md`
- `docs/AUDIO_PROVENANCE.md`
- `THIRD_PARTY_NOTICES.md`

Include an Audio Credits and Licenses section within the application.

Although CC0 does not require attribution, voluntarily credit original creators when their identities are available.

Clearly distinguish project-owned original sounds from third-party CC0 sounds.

## 10. Execution requirements

Do not merely create a research plan or document these requirements.

Actually research, acquire, verify, process, and integrate suitable audio assets into the existing application.

At completion, provide a summary containing:

- Audio assets acquired.
- Original source URLs.
- Verified licenses.
- Original sounds generated.
- Rejected or replaced assets and the reasons for rejection.
- Licensing validation results.
- Any unresolved ownership or licensing concerns.

**Final rule:** If an audio asset's licensing or ownership cannot reasonably be verified, do not use it. Generate an original alternative instead.

Prioritize audio quality, originality, and copyright compliance over the total number of available sound packs. The application must not depend on unauthorized third-party recordings for any of its bundled features.