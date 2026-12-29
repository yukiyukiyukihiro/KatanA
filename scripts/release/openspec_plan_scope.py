"""将来計画と配布記録を、作業ツリーに依存せず Git 上で区別する。"""

from datetime import date
import re
import subprocess
import sys
import tomllib


# 版未定の既存計画には、公開後の調査記録と区別できる名前だけを使う。
UNVERSIONED = {
    "adopt-kme-in-katana", "establish-kme-markdown-platform",
    "extract-katana-ui-widget", "future-preview-driven-local-editing",
    "v9_9_9-technical-debt",
}
PLAN = re.compile(
    r"openspec/changes/([^/]+)/"
    r"(?:(?:proposal|design|tasks|generation)\.md|\.openspec\.yaml|specs/[a-z0-9-]+/spec\.md)"
)


def future_plan(path, current):
    if path == "openspec/project.md":
        return True
    match = PLAN.fullmatch(path)
    if not match:
        return False
    name = match.group(1)
    if name in UNVERSIONED:
        return True
    version = re.fullmatch(r"v([0-9]+)-([0-9]+)-([0-9]+)-[a-z][a-z0-9-]*", name)
    return bool(version and tuple(map(int, version.groups())) > current)


def metadata(git, blob):
    text = git("cat-file", "blob", blob).decode()
    match = re.fullmatch(r"schema: spec-driven\ncreated: ([0-9]{4}-[0-9]{2}-[0-9]{2})\n?", text)
    return bool(match and date.fromisoformat(match.group(1)))


def plans_only(git, before, after):
    try:
        data = git("diff", "--raw", "--no-abbrev", "--no-renames", "-z", before, after, "--")
        if not data:
            return False
        fields = data.decode().split("\0")
        if fields.pop() or len(fields) % 2:
            return False
        manifest = tomllib.loads(git("show", f"{before}:Cargo.toml").decode())
        version = manifest["workspace"]["package"]["version"]
        if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
            return False
        current = tuple(map(int, version.split(".")))
        for header, path in zip(fields[::2], fields[1::2]):
            old, new, source, target, status = header.split()
            # リネームも削除元と追加先の両方を検査し、リンクや実行権限を認めない。
            if (old, new, status) not in {
                (":100644", "100644", "M"), (":000000", "100644", "A"), (":100644", "000000", "D"),
            } or not future_plan(path, current):
                return False
            if path.endswith("/.openspec.yaml"):
                if status != "A" and not metadata(git, source):
                    return False
                if status != "D" and not metadata(git, target):
                    return False
        return True
    except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError):
        return False


if __name__ == "__main__":
    def git(*args):
        return subprocess.check_output(["git", *args], timeout=30)

    sys.exit(0 if plans_only(git, sys.argv[1], "HEAD") else 1)
