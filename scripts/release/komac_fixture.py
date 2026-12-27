"""Komac の生成物と提出結果を分けて検査する単体テスト用コマンド。"""

import hashlib
import json
import os
from pathlib import Path
import sys


IDENTIFIER = "HiroyukiFuruno.katana-desktop"
OLD = "https://github.com/HiroyukiFuruno"
OWNER = "https://github.com/yukiyukiyukihiro"
SHA256 = hashlib.sha256(b"test artifact").hexdigest().upper()
RECEIPT = "Successfully created microsoft/winget-pkgs#12345"


def generate(args, mode):
    assert "--exit" in args and "--submit" not in args
    if mode == "generation-failure":
        raise SystemExit(17)
    if mode == "missing-manifest":
        return
    if mode == "generation-receipt":
        print(RECEIPT)
    name, version = args[1], args[args.index("--version") + 1]
    directory = Path(args[args.index("--output") + 1]) / name / version
    directory.mkdir(parents=True)
    notes = args[args.index("--release-notes-url") + 1]
    url = args[args.index("--urls") + 1]
    sha = "F" * 64 if mode == "wrong-digest" else SHA256
    if mode == "wrong-msi":
        url = url.replace(version, "0.22.42")
    if mode == "wrong-notes":
        notes = notes.replace(version, "0.22.42")
    common = [f"PackageIdentifier: {name}", f"PackageVersion: {version}"]
    installer = ["Installers:", "- Architecture: x64", f"  InstallerUrl: {url}", f"  InstallerSha256: {sha}"]
    if mode == "duplicate-installer":
        installer.extend(installer[1:])
    locale = ["PackageLocale: en-US", f"PublisherUrl: {OLD}", f"PublisherSupportUrl: {OLD}/KatanA/issues",
              f"PackageUrl: {OLD}/KatanA", f"LicenseUrl: {OLD}/KatanA/blob/HEAD/LICENSE",
              f"ReleaseNotesUrl: {notes}", "Description: keep this text"]
    if mode == "duplicate-url":
        locale.append(f"PublisherUrl: {OLD}")
    language = "ja-JP" if mode == "wrong-locale" else "en-US"
    for suffix, kind, fields in [
        ("", "version", [f"DefaultLocale: {language}"]),
        (".installer", "installer", installer),
        (".locale.en-US", "defaultLocale", locale),
    ]:
        lines = common + fields + [f"ManifestType: {kind}", ""]
        (directory / f"{name}{suffix}.yaml").write_bytes("\r\n".join(lines).encode())


def submit(args, mode):
    assert "--yes" in args
    if mode == "create-ref-failure":
        print(os.environ["WINGET_GH_TOKEN"], file=sys.stderr)
        print("HiroyukiFuruno does not have the correct permissions to execute `CreateRef`", file=sys.stderr)
        raise SystemExit(1)
    if mode in ("unconfirmed", "generation-receipt"):
        return
    if mode == "invalid-receipt":
        print(f"Could not confirm: {RECEIPT}")
        return
    directory = Path(args[1]) / IDENTIFIER / "0.22.43"
    locale = next(directory.glob("*.locale.en-US.yaml")).read_bytes()
    for key, tail in [("PublisherUrl", ""), ("PublisherSupportUrl", "/KatanA/issues"),
                      ("PackageUrl", "/KatanA"), ("LicenseUrl", "/KatanA/blob/HEAD/LICENSE")]:
        assert f"{key}: {OWNER}{tail}\r\n".encode() in locale
    assert f"PackageIdentifier: {IDENTIFIER}\r\n".encode() in locale
    assert b"Description: keep this text\r\n" in locale
    installer = next(directory.glob("*.installer.yaml")).read_bytes()
    assert f"InstallerSha256: {SHA256}\r\n".encode() in installer
    assert f"InstallerUrl: {OWNER}/KatanA/releases/download/v0.22.43/KatanA-windows-x86_64.msi\r\n".encode() in installer
    print(RECEIPT)


if __name__ == "__main__":
    args = sys.argv[1:]
    with Path(os.environ["KOMAC_LOG"]).open("a") as output:
        print(json.dumps([arg for arg in args if arg != os.environ["WINGET_GH_TOKEN"]]), file=output)
    mode = os.environ["KOMAC_MODE"]
    if args[0] == "list" and mode == "lookup-failure":
        raise SystemExit(17)
    if args[0] == "update":
        generate(args, mode)
    if args[0] == "submit":
        submit(args, mode)
