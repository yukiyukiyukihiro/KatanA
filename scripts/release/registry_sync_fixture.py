"""Contract tests for optional external registry synchronization orchestration."""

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
        for filename in ("winget_submission.py", "sync-winget.sh", "winget_manifest_urls.py"):
            self.script.with_name(filename).write_bytes(SCRIPT.with_name(filename).read_bytes())
        self._write_command("gh", "#!/usr/bin/env python3\n" + SCRIPT.with_name("winget_read_fixture.py").read_text())
        self.summary = self.root / "step-summary.md"
        self.command_log = self.root / "komac-calls.jsonl"
        self._write_command("shasum", "#!/bin/sh\nprintf '%064d  %s\\n' 0  \"$3\"\n")
        self._write_command(
            "komac",
            "#!/usr/bin/env python3\n"
            "import json, os, pathlib, sys\n"
            "args = sys.argv[1:]\n"
            "safe_args = [arg for arg in args if arg != os.environ.get('WINGET_GH_TOKEN')]\n"
            "with pathlib.Path(os.environ['KOMAC_LOG']).open('a') as output:\n"
            " output.write(json.dumps(safe_args) + '\\n')\n"
            "mode = os.environ.get('KOMAC_MODE', 'success')\n"
            "if args[0] == 'list' and mode == 'lookup-failure':\n"
            " print('simulated lookup failure', file=sys.stderr)\n"
            " sys.exit(17)\n"
            "if args[0] == 'update':\n"
            " assert '--exit' in args and '--submit' not in args\n"
            " if mode == 'generation-failure': sys.exit(17)\n"
            " if mode == 'missing-manifest': sys.exit(0)\n"
            " directory = pathlib.Path(args[args.index('--output') + 1]) / 'manifest-set'\n"
            " directory.mkdir()\n"
            " package_id = args[1]\n"
            " version = args[args.index('--version') + 1]\n"
            " base = f'PackageIdentifier: {package_id}\\r\\nPackageVersion: {version}\\r\\n'\n"
            " installer_url = args[args.index('--urls') + 1]\n"
            " old = 'https://github.com/HiroyukiFuruno'\n"
            " for suffix, manifest_type in [('', 'version'), ('.installer', 'installer'), ('.locale.en-US', 'defaultLocale')]:\n"
            "  content = base + f'ManifestType: {manifest_type}\\r\\n'\n"
            "  if suffix == '.installer': content += f'InstallerUrl: {installer_url}\\r\\nInstallerSha256: test-digest\\r\\n'\n"
            "  if suffix == '.locale.en-US':\n"
            "   content += 'PackageLocale: en-US\\r\\n'\n"
            "   content += f'PublisherUrl: {old}\\r\\nPublisherSupportUrl: {old}/KatanA/issues\\r\\n'\n"
            "   content += f'PackageUrl: {old}/KatanA\\r\\nLicenseUrl: {old}/KatanA/blob/HEAD/LICENSE\\r\\n'\n"
            "   content += 'Description: keep this text\\r\\n'\n"
            "   if mode == 'duplicate-url': content += f'PublisherUrl: {old}\\r\\n'\n"
            "  (directory / f'{package_id}{suffix}.yaml').write_bytes(content.encode())\n"
            "if args[0] == 'submit':\n"
            " if mode == 'create-ref-failure':\n"
            "  print(os.environ.get('WINGET_GH_TOKEN'), file=sys.stderr)\n"
            "  print('HiroyukiFuruno does not have the correct permissions to execute `CreateRef`', file=sys.stderr)\n"
            "  sys.exit(1)\n"
            " if mode == 'unconfirmed': sys.exit(0)\n"
            " directory = pathlib.Path(args[1]) / 'manifest-set'\n"
            " locale = next(directory.glob('*.locale.en-US.yaml')).read_bytes()\n"
            " owner = b'https://github.com/yukiyukiyukihiro'\n"
            " for key, tail in [(b'PublisherUrl', b''), (b'PublisherSupportUrl', b'/KatanA/issues'), (b'PackageUrl', b'/KatanA'), (b'LicenseUrl', b'/KatanA/blob/HEAD/LICENSE')]:\n"
            "  assert key + b': ' + owner + tail + b'\\r\\n' in locale\n"
            " assert b'PackageIdentifier: HiroyukiFuruno.katana-desktop\\r\\n' in locale\n"
            " assert b'Description: keep this text\\r\\n' in locale\n"
            " installer = next(directory.glob('*.installer.yaml')).read_bytes()\n"
            " assert b'InstallerSha256: test-digest\\r\\n' in installer\n"
            " assert b'InstallerUrl: ' + owner + b'/KatanA/releases/download/v0.22.43/KatanA-windows-x86_64.msi' in installer\n"
            " print('Successfully created microsoft/winget-pkgs#12345')\n",
        )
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
        for name in ("KatanA-Desktop-1.dmg", "KatanA-linux-x86_64.tar.gz", "KatanA-windows-x86_64.msi"):
            (self.artifacts / name).write_bytes(b"test artifact")

    def _write_command(self, name: str, content: str, *, in_project: bool = False) -> None:
        path = (self.project / "scripts/release" / name) if in_project else (self.bin / name)
        path.write_text(content, encoding="utf-8")
        path.chmod(0o700)

    def _run(
        self,
        *,
        configured: bool = True,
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
            ["bash", str(self.script), "0.22.43", "v0.22.43", str(self.artifacts)],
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
