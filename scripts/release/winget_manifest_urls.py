"""Set KatanA's canonical WinGet URLs before submitting the generated manifests."""

import re
import sys
from pathlib import Path

PACKAGE_ID = "HiroyukiFuruno.katana-desktop"
PUBLISHER_URL = "https://github.com/yukiyukiyukihiro"
PACKAGE_URL = PUBLISHER_URL + "/KatanA"
URLS = {
    "PublisherUrl": PUBLISHER_URL,
    "PublisherSupportUrl": PACKAGE_URL + "/issues",
    "PackageUrl": PACKAGE_URL,
    "LicenseUrl": PACKAGE_URL + "/blob/HEAD/LICENSE",
}


def read_scalar(text: str, key: str) -> str:
    matches = re.findall(rf"^{key}:[ \t]*([^\r\n]*)", text, re.MULTILINE)
    if len(matches) != 1:
        raise ValueError(f"expected exactly one {key}")
    return matches[0].strip()


def normalize(directory: Path, package_id: str, version: str) -> None:
    if package_id != PACKAGE_ID:
        raise ValueError("unexpected WinGet package")
    expected = {
        f"{package_id}.yaml": "version",
        f"{package_id}.installer.yaml": "installer",
        f"{package_id}.locale.en-US.yaml": "defaultLocale",
    }
    files = [path for path in directory.rglob("*") if path.is_file() and path.suffix.lower() == ".yaml"]
    if len(files) != len(expected) or {path.name for path in files} != set(expected):
        raise ValueError("expected exactly one KatanA installer, version and en-US manifest")
    if len({path.parent for path in files}) != 1:
        raise ValueError("expected all KatanA manifests in one version directory")
    locale_path = next(path for path in files if path.name.endswith(".locale.en-US.yaml"))
    for path in files:
        text = path.read_bytes().decode("utf-8")
        manifest_type = expected[path.name]
        for field, value in (
            ("PackageIdentifier", package_id),
            ("PackageVersion", version),
            ("ManifestType", manifest_type),
        ):
            if read_scalar(text, field) != value:
                raise ValueError(f"unexpected {field} in {manifest_type} manifest")

    text = locale_path.read_bytes().decode("utf-8")
    if read_scalar(text, "PackageLocale") != "en-US":
        raise ValueError("unexpected default locale")
    for key, value in URLS.items():
        if not read_scalar(text, key):
            raise ValueError(f"empty {key}")
        text = re.sub(rf"^{key}:[^\r\n]*", f"{key}: {value}", text, flags=re.MULTILINE)
    locale_path.write_bytes(text.encode("utf-8"))


if __name__ == "__main__":
    try:
        normalize(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
    except (OSError, ValueError) as error:
        sys.exit(f"WinGet manifest check failed: {error}")
