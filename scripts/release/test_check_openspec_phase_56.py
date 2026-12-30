"""WinGet の配布確認は実際の公開後だけ記録できる。"""

from contextlib import chdir
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from archive_51 import git, verify_scope


CHANGE = "v0-22-56-winget-fork-sync"
RELEASE = Path(__file__).resolve().parent
VERSION = "0.22.56"
SPEC = Path("openspec/specs/release-verification/spec.md")
DELTA = "### Requirement: WinGet 申請前のフォーク同期\n\nPublisher SHALL verify the fork.\n"


class DistributionTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.change = self.root / "openspec/changes" / CHANGE
        self.change.mkdir(parents=True)
        self.tasks = self.change / "tasks.md"
        self.gate = self.root / "scripts/release/check-openspec-task-phase.py"
        self.gate.parent.mkdir(parents=True)
        for name in (self.gate.name, "check-openspec-task-completion.py"):
            shutil.copyfile(RELEASE / name, self.gate.parent / name)
        self.before = "".join(f"- [x] {n} task\n" for n in ("1.1", "1.2", "1.3", "1.4", "2.1"))
        self.pending = "- [ ] 2.2 verify publication\n"
        self.tasks.write_text(self.before + self.pending, encoding="utf-8")

    def test_release_phase(self):
        for version, expected in ((VERSION, CHANGE), ("0.22.560", "")):
            out = subprocess.check_output([sys.executable, "-B", str(self.gate), "--required-change", version])
            self.assertEqual(out.decode().strip(), expected)
        for mode in ("pr-bootstrap", "release-artifact-pending", "strict", "post-release-evidence"):
            pre = mode in ("pr-bootstrap", "release-artifact-pending")
            for text, allowed in (
                (self.before + self.pending, pre),
                (self.before + self.pending.replace("[ ]", "[x]"), not pre),
                (self.before.replace("[x]", "[ ]", 1) + self.pending, False),
                (self.before, False), (self.before + self.pending * 2, False),
            ):
                with self.subTest(mode=mode, tasks=text):
                    self.tasks.write_text(text, encoding="utf-8")
                    result = subprocess.run(
                        [sys.executable, "-B", str(self.gate), VERSION, CHANGE, mode, str(self.tasks)],
                        capture_output=True,
                    )
                    self.assertEqual(result.returncode == 0, allowed, result.stderr)

    def test_only_completed_archive_selects_the_evidence_mode(self):
        command = ["bash", str(RELEASE / "select-pr-readiness-mode.sh"),
                   f"release/v{VERSION}-public-release-evidence", VERSION, "pr-bootstrap"]
        self.assertNotEqual(subprocess.run(command, cwd=self.root, capture_output=True).returncode, 0)
        self.change.rename(self.root / "archived")
        self.assertEqual(subprocess.check_output(command, cwd=self.root).strip(), b"post-release-evidence")

    @staticmethod
    def commit():
        git("add", ".")
        git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
            "-c", "commit.gpgsign=false", "commit", "-qm", "test")
        return git("rev-parse", "HEAD").decode().strip()

    def test_only_the_published_requirement_can_be_appended(self):
        with chdir(self.root):
            git("init", "-q")
            delta = self.change / SPEC.relative_to("openspec")
            delta.parent.mkdir(parents=True)
            delta.write_text("## ADDED Requirements\n\n" + DELTA, encoding="utf-8")
            SPEC.parent.mkdir(parents=True)
            original = "## Requirements\n\n### Requirement: Existing\n\nKeep this.\n"
            SPEC.write_text(original, encoding="utf-8")
            source = self.commit()
            archived = Path("openspec/changes/archive") / f"2026-12-30-{CHANGE}"
            archived.parent.mkdir()
            self.change.rename(archived)
            tasks = archived / "tasks.md"
            completed = self.before + self.pending.replace("[ ]", "[x]")
            tasks.write_text(completed, encoding="utf-8")
            expected = original + "\n" + DELTA
            SPEC.write_text(expected, encoding="utf-8")
            self.commit()
            self.assertEqual(verify_scope(source, CHANGE), tasks)
            for spec, body in ((expected + "extra\n", completed), (DELTA, completed),
                               (expected, completed + "extra\n")):
                SPEC.write_text(spec, encoding="utf-8")
                tasks.write_text(body, encoding="utf-8")
                self.commit()
                with self.assertRaises(ValueError):
                    verify_scope(source, CHANGE)
