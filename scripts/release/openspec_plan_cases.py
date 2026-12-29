"""契約用のOpenSpec未公開計画fixture。"""

from contextlib import chdir
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import unittest

from archive_51 import git
from automatic_publication_scope import preserved_archive
from openspec_plan_scope import plans_only


ROOT = Path(__file__).resolve().parents[2]
SCOPE = ROOT / ".github/scripts/check-docs-change-scope.sh"
BASE_FILES = {
    "Cargo.toml": '[workspace.package]\nversion = "0.22.55"\n',
    "openspec/project.md": "# Project\n",
    "openspec/changes/adopt-kme-in-katana/proposal.md": "# Adopt\n",
    "openspec/changes/future-preview-driven-local-editing/tasks.md": "- [ ] next\n",
}


class PlanScopeTests(unittest.TestCase):
    def setUp(self):
        self.temp = self.enterContext(TemporaryDirectory())
        self.enterContext(chdir(self.temp))
        git("init", "-q", "-b", "master")
        for path, text in BASE_FILES.items():
            self.write(path, text)
        self.commit("base")
        self.before = git("rev-parse", "HEAD").decode().strip()

    def write(self, path, text):
        target = Path(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def commit(self, message="change"):
        git("add", ".")
        git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "-c", "commit.gpgsign=false",
            "commit", "-qm", message)

    def scope(self, expected=True):
        after = git("rev-parse", "HEAD").decode().strip()
        self.assertEqual(plans_only(git, self.before, after), expected)
        self.assertEqual(preserved_archive(git, self.before, after), expected)
        output = Path(".git/github-output")
        output.write_text("", encoding="utf-8")
        env = os.environ | {
            "BASE_SHA": self.before,
            "GITHUB_OUTPUT": str(output),
            "PR_NUMBER": "0",
            "HEAD_REPOSITORY": "fixture/repo",
            "GITHUB_REPOSITORY": "fixture/repo",
        }
        subprocess.run(["bash", str(SCOPE)], check=True, env=env,
                       capture_output=True, text=True)
        result = output.read_text(encoding="utf-8") if output.exists() else ""
        self.assertEqual("docs_only=true\n" in result, expected)

    def test_new_version_plan_and_project_are_docs_only(self):
        root = Path("openspec/changes/v0-23-0-example")
        for name in ("proposal.md", "design.md", "tasks.md", "generation.md",
                     "specs/demo/spec.md"):
            self.write(str(root / name), "# plan\n")
        self.write(str(root / ".openspec.yaml"), "schema: spec-driven\ncreated: 2026-12-29\n")
        self.write("openspec/project.md", "# Updated project\n")
        self.write("openspec/changes/adopt-kme-in-katana/proposal.md", "# Revised\n")
        self.commit()
        self.scope()

    def test_deletion_and_rename_of_plan_are_docs_only(self):
        self.write("openspec/changes/v0-23-0-example/proposal.md", "# plan\n")
        self.commit()
        self.before = git("rev-parse", "HEAD").decode().strip()
        git("mv", "openspec/changes/v0-23-0-example/proposal.md",
            "openspec/changes/v0-23-0-example/design.md")
        self.commit()
        self.scope()
        self.before = git("rev-parse", "HEAD").decode().strip()
        Path("openspec/changes/v0-23-0-example/design.md").unlink()
        self.commit("delete plan")
        self.scope()

    def test_old_unknown_archive_and_formal_spec_are_not_plans(self):
        cases = (
            "openspec/changes/v0-22-55-old/proposal.md",
            "openspec/changes/v0-22-54-old/tasks.md",
            "openspec/changes/v0-23-0-example/verification.md",
            "openspec/changes/not-a-version/proposal.md",
            "openspec/changes/archive/2026-12-29-v0-23-0-example/tasks.md",
            "openspec/specs/demo/spec.md",
        )
        for path in cases:
            with self.subTest(path=path):
                self.write(path, "# invalid\n")
                self.commit(path)
                self.scope(False)
                self.before = git("rev-parse", "HEAD").decode().strip()

    def test_mixed_metadata_mode_symlink_and_empty_diff_fail(self):
        self.write("openspec/changes/v0-23-0-example/proposal.md", "# plan\n")
        self.write("README.md", "product\n")
        self.commit("mixed")
        self.scope(False)
        self.before = git("rev-parse", "HEAD").decode().strip()
        self.write("openspec/changes/v0-23-0-example/.openspec.yaml", "schema: wrong\n")
        self.commit("metadata")
        self.scope(False)
        self.before = git("rev-parse", "HEAD").decode().strip()
        os.chmod("openspec/changes/v0-23-0-example/proposal.md", 0o755)
        self.commit("executable")
        self.scope(False)
        self.before = git("rev-parse", "HEAD").decode().strip()
        target = Path("openspec/changes/v0-23-0-example/tasks.md")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.symlink_to("proposal.md")
        self.commit("symlink")
        self.scope(False)
        self.assertFalse(plans_only(git, self.before, self.before))


if __name__ == "__main__":
    unittest.main()
