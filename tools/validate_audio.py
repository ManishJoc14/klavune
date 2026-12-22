"""Offline, read-only checks. Source review must happen before registry edits."""
import datetime
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "assets/manifests/audio-assets.json"


def require(condition, label):
    if not condition:
        raise ValueError("Audio policy violation: " + label)


def digest(path):
    return hashlib.sha256((ROOT / path).read_bytes()).hexdigest()


def validate(data):
    sources, files, profiles = data["sources"], data["files"], data["profiles"]
    require(sources and profiles and data["tools"].strip(), "empty registry")
    require(data["recipe"] == "tools/recorded.py" and digest(data["recipe"]) == data["recipeSha256"], "recipe")
    require(data["clips"] == "docs/audio-analysis.json" and digest(data["clips"]) == data["clipIndexSha256"], "clip index")
    clips = iter(json.loads((ROOT / data["clips"]).read_text()))
    for key, source in sources.items():
        creator = source["creator"].strip()
        url = f"https://freesound.org/people/{creator}/sounds/{key}/"
        require(creator and source["sourceUrl"] == url and source["origin"] == "third-party", key)
        require(source["verificationStatus"] == "verified" and source["license"] == "CC0-1.0"
                and source["licenseUrl"] == "https://creativecommons.org/publicdomain/zero/1.0/"
                and source["commercialUseAllowed"] is True and source["redistributionAllowed"] is True
                and source["attributionRequired"] is False, key)
        datetime.date.fromisoformat(source["acquiredAt"])
        evidence = f"assets/recordings/{key}.txt"
        require(source["licenseEvidencePath"] == evidence and digest(evidence) == source["evidenceSha256"], evidence)
        text = (ROOT / evidence).read_text(encoding="utf8")
        require(text.splitlines()[:2] == [url, source["downloadUrl"]] and "publicdomain/zero/1.0/" in text, evidence)
        require(files[f"assets/recordings/{key}.mp3"]["source"] == key, key)
    suffixes = ".ktb .mp3 .wav .flac .ogg .opus .aac .m4a .webm .aif .aiff .wma .pcm .caf".split()
    actual = {p.relative_to(ROOT).as_posix() for folder in ["assets", "soundpacks", "apps", "crates"]
              for p in (ROOT / folder).rglob("*") if p.is_file() and p.suffix.lower() in suffixes
              and "node_modules" not in p.parts}
    require(actual == set(files), str(actual.symmetric_difference(files)))
    for path, entry in files.items():
        require(entry["source"] in sources and digest(path) == entry["sha256"], path)
        if not path.startswith("assets/recordings/"):
            require(profiles[Path(path).parent.name]["source"] == entry["source"], path)
    for name, profile in profiles.items():
        datetime.date.fromisoformat(profile["generatedAt"])
        require(profile["modifications"] and isinstance(profile["seed"], int), name)
        path = f"soundpacks/{name}/bank.ktb"
        require(path in files, path)
        meta = json.loads((ROOT / path).with_name("profile.json").read_text())
        require(meta["license"] == "CC0-1.0" and meta["source"] == profile["source"], name)
        bank = (ROOT / path).read_bytes()
        pos = 8
        require(bank[:pos] == b"KLAVUNE2", name)
        for _ in range(328):
            clip = next(clips)
            size = struct.unpack_from("<I", bank, pos)[0]
            pos += 4
            require(clip["profile"] == name and str(clip["source"]) == profile["source"]
                    and size == clip["frames"] and hashlib.sha256(bank[pos:pos+2*size]).hexdigest() == clip["sha256"], name)
            pos += 2*size
        require(pos == len(bank), name)
    require(next(clips, None) is None, "extra clips")
    print(f"Audio verified: {len(files)} files, {len(profiles)*328} clips, {len(sources)} sources")


if __name__ == "__main__":
    validate(json.loads(REGISTRY.read_text()))
