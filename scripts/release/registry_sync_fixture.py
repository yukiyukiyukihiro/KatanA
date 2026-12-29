"""Contract tests for optional external registry synchronization orchestration."""

import hashlib
import json
import os
import shlex
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("sync-external.sh")
SECRET = "fixture-secret-must-not-be-logged"


class RegistrySyncFixture(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.artifacts = self.root / "artifacts"
        self.artifacts.mkdir()
        self.project = self.root / "project"
        (self.project / "scripts/release").mkdir(parents=True)
        self.script = self.project / "scripts/release/sync-external.sh"
        self.script.write_bytes(SCRIPT.read_bytes())
        self.bin = self.root / "bin"
        self.bin.mkdir()
        for filename in ("sync-brew.sh", "winget_submission.py", "winget_fork.py",
                         "sync-winget.sh", "winget_manifest_urls.py"):
            self.script.with_name(filename).write_bytes(SCRIPT.with_name(filename).read_bytes())
        self._write_command("gh", "#!/usr/bin/env python3\n" + SCRIPT.with_name("winget_read_fixture.py").read_text())
        self.summary = self.root / "step-summary.md"
        self.command_log = self.root / "komac-calls.jsonl"
        self.fork_log = self.root / "fork-update.json"
        self._write_command("komac", "#!/usr/bin/env python3\n" + SCRIPT.with_name("komac_fixture.py").read_text())
        self._write_command(
            "update-homebrew.sh",
            "#!/bin/sh\nexit \"${HOMEBREW_HELPER_STATUS:-0}\"\n",
            in_project=True,
        )
        self._write_command(
            "update-linuxbrew.sh",
            "#!/bin/sh\nexit \"${LINUXBREW_HELPER_STATUS:-0}\"\n",
            in_project=True,
        )
        self._write_command("brew", "#!/bin/sh\nexit 0\n")
        checksums = []
        for name in ("KatanA-Desktop-0.22.43.dmg", "KatanA-linux-x86_64.tar.gz", "KatanA-windows-x86_64.msi"):
            value = b"test artifact" if name.endswith(".msi") else name.encode()
            (self.artifacts / name).write_bytes(value)
            checksums.append(f"{hashlib.sha256(value).hexdigest()}  {name}\n")
        (self.artifacts / "checksums.txt").write_text("".join(checksums))

    def _write_command(self, name: str, content: str, *, in_project: bool = False) -> None:
        path = (self.project / "scripts/release" / name) if in_project else (self.bin / name)
        path.write_text(content, encoding="utf-8")
        path.chmod(0o700)

    def _run(
        self,
        *,
        configured: bool = True,
        version: str = "0.22.43",
        komac_mode: str = "success",
        homebrew_status: str = "0",
        komac_available: bool = True,
    ) -> subprocess.CompletedProcess[bytes]:
        environment = os.environ.copy()
        environment.update(
            {
                "PATH": str(self.bin) + os.pathsep + environment.get("PATH", ""),
                "GITHUB_STEP_SUMMARY": str(self.summary),
                "KOMAC_LOG": str(self.command_log),
                "FORK_LOG": str(self.fork_log),
                "KOMAC_MODE": komac_mode,
                "KATANA_SCRATCH_DIR": str(self.root),
                "HOMEBREW_HELPER_STATUS": homebrew_status,
            }
        )
        if configured:
            environment["HOMEBREW_KATANA_GIT_TOKEN"] = SECRET
            environment["WINGET_GH_TOKEN"] = SECRET
        else:
            environment.pop("HOMEBREW_KATANA_GIT_TOKEN", None)
            environment.pop("WINGET_GH_TOKEN", None)
        if not komac_available:
            (self.bin / "komac").unlink()
            self._write_command("python3", "#!/bin/sh\nexec " + shlex.quote(sys.executable) + ' "$@"\n')
            environment["PATH"] = os.pathsep.join((str(self.bin), "/usr/bin", "/bin"))
        return subprocess.run(
            ["bash", str(self.script), version, "v0.22.43", str(self.artifacts)],
            cwd=self.project,
            env=environment,
            capture_output=True,
            check=False,
        )

    def _result(self) -> dict[str, object]:
        return json.loads((self.artifacts / "external-registry-sync.json").read_text(encoding="utf-8"))

    @staticmethod
    def _targets(result: dict[str, object]) -> dict[str, dict[str, str]]:
        return {target["name"]: target for target in result["targets"]}

    def _assert_secret_not_logged(self, output: bytes) -> None:
        result_json = (self.artifacts / "external-registry-sync.json").read_bytes()
        summary = self.summary.read_bytes()
        calls = self.command_log.read_bytes()
        self.assertNotIn(SECRET.encode(), output)
        self.assertNotIn(SECRET.encode(), result_json)
        self.assertNotIn(SECRET.encode(), summary)
        self.assertNotIn(SECRET.encode(), calls)
        if self.fork_log.exists():
            self.assertNotIn(SECRET.encode(), self.fork_log.read_bytes())
