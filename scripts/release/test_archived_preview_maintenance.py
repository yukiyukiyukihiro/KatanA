"""公開済みの画面仕様と保守 PR の関係を、独立した Git 履歴で検査する。"""

import json
import os
from pathlib import Path
import subprocess
import unittest

from archive_51 import PREVIEW
import test_maintenance_scope as fixture


VERSION = "0.22.53"
BRANCH = "release/ci-maintenance-winget-metadata"
SPECS = ("workspace-shell", "html-file-preview")


class PreviewMaintenance(unittest.TestCase):
    def setUp(self):
        case = self.case = fixture.MaintenanceScopeTests()
        self.addCleanup(case.doCleanups)
        case.setUp()
        case.write(fixture.WORKFLOW, "on:\n  pull_request:\n    paths-ignore:\n      - 'scripts/**'\n")
        case.write("Cargo.toml", f'[workspace.package]\nversion = "{VERSION}"\n')
        case.write("CHANGELOG.md", f"## [{VERSION}]\n")
        case.write("bin/gh", '#!/bin/sh\nif [ "$1" = api ]; then echo "$SOURCE_SHA"; '
                   'else echo "$FIXTURE_RELEASE"; fi\n', executable=True)
        active = Path("openspec/changes") / PREVIEW
        case.write(active / "tasks.md", "- [ ] 3.2 publish\n")
        self.specs = {}
        for name in SPECS:
            spec = Path("specs") / name / "spec.md"
            case.write(active / spec, f"## ADDED Requirements\n\n### Requirement: {name}\nnew\n")
            case.write(Path("openspec") / spec, "original\n")
            self.specs[Path("openspec") / spec] = f"original\n\n### Requirement: {name}\nnew\n"
        self.source = case.commit("published")
        case.git("update-ref", f"refs/tags/v{VERSION}", self.source)
        self.archive = Path("openspec/changes/archive") / f"2026-12-27-{PREVIEW}"
        (case.root / self.archive.parent).mkdir()
        (case.root / active).rename(case.root / self.archive)
        case.write(self.archive / "tasks.md", "- [x] 3.2 publish\n")

    def prepare(self):
        case = self.case
        for name, text in self.specs.items():
            case.write(name, text)
        self.base = case.commit("merge archive")
        case.write("scripts/release/sync-winget.sh", "echo prepared\n")
        self.head = case.commit("registry maintenance")
        event = case.root / ".git" / "pr.json"
        event.write_text(json.dumps({
            "repository": case.repo,
            "pull_request": {
                "base": {"ref": "master", "repo": case.repo, "sha": self.base},
                "head": {"ref": BRANCH, "repo": case.repo, "sha": self.head},
            },
        }))
        self.environment = os.environ | {
            "GITHUB_REPOSITORY": fixture.OWNER, "GITHUB_HEAD_REF": BRANCH,
            "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "pull_request",
            "GITHUB_EVENT_PATH": str(event), "RELEASE_BASE_SHA": self.base,
            "RELEASE_HEAD_SHA": self.head, "RELEASE_CONTROL_ONLY": "true",
            "KATANA_ARCHIVED_MAINTENANCE": "true", "SOURCE_SHA": self.source,
            "PATH": f"{case.root / 'bin'}:{os.environ['PATH']}",
            "PYTHONPATH": str(fixture.SOURCE), "FIXTURE_RELEASE": f"v{VERSION} draft=false prerelease=false",
        }

    def records(self, **overrides):
        command = "from archive_51 import PREVIEW,published_tasks; print(published_tasks('0.22.53', PREVIEW))"
        return subprocess.run(["python3", "-B", "-c", command], capture_output=True, text=True,
                              cwd=self.case.root, env=self.environment | overrides)

    def test_maintenance_enters_strict_postpublication_gate(self):
        self.prepare()
        env = self.environment.copy()
        env.pop("KATANA_ARCHIVED_MAINTENANCE")
        result = subprocess.run(["zsh", "-f", "scripts/release/check-pr-ready.sh", VERSION, "--maintenance"],
                                cwd=self.case.root, env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f"preflight-ran:{VERSION}:post-release-evidence", result.stdout)

    def test_check_event_before_accepting_published_archive(self):
        self.prepare()
        result = self.records()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), str(self.archive / "tasks.md"))
        for override in ({"GITHUB_EVENT_NAME": "push"}, {"GITHUB_HEAD_REF": "release/ci-other"},
                         {"RELEASE_HEAD_SHA": self.base}, {"SOURCE_SHA": self.head},
                         {"KATANA_ARCHIVED_MAINTENANCE": "false"}):
            with self.subTest(override=override):
                self.assertNotEqual(self.records(**override).returncode, 0)

    def test_incomplete_spec_sync_is_rejected(self):
        self.specs[next(iter(self.specs))] = "original\n\n### Requirement: unrelated\n"
        self.prepare()
        self.assertIn("formal requirements differ", self.records().stderr)

    def test_archive_must_not_contain_product_changes(self):
        self.case.write("crates/example/src/lib.rs", "unrelated\n")
        self.prepare()
        self.assertIn("only the full archive", self.records().stderr)

    def test_cannot_edit_records_after_archive(self):
        self.prepare()
        self.case.write(self.archive / "tasks.md", "edited\n")
        self.assertIn("uncommitted record", self.records().stderr)


if __name__ == "__main__":
    unittest.main()
