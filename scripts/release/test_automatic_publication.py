"""公開入口、成果物作成、公開後の照合が同じマージだけを扱うことを検査する。"""
from pathlib import Path
import os
import re
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github/workflows"
RELEASE = WORKFLOWS / "build-and-release.yml"


def require_automatic(workflow):
    trigger, rest = workflow.split("\non:\n", 1)[1].split("\nenv:\n", 1)
    if not trigger.startswith("  pull_request:\n    types: [closed]\n    branches:\n      - master\n"):
        raise ValueError("expected closed pull requests to master")
    if re.findall(r"(?m)^  (\S+):", trigger) != ["pull_request"]:
        raise ValueError("unexpected release trigger")
    preflight = rest.split("  preflight:\n", 1)[1].split("    outputs:", 1)[0]
    required = (
        "github.actor_id == '58550284'", "github.event_name == 'pull_request'",
        "github.event.pull_request.merged == true",
        "github.event.pull_request.head.repo.id == github.event.repository.id",
        "github.event.pull_request.merge_commit_sha == github.sha",
        "startsWith(github.event.pull_request.head.ref, 'release/v')",
    )
    if any(line not in preflight for line in required) or "||" in preflight:
        raise ValueError("unverified release origin")
    if not all(item in rest for item in (
            "commit_sha: ${{ github.event.pull_request.merge_commit_sha }}",
            'get-version.sh "$EVENT_NAME" "$RELEASE_HEAD" "$GITHUB_OUTPUT"')):
        raise ValueError("unverified release source")
    blocked = ("workflow_dispatch", "github.event.inputs", "reviewed_version", "bump-version.sh",
               "--clobber", "stage-verified-release", "gh release edit", "gh release upload")
    if any(word in workflow for word in blocked):
        raise ValueError("alternative release path")
    publish = workflow.split("  publish:\n", 1)[1]
    if workflow.count("gh release create") != 1 or not (
            publish.index("verify-version-bump-ci.sh") < publish.index("assert-publication-head.py")
            < publish.index('gh release create "$TAG"') < publish.index("Attest Artifacts")):
        raise ValueError("missing or unordered publication checks")


class AutomaticPublication(unittest.TestCase):
    def test_only_verified_merge_can_publish(self):
        workflow = RELEASE.read_text()
        require_automatic(workflow)
        for original, changed in (
            ("  pull_request:", "  push:\n  pull_request:"),
            ("  pull_request:", "  workflow_dispatch:\n  pull_request:"),
            ("github.event.pull_request.merged == true", "true"),
            ("github.event.pull_request.head.repo.id == github.event.repository.id", "true"),
            ("github.actor_id == '58550284'", "true"),
            ("github.event.pull_request.merge_commit_sha == github.sha", "true"),
            ("gh release create", "gh release edit"),
            ("gh release create", "gh release create --clobber"),
            ("assert-publication-head.py", "skip"),
        ):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                require_automatic(workflow.replace(original, changed, 1))

    def test_version_preparation_rejects_ci_before_any_write(self):
        script = ROOT / "scripts/release/bump-version.sh"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / "Cargo.toml"
            original = '[workspace.package]\nversion = "0.1.0"\n'
            manifest.write_text(original)
            env = os.environ | {"GITHUB_ACTIONS": "true", "KATANA_RELEASE_ISSUE": "403"}
            result = subprocess.run(["bash", str(script), "0.1.1"], cwd=root, env=env,
                                    text=True, capture_output=True, timeout=15)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("local-only", result.stderr)
            self.assertEqual(list(root.iterdir()), [manifest])
            self.assertEqual(manifest.read_text(), original)

    def test_no_independent_publisher(self):
        for file in (ROOT / "just/release.just", *WORKFLOWS.glob("*.y*ml")):
            text = file.read_text()
            with self.subTest(file=file.name):
                self.assertNotIn("gh workflow run build-and-release", text)
                if file != RELEASE:
                    self.assertNotRegex(text, r"gh release (create|edit|upload)")
        for name in ("github-release.sh", "manual_bump_graphql.py", "manual_bump_transition.py",
                     "manual_bump_artifact.py", "reviewed_version_files.py"):
            self.assertFalse((ROOT / "scripts/release" / name).exists(), name)


if __name__ == "__main__":
    unittest.main()
