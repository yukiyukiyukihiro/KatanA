"""Linux でも DMG 内の実行ファイルと親ディレクトリを照合する。"""

from __future__ import annotations

import re
import subprocess
import tempfile
from pathlib import Path

from artifact_bytes import ArtifactIdentityError, compare, digest, regular

_MODE = re.compile(r"^[dl-][rwx-]{9}$")
_EXECUTABLES = {
    "KatanA": "main_sha256",
    "kdv-office-worker": "sidecar_sha256",
}


def _listing_records(raw: bytes) -> list[tuple[str, str | None]]:
    records = []
    path = mode = None
    for line in raw.decode("utf-8", errors="strict").splitlines() + [""]:
        if line.startswith("Path = "):
            if path is not None:
                records.append((path, mode))
            path, mode = line[7:], None
        elif line.startswith("Mode = "):
            mode = line[7:]
        elif not line and path is not None:
            records.append((path, mode))
            path = mode = None
    return records


def _members(raw: bytes) -> dict[str, str]:
    records = _listing_records(raw)
    result = {}
    for path, mode in records:
        if mode is None and "/" not in path:
            continue
        if path in result:
            raise ArtifactIdentityError(f"duplicate DMG member: {path}")
        result[path] = mode if mode and _MODE.fullmatch(mode) else "?"
    return result


def _target_paths(members: dict[str, str]) -> dict[str, str]:
    found = {}
    for name in _EXECUTABLES:
        suffix = f"KatanA Desktop.app/Contents/MacOS/{name}"
        paths = [path for path in members if path == suffix or path.endswith("/" + suffix)]
        if len(paths) != 1:
            raise ArtifactIdentityError(f"missing or duplicate DMG executable: {name}")
        if members[paths[0]] != "-rwxr-xr-x":
            raise ArtifactIdentityError(f"invalid DMG executable mode: {name}")
        found[name] = paths[0]
    roots = {path[: -len("KatanA Desktop.app/Contents/MacOS/" + name)]
             for name, path in found.items()}
    if len(roots) != 1:
        raise ArtifactIdentityError("DMG executables have different roots")
    root = next(iter(roots))
    if not re.fullmatch(r"KatanA Desktop [0-9]+\.[0-9]+\.[0-9]+/", root):
        raise ArtifactIdentityError("unexpected DMG volume")
    if not members.get(root[:-1], "").startswith("d"):
        raise ArtifactIdentityError("invalid DMG root")
    for relative in (
        "KatanA Desktop.app",
        "KatanA Desktop.app/Contents",
        "KatanA Desktop.app/Contents/MacOS",
    ):
        path = root + relative
        mode = members.get(path)
        if mode is None or mode[0] != "d":
            raise ArtifactIdentityError(f"missing or non-directory DMG parent: {path}")
    return found


def _extract_digest(path: Path, member: str) -> str:
    with tempfile.TemporaryFile() as stream:
        subprocess.run(
            ["7zz", "e", "-so", "-spd", str(regular(path)), member],
            stdout=stream, stderr=subprocess.PIPE, check=True, timeout=120,
        )
        stream.seek(0)
        return digest(stream)


def check_dmg(path: Path, target: dict) -> None:
    archive = regular(path)
    try:
        listing = subprocess.run(
            ["7zz", "l", "-slt", "-spd", str(archive)],
            check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120,
        ).stdout
        if b"\nType = Dmg\n" not in listing or b"\nType = HFS\n" not in listing:
            raise ArtifactIdentityError("expected a DMG with HFS contents")
        members = _members(listing)
        paths = _target_paths(members)
        for name, field in _EXECUTABLES.items():
            compare(_extract_digest(archive, paths[name]), target, field, f"DMG/{name}")
    except (OSError, UnicodeError, subprocess.SubprocessError) as error:
        raise ArtifactIdentityError(f"DMG inspection failed: {error}") from error
