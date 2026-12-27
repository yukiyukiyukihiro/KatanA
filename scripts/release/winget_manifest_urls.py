"""Set KatanA's canonical WinGet URLs before submitting the generated manifests."""

import hashlib
import re
import sys
from pathlib import Path

PACKAGE_ID = "HiroyukiFuruno.katana-desktop"
PUBLISHER_URL = "https://github.com/yukiyukiyukihiro"
PACKAGE_URL = PUBLISHER_URL + "/KatanA"
MSI = "KatanA-windows-x86_64.msi"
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


def check_installer(text: str, version: str, artifact: Path) -> None:
    # 送信側で生成された値を信用せず、公開した MSI と突き合わせる。
    expected = f"{PACKAGE_URL}/releases/download/v{version}/{MSI}"
    if artifact.name != MSI or read_scalar(text, "  InstallerUrl") != expected:
        raise ValueError("unexpected installer URL")
    if read_scalar(text, "- Architecture") != "x64":
        raise ValueError("unexpected installer architecture")
    with artifact.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    if read_scalar(text, "  InstallerSha256").lower() != digest:
        raise ValueError("installer digest mismatch")


def normalize(directory: Path, package_id: str, version: str, artifact: Path) -> None:
    if package_id != PACKAGE_ID or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("unexpected WinGet package")
    expected = {
        f"{package_id}.yaml": "version",
        f"{package_id}.installer.yaml": "installer",
        f"{package_id}.locale.en-US.yaml": "defaultLocale",
    }
    files = [path for path in directory.rglob("*") if path.is_file() and path.suffix.lower() in {".yml", ".yaml"}]
    if len(files) != len(expected) or {path.name for path in files} != set(expected):
        raise ValueError("expected exactly one KatanA installer, version and en-US manifest")
    if len({path.parent for path in files}) != 1 or any(path.is_symlink() for path in files):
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
        if manifest_type == "installer":
            check_installer(text, version, artifact)
        if manifest_type == "version" and read_scalar(text, "DefaultLocale") != "en-US":
            raise ValueError("unexpected default locale reference")

    text = locale_path.read_bytes().decode("utf-8")
    if read_scalar(text, "PackageLocale") != "en-US":
        raise ValueError("unexpected default locale")
    if read_scalar(text, "ReleaseNotesUrl") != f"{PACKAGE_URL}/releases/tag/v{version}":
        raise ValueError("unexpected release notes URL")
    for key, value in URLS.items():
        if not read_scalar(text, key):
            raise ValueError(f"empty {key}")
        text = re.sub(rf"^{key}:[^\r\n]*", f"{key}: {value}", text, flags=re.MULTILINE)
    locale_path.write_bytes(text.encode("utf-8"))


if __name__ == "__main__":
    try:
        normalize(Path(sys.argv[1]), sys.argv[2], sys.argv[3], Path(sys.argv[4]))
    except (OSError, ValueError) as error:
        sys.exit(f"WinGet manifest check failed: {error}")
