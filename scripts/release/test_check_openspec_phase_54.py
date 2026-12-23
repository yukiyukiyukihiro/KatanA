"""v0.22.54 の画面検査を公開後へ持ち越せないことを検査する。"""
from contextlib import chdir
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


from archive_51 import git, verify_scope


CHANGE = "v0-22-54-repair-fullscreen-sidebar-html-scroll"
RELEASE = Path(__file__).resolve().parent
TASKS = ("1.1", "1.2", "1.3", "1.4", "2.1", "2.2", "2.3", "3.1", "3.2")


class PreviewReleaseTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        scripts = self.root / "scripts/release"
        scripts.mkdir(parents=True)
        self.gate = scripts / "check-openspec-task-phase.py"
        for name in (self.gate.name, "check-openspec-task-completion.py"):
            shutil.copyfile(RELEASE / name, scripts / name)
        self.tasks = self.root / "openspec/changes" / CHANGE / "tasks.md"
        self.tasks.parent.mkdir(parents=True)

    def check(self, mode, pending="", *, ids=TASKS, suffix="", version="0.22.54", change=CHANGE):
        self.tasks.write_text("".join(
            f"- [{' ' if task == pending else 'x'}] {task} requirement\n" for task in ids
        ) + suffix)
        return subprocess.run(
            [sys.executable, "-B", str(self.gate), version, change, mode, str(self.tasks)],
            capture_output=True, text=True,
        ).returncode

    def test_only_publication_may_remain_open(self):
        for mode in ("pr-bootstrap", "release-artifact-pending"):
            self.assertEqual(self.check(mode, "3.2"), 0)
            for task in TASKS[:-1]:
                with self.subTest(mode=mode, task=task):
                    self.assertNotEqual(self.check(mode, task), 0)

    def test_missing_duplicate_and_unresolved_feedback(self):
        self.assertNotEqual(self.check("pr-bootstrap", ids=TASKS[1:]), 0)
        self.assertNotEqual(self.check("pr-bootstrap", ids=TASKS + ("1.4",)), 0)
        self.assertNotEqual(self.check("pr-bootstrap", suffix="- [ ] feedback\n"), 0)
        self.assertNotEqual(self.check("pr-bootstrap", version="0.22.53"), 0)
        self.assertNotEqual(self.check("pr-bootstrap", change=CHANGE + "-other"), 0)

    def test_completed_release_requires_every_task(self):
        for mode in ("strict", "post-release-evidence"):
            self.assertNotEqual(self.check(mode, "3.2"), 0)
            self.assertEqual(self.check(mode), 0)

    def test_archive_keeps_the_reviewed_requirements(self):
        def commit():
            git("add", ".")
            git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")

        with chdir(self.root):
            git("init", "-q")
            self.tasks.write_text("- [ ] 3.2 publish\n")
            commit()
            source = git("rev-parse", "HEAD").decode().strip()
            archive = Path("openspec/changes/archive") / f"2026-12-24-{CHANGE}"
            archive.parent.mkdir()
            self.tasks.parent.rename(archive)
            for name in ("workspace-shell", "html-file-preview"):
                spec = Path("openspec/specs") / name / "spec.md"
                spec.parent.mkdir(parents=True)
                spec.write_text("requirements\n")
            archived = archive / "tasks.md"
            archived.write_text("- [x] 3.2 publish\n")
            commit()
            self.assertEqual(verify_scope(source, CHANGE), archived)
            archived.write_text("- [x] 3.2 edited\n")
            commit()
            with self.assertRaisesRegex(ValueError, "task"):
                verify_scope(source, CHANGE)


if __name__ == "__main__":
    unittest.main()
