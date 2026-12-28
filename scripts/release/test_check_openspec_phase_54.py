"""v0.22.54 の公開段階と Linux デスクトップ連携の保管範囲を検査する。"""

from contextlib import chdir
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from archive_51 import DESKTOP_HEADER, git, verify_scope


CHANGE = "v0-22-54-linux-desktop-integration"
RELEASE = Path(__file__).resolve().parent
TASKS = ("1.1", "1.2", "1.3", "2.1", "2.2", "2.3")
DELTA = "## ADDED Requirements\n\n### Requirement: Linux desktop integration\n\nThe desktop integration SHALL remain available.\n"


class Phase54Tests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        scripts = self.root / "scripts/release"
        scripts.mkdir(parents=True)
        for name in ("check-openspec-task-phase.py", "check-openspec-task-completion.py", "archive_51.py"):
            shutil.copyfile(RELEASE / name, scripts / name)
        self.tasks = self.root / "openspec/changes" / CHANGE / "tasks.md"
        self.tasks.parent.mkdir(parents=True)

    def write_tasks(self, pending=()):
        pending = set(pending)
        self.tasks.write_text("".join(
            f"- [{' ' if task in pending else 'x'}] {task} requirement\n" for task in TASKS
        ), encoding="utf-8")

    def check(self, mode, pending=(), *, version="0.22.54", change=CHANGE):
        self.write_tasks(pending)
        return subprocess.run(
            [sys.executable, "-B", str(self.root / "scripts/release/check-openspec-task-phase.py"),
             version, change, mode, str(self.tasks)],
            capture_output=True, text=True, cwd=self.root,
        ).returncode

    def test_preflight_finds_the_exact_change_even_without_tasks(self):
        gate = self.root / "scripts/release/check-openspec-task-phase.py"
        for version, expected in (("0.22.54", CHANGE), ("0.22.540", "")):
            output = subprocess.check_output(
                [sys.executable, "-B", str(gate), "--required-change", version], text=True
            )
            self.assertEqual(output.strip(), expected)

    def test_only_publication_task_may_remain_open_before_release(self):
        for mode in ("pr-bootstrap", "release-artifact-pending"):
            self.assertEqual(self.check(mode, ("2.3",)), 0)
            for task in TASKS[:-1]:
                with self.subTest(mode=mode, task=task):
                    self.assertNotEqual(self.check(mode, (task,)), 0)

    def test_strict_and_post_release_require_every_task(self):
        for mode in ("strict", "post-release-evidence"):
            self.assertEqual(self.check(mode), 0)
            self.assertNotEqual(self.check(mode, ("2.3",)), 0)

    def test_wrong_binding_and_task_shape_are_rejected(self):
        self.assertNotEqual(self.check("pr-bootstrap", version="0.22.53"), 0)
        self.assertNotEqual(self.check("pr-bootstrap", change=CHANGE + "-other"), 0)
        self.tasks.write_text("- [x] 1.1 requirement\n" * 2, encoding="utf-8")
        result = subprocess.run(
            [sys.executable, "-B", str(self.root / "scripts/release/check-openspec-task-phase.py"),
             "0.22.54", CHANGE, "pr-bootstrap", str(self.tasks)],
            capture_output=True, text=True, cwd=self.root,
        )
        self.assertNotEqual(result.returncode, 0)

    def test_archive_scope_preserves_source_and_allows_only_23_completion(self):
        with chdir(self.root):
            git("init", "-q")
            self.write_tasks(("2.3",))
            source_tasks = self.tasks.read_bytes()
            (self.tasks.parent / "design.md").write_text("design\n", encoding="utf-8")
            delta_path = self.tasks.parent / "specs/linux-desktop-integration/spec.md"
            delta_path.parent.mkdir(parents=True)
            delta_path.write_text(DELTA, encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "source")
            source = git("rev-parse", "HEAD").decode().strip()

            archive = Path("openspec/changes/archive") / f"2026-12-28-{CHANGE}"
            archive.parent.mkdir(parents=True)
            self.tasks.parent.rename(archive)
            (archive / "tasks.md").write_bytes(
                source_tasks.replace(b"- [ ] 2.3 ", b"- [x] 2.3 ", 1)
            )
            spec = Path("openspec/specs/linux-desktop-integration/spec.md")
            spec.parent.mkdir(parents=True)
            spec.write_text(DESKTOP_HEADER + DELTA.removeprefix("## ADDED Requirements\n\n").strip() + "\n",
                            encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "archive")
            self.assertEqual(verify_scope(source, CHANGE), archive / "tasks.md")

            synced = spec.read_bytes()
            spec.write_bytes(synced + b"unreviewed\n")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "bad-spec")
            with self.assertRaisesRegex(ValueError, "desktop requirements differ"):
                verify_scope(source, CHANGE)
            spec.write_bytes(synced)

            (archive / "design.md").write_text("changed\n", encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "bad-design")
            with self.assertRaises(ValueError):
                verify_scope(source, CHANGE)

            (archive / "design.md").write_text("design\n", encoding="utf-8")
            (archive / "tasks.md").write_text(
                (archive / "tasks.md").read_text(encoding="utf-8").replace(
                    "- [x] 2.2 ", "- [ ] 2.2 ", 1
                ), encoding="utf-8"
            )
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "bad-task")
            with self.assertRaises(ValueError):
                verify_scope(source, CHANGE)


if __name__ == "__main__":
    unittest.main()
