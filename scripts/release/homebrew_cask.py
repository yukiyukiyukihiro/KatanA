"""同一の公開タグから、通常版と版指定の両 OS 対応 Cask を生成する。"""

import re
import sys
from string import Template


CASK = Template("""cask "$token" do
  version "$version"

  on_macos do
    sha256 "$mac"
    url "$base/$dmg"

    depends_on macos: :ventura

    app "KatanA Desktop.app"

    # 署名済みの macOS アプリに対する従来の処理を維持する。
    postflight_steps do
      run "/usr/bin/xattr", args: ["-cr", "{{appdir}}/KatanA Desktop.app"]
    end

    zap trash: [
      "~/Library/Caches/com.katana.desktop",
      "~/Library/Preferences/com.katana.desktop.plist",
    ]
  end

  on_linux do
    sha256 "$linux"
    url "$base/$tar"

    depends_on arch: :x86_64

    binary "KatanA", target: "katana-desktop"
    binary "kdv-office-worker"
  end

  name "KatanA Desktop"
  desc "Markdown viewer with live preview, Mermaid diagrams and syntax highlighting"
  homepage "$repo"
${livecheck}end""")
LIVECHECK = """
  livecheck do
    url :url
    strategy :github_latest
  end
"""
REPO = "https://github.com/yukiyukiyukihiro/KatanA"


def render(tag, mac, dmg, linux, tar, kind):
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError("expected a release tag")
    version = tag[1:]
    if dmg != f"KatanA-Desktop-{version}.dmg" or tar != "KatanA-linux-x86_64.tar.gz":
        raise ValueError("expected the macOS and Linux assets for this release")
    for digest in (mac, linux):
        if not re.fullmatch(r"[a-fA-F0-9]{64}", digest) or not int(digest, 16):
            raise ValueError("a nonzero 64-character SHA256 is required for each asset")
    if kind not in ("versioned", "latest"):
        raise ValueError("invalid Cask variant")
    latest = kind == "latest"
    return CASK.substitute(
        version=version, token="katana-desktop" if latest else f"katana-desktop@{version}",
        mac=mac.lower(), linux=linux.lower(), base=f"{REPO}/releases/download/{tag}",
        dmg=dmg, tar=tar, repo=REPO, livecheck=LIVECHECK if latest else "",
    )


if __name__ == "__main__":
    try:
        print(render(*sys.argv[1:]))
    except ValueError as error:
        sys.exit(str(error))
