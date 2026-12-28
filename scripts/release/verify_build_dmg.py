"""署名済みの Mac 配布物をネイティブで検証し、Linux が再検査する生成記録と結ぶ。"""

import sys
from pathlib import Path

from document_host_io import decode, read, require
from generated_asset_identity import file_digest, manifest_metadata, module


def verify(manifest: Path, dmg: Path) -> None:
    record = decode(read(manifest))
    targets, _ = manifest_metadata("macos", record, record["version"])
    require(dmg.name.endswith(".dmg") and dmg.name in record["assets"], "unexpected disk image")
    require(targets["macos-arm64"] == targets["macos-x86_64"], "expected a universal macOS app")
    require(record["assets"][dmg.name]["sha256"] == file_digest(dmg), "disk image changed")
    native = module("_native_dmg", "check-published-artifact-identity.py")
    native.check_dmg(dmg, targets["macos-arm64"])


if __name__ == "__main__":
    verify(Path(sys.argv[1]), Path(sys.argv[2]))
