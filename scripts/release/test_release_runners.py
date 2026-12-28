"""Mac 上の検査と Linux 上の公開処理を両方維持する。"""

from pathlib import Path
import re
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]
ACTION = ROOT / ".github/actions/upload-release-artifact/action.yml"


def verify_transfer(action):
    upload = "uses: actions/upload-artifact@"
    if not re.search(r"(?m)^      uses: actions/upload-artifact@[0-9a-f]{40} ", action):
        raise ValueError("upload action must be pinned")
    checks = ("id: upload", upload, "name: ${{ inputs.name }}", "path: ${{ inputs.path }}",
              "if-no-files-found: error", "GH_TOKEN: ${{ github.token }}",
              "RELEASE_HEAD_SHA: ${{ github.event.pull_request.head.sha }}",
              "UPLOAD_ID: ${{ steps.upload.outputs.artifact-id }}",
              "UPLOAD_DIGEST: ${{ steps.upload.outputs.artifact-digest }}", "UPLOAD_NAME: ${{ inputs.name }}",
              "python -B scripts/release/verify_upload.py", "python3 -B scripts/release/verify_upload.py")
    offsets = [action.index(check) for check in checks]
    if offsets != sorted(offsets) or "continue-on-error" in action or "if:" in action:
        raise ValueError("registration must be checked unconditionally after upload")


class ReleaseRunners(unittest.TestCase):
    def test_transfer_requires_registration_in_same_step(self):
        source = ACTION.read_text()
        verify_transfer(source)
        for command in ("actions/upload-artifact@", "if-no-files-found: error", "verify_upload.py",
                        "artifact-id", "artifact-digest", "pull_request.head.sha"):
            with self.subTest(command=command), self.assertRaises(ValueError):
                verify_transfer(source.replace(command, "omitted"))

    def test_native_build_and_portable_verification(self):
        source = (ROOT / ".github/workflows/build-and-release.yml").read_text()
        mac = source.split("  build_macos:\n")[1].split("  smoke_macos:\n")[0]
        self.assertIn("runs-on: macos-latest", mac)
        self.assertLess(mac.index("record-generated-artifact-identity.py"), mac.index("verify_build_dmg.py"))
        self.assertLess(mac.index("verify_build_dmg.py"), mac.index("Upload generated macOS"))
        publish = source.split("  publish:\n")[1].split("  cleanup_default:\n")[0]
        self.assertIn("runs-on: ubuntu-24.04", publish)
        self.assertLess(publish.index("7zip-standalone libdigest-sha-perl zsh"), publish.index("collect-artifacts.sh"))
        self.assertLess(publish.index("check-generated-artifact-identity.py"), publish.index("gh release create"))

    def test_linux_registry_tool(self):
        subprocess.run(["bash", str(ROOT / "scripts/release/test-install-linux-komac.sh")], check=True)


if __name__ == "__main__":
    unittest.main()
