"""v0.22.55 の文書タブ修正と公開前後の保管範囲を検査する。"""

from contextlib import chdir
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from archive_51 import git, verify_scope


CHANGE = "v0-22-55-bound-document-tabs"
RELEASE = Path(__file__).resolve().parent
TASKS = ("1.1", "1.2", "1.3", "1.4", "2.1", "2.2")
ORIGINAL = "### Requirement: Right preview rail geometry\n\nThe workspace SHALL keep its rail visible."
BASE_SPEC = "# workspace-shell Specification\n\n## Requirements\n\n### Requirement: Existing shell\n\nThe shell SHALL remain usable.\n\n" + ORIGINAL + "\n\n### Requirement: Cursor\n\nThe cursor SHALL match the action.\n"
MODIFIED = "## MODIFIED Requirements\n\n### Requirement: Right preview rail geometry\n\nThe workspace SHALL keep the preview rail inside the viewport.\n"


class Phase55Tests(unittest.TestCase):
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

    def check(self, mode, pending=(), *, version="0.22.55", change=CHANGE):
        self.write_tasks(pending)
        return subprocess.run(
            [sys.executable, "-B", str(self.root / "scripts/release/check-openspec-task-phase.py"),
             version, change, mode, str(self.tasks)],
            capture_output=True, text=True, cwd=self.root,
        ).returncode

    def test_preflight_finds_only_the_exact_v55_change(self):
        gate = self.root / "scripts/release/check-openspec-task-phase.py"
        for version, expected in (("0.22.55", CHANGE), ("0.22.550", "")):
            output = subprocess.check_output(
                [sys.executable, "-B", str(gate), "--required-change", version], text=True
            )
            self.assertEqual(output.strip(), expected)

    def test_only_publication_task_may_remain_open_before_release(self):
        for mode in ("pr-bootstrap", "release-artifact-pending"):
            self.assertEqual(self.check(mode, ("2.2",)), 0)
            self.assertNotEqual(self.check(mode), 0)
            for task in TASKS[:-1]:
                with self.subTest(mode=mode, task=task):
                    self.assertNotEqual(self.check(mode, (task, "2.2")), 0)

    def test_strict_and_post_release_require_every_task(self):
        for mode in ("strict", "post-release-evidence"):
            self.assertEqual(self.check(mode), 0)
            self.assertNotEqual(self.check(mode, ("2.2",)), 0)

    def test_wrong_binding_and_task_shape_are_rejected(self):
        self.assertNotEqual(self.check("pr-bootstrap", version="0.22.54"), 0)
        self.assertNotEqual(self.check("pr-bootstrap", change=CHANGE + "-other"), 0)
        self.tasks.write_text("- [x] 1.1 requirement\n" * 2, encoding="utf-8")
        result = subprocess.run(
            [sys.executable, "-B", str(self.root / "scripts/release/check-openspec-task-phase.py"),
             "0.22.55", CHANGE, "pr-bootstrap", str(self.tasks)],
            capture_output=True, text=True, cwd=self.root,
        )
        self.assertNotEqual(result.returncode, 0)

    def test_archive_requires_exact_tag_diff_and_only_right_rail_sync(self):
        with chdir(self.root):
            git("init", "-q")
            self.write_tasks(("2.2",))
            delta_path = self.tasks.parent / "specs/workspace-shell/spec.md"
            delta_path.parent.mkdir(parents=True)
            delta_path.write_text(MODIFIED, encoding="utf-8")
            main_spec = Path("openspec/specs/workspace-shell/spec.md")
            main_spec.parent.mkdir(parents=True)
            main_spec.write_text(BASE_SPEC, encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "source")
            source = git("rev-parse", "HEAD").decode().strip()

            archive = Path("openspec/changes/archive") / f"2026-12-28-{CHANGE}"
            archive.parent.mkdir(parents=True)
            self.tasks.parent.rename(archive)
            (archive / "tasks.md").write_text(
                (archive / "tasks.md").read_text(encoding="utf-8").replace(
                    "- [ ] 2.2 ", "- [x] 2.2 ", 1
                ), encoding="utf-8"
            )
            expected = BASE_SPEC.replace(ORIGINAL, MODIFIED.split("\n\n", 1)[1].strip())
            main_spec.write_text(expected, encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "archive")
            self.assertEqual(verify_scope(source, CHANGE), archive / "tasks.md")

            main_spec.write_text(expected.replace("Cursor", "Unrelated"), encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "unrelated")
            with self.assertRaises(ValueError):
                verify_scope(source, CHANGE)

            main_spec.write_text(BASE_SPEC, encoding="utf-8")
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "missing")
            with self.assertRaises(ValueError):
                verify_scope(source, CHANGE)


if __name__ == "__main__":
    unittest.main()
