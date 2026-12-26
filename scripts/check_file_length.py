"""指定した Git 上の版または作業ツリーから、改行なしの最終行を含めて物理行数を数える。"""
from pathlib import Path
from hashlib import sha256
import json
import os
import stat
import subprocess
import sys

LIMIT = 200
EXTENSIONS = set("""
.rs .py .rb .sh .bash .zsh .ps1 .js .ts .tsx .jsx .mjs .mts .cjs .astro .css .html
.inc .h .mm .cc .cpp .c .m .hpp .swift .just .tf .wgsl .wxs .wxi .dockerfile
.fish .cmd .bat .psm1 .go .lua .cts .vue .svelte .java .kt .kts .cxx .cs .sql
""".split())


def git(*args):
    return subprocess.check_output(["git", *args])


def workspace_paths(base):
    if base == "--all":
        return git("ls-files", "-z", "--cached", "--others", "--exclude-standard")
    return (git("diff", "HEAD", "--name-only", "--no-renames", "-z", "--diff-filter=AMT", "--")
            + git("ls-files", "-z", "--others", "--exclude-standard"))


def workspace_files(base):
    for name in os.fsdecode(workspace_paths(base)).split("\0"):
        path = Path(name)
        if not name or not implementation(path):
            continue
        try:
            mode = path.lstat().st_mode
        except FileNotFoundError:
            continue  # 作業中に削除された追跡ファイルはインデックスに残る。
        if stat.S_ISREG(mode):
            yield name, path.read_bytes()


def selected_objects(base):
    if not base.strip("0"):
        for entry in git("ls-tree", "-rz", "HEAD").split(b"\0"):
            if entry:
                header, name = entry.split(b"\t", 1)
                yield os.fsdecode(name), header.split()[2]
        return
    revision = ("--cached",) if base == "--staged" else (base, "HEAD")
    raw = git("diff", *revision, "--raw", "--no-abbrev", "--no-renames", "-z", "--diff-filter=AMT", "--")
    if not raw:
        return
    entries = iter(raw.removesuffix(b"\0").split(b"\0"))
    for header in entries:
        # 変更後のオブジェクトIDを使い、検査途中での作業ツリーやインデックスの変更と切り離す。
        yield os.fsdecode(next(entries)), header.split()[3]


def read_blob(process, oid):
    process.stdin.write(oid + b"\n")
    process.stdin.flush()
    header = process.stdout.readline().split()
    if len(header) != 3 or header[:2] != [oid, b"blob"] or not header[2].isdigit():
        raise ValueError(f"unexpected git cat-file header: {header!r}")
    size = int(header[2])
    data = process.stdout.read(size)
    if len(data) != size or process.stdout.read(1) != b"\n":
        raise ValueError(f"incomplete git object: {oid!r}")
    return data


def git_files(base):
    objects = [(name, oid) for name, oid in selected_objects(base) if implementation(Path(name))]
    if not objects:
        return
    # 本文を一つずつ受け取り、全ファイル分のメモリ確保とファイルごとのプロセス起動を避ける。
    with subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as process:
        for name, oid in objects:
            yield name, read_blob(process, oid)
    if process.returncode:
        raise subprocess.CalledProcessError(process.returncode, process.args)


def approved_library(name, data):
    if not name.startswith("vendor/"):
        return False
    approvals = Path(__file__).parent / "ci/external-library-lines.json"
    pinned = json.loads(approvals.read_text(encoding="utf-8"))["sha256"]
    return pinned.get(name) == sha256(data).hexdigest()


def implementation(path):
    # バックアップを重ねても、元の実装ファイルと同じ基準で数える。
    name = path.name.lower().rstrip("~")
    while name.endswith((".bak", ".backup", ".old", ".orig", ".tmp")):
        name = name.rsplit(".", 1)[0].rstrip("~")
    return (Path(name).suffix in EXTENSIONS
            or path.parts[0] == ".githooks"
            or name in {"justfile", "makefile", "dockerfile", "openspec"}
            or name.startswith(("dockerfile.", "makefile.")))


def check(base):
    failures = []
    files = workspace_files(base) if base in {"--all", "--worktree"} else git_files(base)
    for name, data in files:
        count = len(data.splitlines())
        if count > LIMIT and not approved_library(name, data):
            failures.append(f"{name}: {count} > {LIMIT}")
    for failure in failures:
        print(failure, file=sys.stderr)
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(check(sys.argv[1] if len(sys.argv) > 1 else "--worktree"))
