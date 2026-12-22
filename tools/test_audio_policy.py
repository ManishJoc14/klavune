"""Negative tests use in-memory changes, never rewrite the reviewed evidence."""
import json
from validate_audio import REGISTRY, validate

for field, value in [("license", "CC-BY-4.0"), ("verificationStatus", "pending"),
                     ("sourceUrl", ""), ("creator", ""), ("licenseEvidencePath", ""),
                     ("evidenceSha256", "0"*64), ("checksum", ""), ("unregistered", None)]:
    data = json.loads(REGISTRY.read_text())
    if field == "checksum":
        data["files"]["soundpacks/blue/bank.ktb"]["sha256"] = value
    elif field == "unregistered":
        del data["files"]["soundpacks/blue/bank.ktb"]
    else:
        data["sources"]["499773"][field] = value
    try:
        validate(data)
    except ValueError:
        print("Rejected", field)
    else:
        raise RuntimeError("Accepted invalid " + field)
