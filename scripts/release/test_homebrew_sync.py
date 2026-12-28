"""Cask の生成条件と独立した Formula への同期を検査する。"""

import hashlib
from pathlib import Path
import unittest

from registry_sync_fixture import RegistrySyncFixture

DMG = "KatanA-Desktop-0.22.43.dmg"
LINUX = "KatanA-linux-x86_64.tar.gz"


class BrewInputs(RegistrySyncFixture):
    def setUp(self):
        super().setUp()
        self.called = self.project / "received"
        self.formula = self.project / "formula-args"
        self._write_command("update-linuxbrew.sh", '#!/bin/sh\nprintf "%s\\n" "$@" > formula-args\n', in_project=True)
        self._write_command("update-homebrew.sh", '#!/bin/sh\nprintf "%s\\n" "$@" > received\n', in_project=True)

    def run_targets(self):
        result = self._run()
        self.assertEqual(result.returncode, 0, result.stderr)
        targets = self._targets(self._result())
        self.assertEqual(targets["winget"]["status"], "success")
        return targets

    def test_single_release_with_both_hashes(self):
        (self.artifacts / "KatanA-Desktop-9.9.9.dmg").write_bytes(b"unrelated")
        targets = self.run_targets()
        self.assertEqual(targets["homebrew"]["status"], "success")
        self.assertEqual(targets["linuxbrew"]["status"], "success")
        expected = ["v0.22.43", hashlib.sha256(DMG.encode()).hexdigest(), DMG,
                    hashlib.sha256(LINUX.encode()).hexdigest(), LINUX]
        self.assertEqual(self.called.read_text().splitlines(), expected)
        self.assertEqual(self.formula.read_text().splitlines(), [expected[0], *expected[-2:]])

    def test_checksum_list_must_bind_each_file_once(self):
        path = self.artifacts / "checksums.txt"
        path.write_text(path.read_text() * 2)
        targets = self.run_targets()
        self.assertEqual(targets["homebrew"]["status"], "failed")
        self.assertEqual(targets["linuxbrew"]["status"], "failed")
        self.assertFalse(self.called.exists())
        self.assertFalse(self.formula.exists())

    def test_wrong_release_tag_never_updates_brew(self):
        result = self._run(version="0.22.42")
        self.assertEqual(result.returncode, 0, result.stderr)
        for name in ("homebrew", "linuxbrew"):
            self.assertEqual(self._targets(self._result())[name]["reason"], "version_mismatch")
        self.assertFalse(self.called.exists())
        self.assertFalse(self.formula.exists())

    def test_missing_either_input_does_not_replace_casks(self):
        for name in (DMG, LINUX, "checksums.txt"):
            with self.subTest(missing=name):
                asset = self.artifacts / name
                data = asset.read_bytes()
                asset.unlink()
                targets = self.run_targets()
                self.assertFalse(self.called.exists())
                self.assertNotEqual(targets["homebrew"]["status"], "success")
                if name == DMG:
                    self.assertEqual(targets["linuxbrew"]["status"], "success")
                asset.write_bytes(data)

    def test_unverified_bytes_do_not_replace_casks(self):
        for name in (DMG, LINUX):
            with self.subTest(changed=name):
                asset = self.artifacts / name
                data = asset.read_bytes()
                asset.write_bytes(b"from a different release")
                targets = self.run_targets()
                self.assertEqual(targets["homebrew"]["status"], "failed")
                self.assertFalse(self.called.exists())
                asset.write_bytes(data)

    def test_installs_use_the_full_tap_name(self):
        root = Path(__file__).resolve().parents[2]
        for name in ("README.md", "README.ja.md"):
            text = (root / name).read_text()
            self.assertIn("https://github.com/yukiyukiyukihiro/homebrew-katana", text)
            for option, count in (("cask", 2), ("formula", 1)):
                command = f"brew install --{option} yukiyukiyukihiro/katana/katana-desktop"
                self.assertEqual(text.splitlines().count(command), count)
            self.assertIn("getconf GNU_LIBC_VERSION", text)
            self.assertIn("kdv-office-worker", text)


if __name__ == "__main__":
    unittest.main()
