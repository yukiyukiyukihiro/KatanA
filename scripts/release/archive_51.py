"""公開済みの版と OpenSpec の保管だけを行う PR の差分を照合する。"""

from datetime import date
import os
from pathlib import Path
import re
import runpy
import subprocess

from postpublication_source_binding import REPOSITORY

VERSION = "0.22.51"
CHANGE = "v0-22-51-dependency-refresh"
PREVIEW = "v0-22-53-repair-fullscreen-sidebar-html-scroll"
PREVIEW_SPECS = ("workspace-shell", "html-file-preview")
DESKTOP = "v0-22-54-linux-desktop-integration"
DESKTOP_SPEC = Path("openspec/specs/linux-desktop-integration/spec.md")
DESKTOP_HEADER = (
    "# linux-desktop-integration Specification\n\n## Purpose\n\n"
    "Linux のシステム配色の取得と支援技術からの操作を維持する。\n\n## Requirements\n\n"
)
TABS = "v0-22-55-bound-document-tabs"
WINGET = "v0-22-56-winget-fork-sync"
DISTRIBUTION_SPEC = Path("openspec/specs/release-verification/spec.md")
SHELL_SPEC = Path("openspec/specs/workspace-shell/spec.md")
PUBLICATION_TASK = {PREVIEW: "3.2", DESKTOP: "2.3", TABS: "2.2", WINGET: "2.2"}
BRANCH = f"release/v{VERSION}-public-release-evidence"
CHANGES = Path("openspec/changes")
SPEC = Path("openspec/specs/desktop-release-integrity/spec.md")


def git(*args: str) -> bytes:
    return subprocess.check_output(["git", *args], timeout=30)


def verify_scope(source: str, change=CHANGE, *, revision="HEAD") -> Path:
    specs = {SPEC}
    if change == "v0-22-52-release-backlog":
        specs.add(DISTRIBUTION_SPEC)
    elif change == WINGET:
        specs = {DISTRIBUTION_SPEC}
    elif change == PREVIEW:
        specs = {Path("openspec/specs") / name / "spec.md" for name in PREVIEW_SPECS}
    elif change == DESKTOP:
        specs = {DESKTOP_SPEC}
    elif change == TABS:
        specs = {SHELL_SPEC}
    elif change != CHANGE:
        raise ValueError("unregistered release archive")
    active = CHANGES / change
    archive = CHANGES / "archive"
    candidates = list(archive.glob(f"*-{change}"))
    if active.exists() or active.is_symlink() or len(candidates) != 1:
        raise ValueError("expected exactly one archived change and no active copy")
    archived = candidates[0]
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}-" + change, archived.name):
        raise ValueError("invalid archive directory name")
    date.fromisoformat(archived.name[:10])
    paths = [Path(os.fsdecode(p)) for p in git(
        "ls-tree", "-rz", "--name-only", source, "--", str(active)
    ).split(b"\0") if p]
    originals = {path.relative_to(active) for path in paths}
    if Path("tasks.md") not in originals:
        raise ValueError("release tag lacks the original tasks")
    expected = set(paths) | {archived / path for path in originals} | specs
    actual = {Path(os.fsdecode(p)) for p in git(
        "diff", "--name-only", "-z", "--no-renames", source, revision
    ).split(b"\0") if p}
    if actual != expected:
        raise ValueError("only the full archive and spec synchronization are permitted")
    for path in [*specs, *(archived / p for p in originals)]:
        if path.resolve() != path.absolute() or not path.is_file():
            raise ValueError(f"invalid record path: {path}")
        if git("show", f"HEAD:{path}") != path.read_bytes():
            raise ValueError(f"uncommitted record: {path}")
        if change in PUBLICATION_TASK and not git("ls-tree", "HEAD", "--", str(path)).startswith(b"100644 blob "):
            raise ValueError(f"invalid file mode: {path}")
    for path in originals - {Path("tasks.md")}:
        if git("show", f"{source}:{active / path}") != (archived / path).read_bytes():
            raise ValueError(f"archived source changed: {path}")
    tasks = archived / "tasks.md"
    if change in PUBLICATION_TASK:
        original = git("show", f"{source}:{active / 'tasks.md'}")
        task = PUBLICATION_TASK[change]
        pending = f"- [ ] {task} ".encode()
        if original.count(pending) != 1 or original.replace(pending, f"- [x] {task} ".encode()) != tasks.read_bytes():
            raise ValueError("expected only a publication task completion mark")
    if change == DESKTOP:
        verify_desktop_spec(source, archived)
    if change == TABS:
        verify_rail_spec(source, archived)
    if change == WINGET:
        verify_winget_spec(source, archived)
    return tasks


def verify_winget_spec(source, archived):
    original = git("show", f"{source}:{DISTRIBUTION_SPEC}")
    delta = (archived / DISTRIBUTION_SPEC.relative_to("openspec")).read_bytes()
    header = b"## ADDED Requirements\n\n"
    title = "### Requirement: WinGet 申請前のフォーク同期\n".encode()
    if title in original or not delta.startswith(header + title) or delta.count(b"### Requirement: ") != 1:
        raise ValueError("expected only the WinGet synchronization requirement")
    expected = original.rstrip() + b"\n\n" + delta.removeprefix(header).rstrip() + b"\n"
    if DISTRIBUTION_SPEC.read_bytes() != expected:
        raise ValueError("WinGet requirements differ from the published source")


def verify_rail_spec(source, archived):
    original = git("show", f"{source}:{SHELL_SPEC}")
    delta = (archived / SHELL_SPEC.relative_to("openspec")).read_bytes()
    header = b"## MODIFIED Requirements\n\n"
    title = b"### Requirement: Right preview rail geometry\n"
    if original.count(title) != 1 or not delta.startswith(header + title) or delta.count(b"### Requirement: ") != 1:
        raise ValueError("expected only the preview rail requirement")
    before, _, following = original.partition(title)
    _, boundary, rest = following.partition(b"\n### Requirement: ")
    suffix = b"\n" + boundary + rest if boundary else b"\n"
    if SHELL_SPEC.read_bytes() != before + delta.removeprefix(header).rstrip() + suffix:
        raise ValueError("workspace requirements differ from the published source")


def verify_desktop_spec(source, archived):
    if git("ls-tree", source, "--", str(DESKTOP_SPEC)):
        raise ValueError("desktop specification already existed at publication")
    delta = (archived / DESKTOP_SPEC.relative_to("openspec")).read_bytes()
    header = b"## ADDED Requirements\n\n"
    if not delta.startswith(header + b"### Requirement: "):
        raise ValueError("unexpected desktop specification")
    expected = DESKTOP_HEADER.encode() + delta.removeprefix(header).strip() + b"\n"
    if DESKTOP_SPEC.read_bytes() != expected:
        raise ValueError("desktop requirements differ from the published source")


def archived_maintenance(version: str) -> bool:
    if (version not in {"0.22.52", "0.22.53", "0.22.54", "0.22.55", "0.22.56"} or os.environ.get("KATANA_ARCHIVED_MAINTENANCE") != "true"
            or os.environ.get("GITHUB_ACTIONS") != "true"
            or os.environ.get("GITHUB_EVENT_NAME") != "pull_request"):
        return False
    if version != "0.22.52" and not os.environ.get("GITHUB_HEAD_REF", "").startswith("release/ci-maintenance-"):
        return False
    # 呼び出し元のモード指定だけで保管記録を採用せず、同じイベントと作業ツリーを照合する。
    scope = runpy.run_path(str(Path(__file__).with_name("check-maintenance-scope.py")))
    scope["validate"]()
    return True


def preview_records(source: str, revision: str) -> Path:
    tasks = verify_scope(source, PREVIEW, revision=revision)
    # 保管時の移動だけでなく、両仕様に公開時の追加要件だけが同期されたことを確かめる。
    for name in PREVIEW_SPECS:
        relative = Path("specs") / name / "spec.md"
        spec = Path("openspec") / relative
        original = git("show", f"{source}:{spec}")
        delta = (tasks.parent / relative).read_bytes()
        header = b"## ADDED Requirements\n\n"
        if not delta.startswith(header + b"### Requirement: "):
            raise ValueError("unexpected preview specification")
        expected = original.rstrip() + b"\n\n" + delta.removeprefix(header).strip() + b"\n"
        if spec.read_bytes() != expected:
            raise ValueError("formal requirements differ")
    return tasks


def published_tasks(version=VERSION, change=CHANGE) -> Path:
    if (version, change) not in {
        (VERSION, CHANGE), ("0.22.52", "v0-22-52-release-backlog"),
        ("0.22.53", PREVIEW), ("0.22.54", DESKTOP), ("0.22.55", TABS), ("0.22.56", WINGET),
    }:
        raise ValueError("unexpected archive and version")
    branch = os.environ.get("GITHUB_HEAD_REF") or git("branch", "--show-current").decode().strip()
    ci_followup = (version == "0.22.52" and re.fullmatch(r"release/ci-[a-z0-9][a-z0-9-]*", branch)
                   and os.environ.get("GITHUB_ACTIONS") == "true"
                   and os.environ.get("GITHUB_EVENT_NAME") == "pull_request"
                   and os.environ.get("RELEASE_CONTROL_ONLY") == "true")
    verify_merged_archive = ci_followup or archived_maintenance(version)
    if not verify_merged_archive and branch != f"release/v{version}-public-release-evidence":
        raise ValueError("wrong release evidence branch")
    tag = f"v{version}"
    source = subprocess.check_output(
        ["gh", "api", f"repos/{REPOSITORY}/commits/{tag}", "--jq", ".sha"],
        text=True, timeout=60,
    ).strip()
    if not re.fullmatch("[a-f0-9]{40}", source):
        raise ValueError("invalid published source")
    if git("rev-parse", "--verify", f"refs/tags/{tag}^{{commit}}").decode().strip() != source:
        raise ValueError("published tag differs from local tag")
    git("merge-base", "--is-ancestor", source, "HEAD")
    if verify_merged_archive:
        from archive_product_scope import archive_revision, verify_records
        base = os.environ["RELEASE_BASE_SHA"]
        if change == PREVIEW:
            return preview_records(source, archive_revision(source, base))
        if change in (DESKTOP, TABS, WINGET):
            return verify_scope(source, change, revision=archive_revision(source, base))
        return verify_records(source, archived_base=base)
    return verify_scope(source, change)
